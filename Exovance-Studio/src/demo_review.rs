//! Deterministic UI smoke test in the actual Windows renderer.
//! Exercise the same keyboard handlers as a user. Never issue a worker command.
use super::{egui, ExovanceGuiApp, NavTab, PowerProfileChoice, WorkerCommand};
use anyhow::{ensure, Result};
use egui::{Context, Event, Key, Modifiers, ViewportCommand};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const SCALES: [usize; 3] = [100, 150, 200];
const SIZE: [f32; 2] = [1000., 700.];
const STEPS: [(Key, NavTab, &str); 9] = [
    (Key::Num1, NavTab::Dashboard, "home"),
    (Key::Num2, NavTab::Hardware, "hardware"),
    (Key::P, NavTab::Hardware, "plan"),
    (Key::Escape, NavTab::Hardware, "cancelled"),
    (Key::Num3, NavTab::Games, "games"),
    (Key::Num4, NavTab::System, "windows"),
    (Key::Num5, NavTab::Maintenance, "maintenance"),
    (Key::Num6, NavTab::Look, "style"),
    (Key::Num7, NavTab::Experiments, "experiments"),
];

pub(super) fn viewport() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title("Exovance Studio · Demo")
        .with_decorations(false)
        .with_position([0., 0.])
        .with_inner_size(SIZE)
        .with_clamp_size_to_monitor_size(false)
}

enum Phase {
    Start,
    Resize,
    Focus(u8),
    Press,
    Release,
    Settle(Instant),
    Capture,
    Closed,
}

pub(super) struct Review {
    dir: PathBuf,
    index: usize,
    since: Instant,
    phase: Phase,
    first_focus: Option<egui::Id>,
}

impl Review {
    pub(super) fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            index: 0,
            since: Instant::now(),
            phase: Phase::Start,
            first_focus: None,
        }
    }

    fn advance(&mut self, ctx: &Context) -> Result<()> {
        ensure!(
            self.since.elapsed() < Duration::from_secs(180),
            "review timeout"
        );
        let percent = SCALES[self.index / STEPS.len()];
        let scale = percent as f32 / 100.;
        let (_, _, name) = STEPS[self.index % STEPS.len()];
        let folder = self.dir.join(percent.to_string());

        if matches!(self.phase, Phase::Start) {
            if self.index == 0 {
                ensure!(self.dir.is_absolute(), "expected absolute output path");
                fs::create_dir(&self.dir)?;
            }
            fs::create_dir(&folder)?;
            ctx.set_pixels_per_point(scale);
            self.phase = Phase::Resize;
            return Ok(());
        }

        // Test a constant 1000 x 700 logical layout at three renderer scales.
        // This does not change Windows settings or emulate a monitor switch.
        if (ctx.pixels_per_point() - scale).abs() > 0.001 {
            ctx.set_pixels_per_point(scale);
            return Ok(());
        }
        if (ctx.screen_rect().size() - egui::Vec2::from(SIZE)).length() > 0.1 {
            ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(SIZE.into()));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(SIZE.into()));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(SIZE.into()));
            return Ok(());
        }

        match self.phase {
            Phase::Resize => self.phase = Phase::Focus(0),
            Phase::Focus(2) => {
                self.first_focus = ctx.memory(|m| m.focused());
                ensure!(self.first_focus.is_some(), "Tab did not focus a control");
            }
            Phase::Focus(4) => {
                let current = ctx.memory(|m| m.focused());
                ensure!(
                    current.is_some() && current != self.first_focus,
                    "Tab did not advance"
                );
            }
            Phase::Capture => {
                let image = ctx.input(|i| {
                    i.events.iter().find_map(|event| match event {
                        Event::Screenshot {
                            user_data, image, ..
                        } if user_data.data.as_ref()?.downcast_ref::<usize>()
                            == Some(&self.index) =>
                        {
                            Some(image.clone())
                        }
                        _ => None,
                    })
                });
                if let Some(image) = image {
                    ensure!(
                        image.size == [10 * percent, 7 * percent],
                        "unexpected screenshot size"
                    );
                    write_png(&folder.join(format!("{name}.png")), &image)?;
                    self.index += 1;
                    if self.index == SCALES.len() * STEPS.len() {
                        File::create_new(self.dir.join("review-ok.txt"))?.write_all(
                            b"Tab focus, 7 pages, Balanced preview + Escape, 100/150/200 egui scale\n",
                        )?;
                        self.phase = Phase::Closed;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    } else if self.index.is_multiple_of(STEPS.len()) {
                        self.phase = Phase::Start;
                    } else {
                        self.phase = Phase::Press;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn fail(&mut self, ctx: &Context, reason: &str) {
        eprintln!("Studio demo review failed, step {}: {reason}", self.index);
        self.phase = Phase::Closed;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn write_png(path: &Path, image: &egui::ColorImage) -> Result<()> {
    let file = BufWriter::new(File::create_new(path)?);
    let mut encoder = png::Encoder::new(file, image.width() as u32, image.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header()?;
    let pixels: Vec<_> = image
        .pixels
        .iter()
        .flat_map(|p| p.to_srgba_unmultiplied())
        .collect();
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(())
}

impl ExovanceGuiApp {
    /// Feed the same keyboard events egui receives from winit. The demo does
    /// not send keystrokes to Windows or any other running application.
    pub(super) fn review_input(&mut self, input: &mut egui::RawInput) {
        let Some(review) = self.review.as_mut() else {
            return;
        };
        // Isolate automated captures from pointer position and other user input.
        input
            .events
            .retain(|e| matches!(e, Event::Screenshot { .. }));
        input.modifiers = Modifiers::NONE;
        let (key, pressed) = match review.phase {
            Phase::Focus(step) => {
                review.phase = if step == 5 {
                    Phase::Press
                } else {
                    Phase::Focus(step + 1)
                };
                (if step < 4 { Key::Tab } else { Key::Escape }, step % 2 == 0)
            }
            Phase::Press | Phase::Release => {
                let pressed = matches!(review.phase, Phase::Press);
                review.phase = if pressed {
                    Phase::Release
                } else {
                    Phase::Settle(Instant::now())
                };
                (STEPS[review.index % STEPS.len()].0, pressed)
            }
            _ => return,
        };
        let modifiers = if matches!(key, Key::Escape | Key::Tab) {
            Modifiers::NONE
        } else {
            Modifiers::CTRL
        };
        if pressed {
            input.modifiers = modifiers;
        }
        input.events.push(Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        });
    }

    pub(super) fn review_frame(&mut self, ctx: &Context) {
        let Some(review) = self.review.as_mut() else {
            return;
        };
        if matches!(review.phase, Phase::Closed) {
            return;
        }
        ctx.request_repaint();
        if !self.demo || self.busy || self.snapshot.is_none() {
            review.fail(ctx, "expected a ready demo snapshot");
        } else if let Err(e) = review.advance(ctx) {
            review.fail(ctx, &e.to_string());
        }
    }

    pub(super) fn review_end(&mut self, ctx: &Context) {
        let Some(review) = self.review.as_mut() else {
            return;
        };
        let Phase::Settle(start) = review.phase else {
            return;
        };
        if start.elapsed() < Duration::from_millis(250) || ctx.will_discard() {
            return;
        }
        let (key, tab, _) = STEPS[review.index % STEPS.len()];
        let correct_dialog = if key == Key::P {
            matches!(self.confirmation.as_ref(), Some((title, WorkerCommand::ActivatePowerProfile(
                PowerProfileChoice::FileBalanced
            ))) if !title.trim().is_empty())
        } else {
            self.confirmation.is_none()
        };
        if self.tab != tab || !correct_dialog || self.busy {
            review.fail(ctx, "unexpected tab, modal or worker dispatch");
            return;
        }
        ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::new(
            review.index,
        )));
        review.phase = Phase::Capture;
    }
}
