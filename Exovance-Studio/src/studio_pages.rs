use super::*;
#[path = "extra_pages.rs"]
mod extra_pages;
use egui::emath::GuiRounding;

#[derive(Clone, Copy)]
enum Mark {
    Shuffle,
    Chip,
    Pad,
    Monitor,
    Audio,
    Bolt,
    Driver,
    Gear,
    Network,
    Music,
    Timer,
    Disk,
    Palette,
}

fn symbol(ui: &mut egui::Ui, icon: Mark, size: f32, ink: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let at = |x: f32, y: f32| {
        (r.min + egui::vec2(x, y) * (size / 24.)).round_to_pixels(p.pixels_per_point())
    };
    let s = Stroke::new((size / 14.).max(1.25), ink);
    let line = |x, y, a, b| {
        p.line_segment([at(x, y), at(a, b)], s);
    };
    let frame = |x, y, a, b, rad: f32| {
        p.rect_stroke(
            egui::Rect::from_min_max(at(x, y), at(a, b)),
            rad * size / 24.,
            s,
            egui::StrokeKind::Middle,
        );
    };
    let dot = |x, y| {
        p.circle_filled(at(x, y), size / 14., ink);
    };
    match icon {
        Mark::Shuffle => {
            line(2., 6., 7., 6.);
            line(7., 6., 17., 18.);
            line(17., 18., 22., 18.);
            line(19., 15., 22., 18.);
            line(19., 21., 22., 18.);
            line(2., 18., 7., 18.);
            line(7., 18., 10., 14.);
            line(14., 10., 17., 6.);
            line(17., 6., 22., 6.);
            line(19., 3., 22., 6.);
            line(19., 9., 22., 6.);
        }
        Mark::Chip => {
            frame(5., 5., 19., 19., 1.5);
            for i in [7., 12., 17.] {
                line(2., i, 5., i);
                line(19., i, 22., i);
                line(i, 2., i, 5.);
                line(i, 19., i, 22.);
            }
        }
        Mark::Pad => {
            frame(1.5, 5., 22.5, 19., 7.);
            line(5., 12., 11., 12.);
            line(8., 9., 8., 15.);
            dot(15., 14.);
            dot(18., 10.);
        }
        Mark::Monitor => {
            frame(2., 3., 22., 17., 2.);
            line(8., 21., 16., 21.);
            line(12., 17., 12., 21.);
        }
        Mark::Driver => {
            frame(2., 4., 22., 18., 2.);
            p.circle_stroke(at(14., 11.), size * 0.16, s);
            line(4., 21., 16., 21.);
            line(5., 9., 8., 9.);
            line(5., 13., 8., 13.);
        }
        Mark::Audio => {
            for (x, y, a, b) in [
                (2., 9., 6., 9.),
                (6., 9., 11., 4.),
                (11., 4., 11., 20.),
                (11., 20., 6., 15.),
                (6., 15., 2., 15.),
                (2., 15., 2., 9.),
            ] {
                line(x, y, a, b);
            }
            for d in [5., 9.] {
                p.add(egui::Shape::line(
                    (0..=14)
                        .map(|i| {
                            let a = (i as f32 - 7.) * 0.108;
                            at(12. + d * a.cos(), 12. + d * a.sin())
                        })
                        .collect(),
                    s,
                ));
            }
        }
        Mark::Music => {
            line(8., 17., 8., 6.);
            line(8., 6., 20., 3.);
            line(20., 3., 20., 15.);
            p.circle_stroke(at(5., 18.), size / 8., s);
            p.circle_stroke(at(17., 16.), size / 8., s);
        }
        Mark::Network => {
            frame(2., 3., 22., 20., 3.);
            for x in [6., 10., 14., 18.] {
                line(x, 4., x, 10.);
            }
            line(9., 17., 15., 17.);
        }
        Mark::Bolt => {
            p.add(egui::Shape::closed_line(
                [
                    (14., 1.),
                    (4., 14.),
                    (11., 14.),
                    (10., 23.),
                    (20., 9.),
                    (13., 9.),
                ]
                .map(|(x, y)| at(x, y))
                .to_vec(),
                s,
            ));
        }
        Mark::Disk => {
            frame(2., 4., 22., 20., 3.);
            line(2., 13., 22., 13.);
            dot(6., 16.5);
            dot(10., 16.5);
        }
        Mark::Timer => {
            p.circle_stroke(at(12., 12.), size * 0.41, s);
            line(12., 5., 12., 12.);
            line(12., 12., 17., 15.);
        }
        Mark::Gear => {
            p.circle_stroke(at(12., 12.), size * 0.14, s);
            p.circle_stroke(at(12., 12.), size * 0.32, s);
            for j in 0..8 {
                let a = j as f32 * std::f32::consts::FRAC_PI_4;
                line(
                    12. + 8. * a.cos(),
                    12. + 8. * a.sin(),
                    12. + 10.5 * a.cos(),
                    12. + 10.5 * a.sin(),
                );
            }
        }
        Mark::Palette => {
            p.circle_stroke(at(12., 12.), size * 0.42, s);
            for (x, y) in [(6., 12.), (10., 7.), (16., 8.), (17., 14.)] {
                dot(x, y);
            }
        }
    }
}

pub(super) fn nav_symbol(ui: &mut egui::Ui, tab: NavTab, size: f32, color: Color32) {
    let mark = match tab {
        NavTab::Hardware => Mark::Chip,
        NavTab::Games => Mark::Pad,
        NavTab::Look => Mark::Palette,
        NavTab::Experiments => Mark::Shuffle,
        NavTab::System => Mark::Monitor,
        _ => Mark::Gear,
    };
    symbol(ui, mark, size, color);
}

fn group(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(23, 24, 31, 241))
        .corner_radius(16.)
        .inner_margin(Margin::symmetric(16, 3))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.;
            add(ui);
        });
}

fn heading(ui: &mut egui::Ui, label: &str) {
    ui.add_space(8.);
    ui.label(
        RichText::new(label)
            .size(13.5)
            .family(semibold())
            .color(TEXT_SECONDARY),
    );
}

fn row(
    ui: &mut egui::Ui,
    mark: Mark,
    title: &str,
    detail: &str,
    action: impl FnOnce(&mut egui::Ui),
) {
    row_with_space(ui, mark, title, detail, 183., action);
}

fn row_wide(
    ui: &mut egui::Ui,
    mark: Mark,
    title: &str,
    detail: &str,
    action: impl FnOnce(&mut egui::Ui),
) {
    row_with_space(ui, mark, title, detail, 290., action);
}

fn row_with_space(
    ui: &mut egui::Ui,
    mark: Mark,
    title: &str,
    detail: &str,
    wide_space: f32,
    action: impl FnOnce(&mut egui::Ui),
) {
    let full = ui.available_width();
    let action_space = if full < 580. {
        wide_space.min(180.)
    } else {
        wide_space
    };
    let area = ui
        .horizontal(|ui| {
            ui.set_width(full);
            ui.set_min_height(62.);
            ui.spacing_mut().item_spacing.x = 12.;
            symbol(ui, mark, 19., TEXT_PRIMARY);
            ui.vertical(|ui| {
                ui.set_width((full - action_space - 43.).max(164.));
                ui.add_space(10.);
                ui.label(
                    RichText::new(title)
                        .size(14.5)
                        .family(semibold())
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(3.);
                ui.label(
                    RichText::new(detail)
                        .size(13.)
                        .color(Color32::from_rgb(188, 188, 204)),
                );
                ui.add_space(10.);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), action);
        })
        .response
        .rect;
    let y = area
        .bottom()
        .round_to_pixel_center(ui.painter().pixels_per_point());
    ui.painter().hline(
        area.x_range(),
        y,
        Stroke::new(
            1. / ui.painter().pixels_per_point(),
            Color32::from_rgb(34, 35, 43),
        ),
    );
}

fn action(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(
            RichText::new(text)
                .size(13.)
                .family(semibold())
                .color(TEXT_PRIMARY),
        )
        .corner_radius(18.)
        .stroke(Stroke::NONE)
        .fill(Color32::from_rgb(55, 55, 66))
        .min_size(egui::vec2(80., 32.)),
    )
    .clicked()
}

fn switch(ui: &mut egui::Ui, on: bool, enabled: bool, label: &str) -> bool {
    let (r, response) = ui.allocate_exact_size(
        egui::vec2(44., 23.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, on, label));
    let light = if enabled { Color32::WHITE } else { TEXT_MUTED };
    let t = ui.ctx().animate_bool_with_time(response.id, on, 0.12);
    let fill = if on { light } else { BG_SIDEBAR };
    ui.painter().rect(
        r,
        12.,
        fill,
        Stroke::new(
            1.6_f32,
            if on || response.has_focus() || response.hovered() {
                light
            } else {
                TEXT_MUTED
            },
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter().circle_filled(
        r.left_center() + egui::vec2(11.5 + 21. * t, 0.),
        7.8,
        if on { BG_SIDEBAR } else { light },
    );
    if enabled {
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    } else {
        false
    }
}

impl ExovanceGuiApp {
    fn link_row(
        &mut self,
        ui: &mut egui::Ui,
        icon: Mark,
        title: &str,
        detail: &str,
        cta: &str,
        tab: NavTab,
    ) {
        row(ui, icon, title, detail, |ui| {
            if action(ui, cta, true) {
                self.open_subpage(tab);
            }
        });
    }

    fn quick_tool(&mut self, ui: &mut egui::Ui, caption: &str, tool: &str) {
        if action(ui, caption, !self.busy && !self.demo) {
            self.send(WorkerCommand::LaunchTool(tool.into()));
        }
    }

    pub(super) fn hardware(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snapshot.clone() else {
            return;
        };
        let e = &s.equipment;
        let n = &s.nvidia;
        let unknown = self.t("Нет данных", "Unavailable");
        section_header(
            ui,
            self.tab,
            self.t("Железо", "Hardware"),
            self.t(
                "Видеокарта, экран, звук и устройства. Проверьте драйверы и частоты.",
                "Graphics, monitors, sound and devices. Check drivers and refresh rates.",
            ),
        );
        group(ui, |ui| {
            for gpu in &e.gpus {
                let desc = if gpu.basic {
                    self.t(
                        "Базовый видеодрайвер Windows",
                        "Windows basic display driver",
                    )
                    .to_owned()
                } else if let Some(v) = &gpu.driver {
                    let ver = if gpu.name.to_ascii_lowercase().contains("nvidia") {
                        crate::gpu::format_nvidia_driver_version(v)
                    } else {
                        v.clone()
                    };
                    format!(
                        "{}  {ver}  ·  {}",
                        self.t("Драйвер", "Driver"),
                        if gpu.active {
                            self.t("Подключён экран", "Display attached")
                        } else {
                            self.t("Без активного экрана", "No active display")
                        }
                    )
                } else {
                    self.t("Версия драйвера не определена", "Driver version unknown")
                        .to_owned()
                };
                let found = s
                    .gpu_adapters
                    .iter()
                    .position(|g| g.target.name.eq_ignore_ascii_case(&gpu.name));
                row(ui, Mark::Chip, &gpu.name, &desc, |ui| {
                    if found.is_none() && gpu.name.to_lowercase().contains("nvidia") {
                        self.quick_tool(ui, "Драйверы", "drivers");
                    } else if action(ui, self.t("Параметры", "Settings"), found.is_some())
                    {
                        if let Some(i) = found {
                            self.select_gpu(&s, i);
                            self.open_subpage(NavTab::GpuStudio);
                        }
                    }
                });
            }
            if e.gpus.is_empty() {
                if s.gpu_adapters.is_empty() {
                    row(
                        ui,
                        Mark::Chip,
                        self.t("Видеоадаптеры", "Display adapters"),
                        self.t(
                            "Не удалось получить список адаптеров",
                            "Could not read adapter list",
                        ),
                        |_| {},
                    );
                }
                for g in &s.gpu_adapters {
                    self.link_row(
                        ui,
                        Mark::Driver,
                        &g.target.name,
                        g.driver_version.as_deref().unwrap_or(unknown),
                        self.t("Параметры", "Settings"),
                        NavTab::GpuStudio,
                    );
                }
            }
            if n.total > 0
                || n.error.is_some()
                || e.gpus
                    .iter()
                    .any(|g| g.name.to_lowercase().contains("nvidia"))
            {
                let changes = n
                    .settings
                    .iter()
                    .filter(|v| {
                        v.error.is_none() && v.current.is_some() && v.current != Some(v.expected)
                    })
                    .count();
                let info = n.error.clone().unwrap_or_else(|| {
                    if n.total == 0 {
                        "Драйвер не подтвердил доступ к профилю.".to_string()
                    } else {
                        format!(
                            "V5 · совпало {} из {} · изменений {changes} · пропущено {}",
                            n.matched, n.total, n.unavailable
                        )
                    }
                });
                row(ui, Mark::Palette, "Профиль LLC", &info, |ui| {
                    if action(
                        ui,
                        "Применить",
                        !self.busy && changes > 0 && self.v5_undo.is_none() && n.error.is_none(),
                    ) {
                        self.send(WorkerCommand::V5(Box::new(n.clone()), false));
                    }
                });
                if let Some(undo) = self.v5_undo.clone() {
                    match undo {
                        Ok(plan) => row(
                            ui,
                            Mark::Timer,
                            "Копия NVIDIA",
                            "Вернуть значения до применения V5.",
                            |ui| {
                                if action(ui, "Откатить", !self.busy) {
                                    self.send(WorkerCommand::V5(plan, true));
                                }
                            },
                        ),
                        Err(e) => row(
                            ui,
                            Mark::Timer,
                            self.t("Откат NVIDIA недоступен", "NVIDIA rollback unavailable"),
                            &e,
                            |ui| {
                                if action(
                                    ui,
                                    self.t("Сбросить копию", "Clear backup"),
                                    !self.busy && !self.demo,
                                ) {
                                    self.send(WorkerCommand::ClearStaleNvidiaBackup);
                                }
                            },
                        ),
                    }
                }
                row(
                    ui,
                    Mark::Pad,
                    "NVIDIA App (опционально)",
                    "Оверлей, запись и настройки графики. Сайт NVIDIA откроется в браузере.",
                    |ui| self.quick_tool(ui, "Сайт NVIDIA", "nvapp"),
                );
            }
        });
        heading(ui, self.t("Экран", "Display"));
        group(ui, |ui| {
            for d in &e.monitors {
                let hz = |x: u32| {
                    if x > 1 {
                        format!("{} {}", x, self.t("Гц", "Hz"))
                    } else {
                        unknown.into()
                    }
                };
                let detail = format!(
                    "{} × {}  ·  {}  ·  {} {}",
                    d.width,
                    d.height,
                    hz(d.hz),
                    self.t("максимум", "max"),
                    hz(d.max_hz)
                );
                row(ui, Mark::Monitor, &d.name, &detail, |ui| {
                    if let Some(live) = s.displays.iter().find(|x| {
                        x.device_name == d.output
                            && x.current_hz == d.hz
                            && x.best_hz == d.max_hz
                            && x.current_hz > 1
                            && x.best_hz > x.current_hz
                    }) {
                        if action(ui, "Выставить максимум", !self.busy) {
                            self.send(WorkerCommand::ApplyMaxRefreshRate(live.clone()));
                        }
                    } else {
                        self.quick_tool(ui, self.t("Экран", "Display"), "display_settings");
                    }
                });
            }
            if e.monitors.is_empty() {
                row(
                    ui,
                    Mark::Monitor,
                    self.t("Мониторы", "Monitors"),
                    unknown,
                    |ui| self.quick_tool(ui, "Windows", "display_settings"),
                );
            }
            if n.total > 0 && n.error.is_none() {
                let vrr_hw = match n.display.vrr_supported {
                    Some(true) => self.t("Монитор: VRR поддерживается", "Monitor: VRR supported"),
                    Some(false) => self.t("Монитор: VRR не обнаружен", "Monitor: VRR not detected"),
                    None => self.t(
                        "Монитор: поддержка VRR не подтверждена",
                        "Monitor: VRR support unconfirmed",
                    ),
                };
                row(
                    ui,
                    Mark::Driver,
                    "G-SYNC / VRR",
                    &format!("{}  ·  {vrr_hw}", n.gsync.as_deref().unwrap_or(unknown)),
                    |ui| {
                        if let Some(on) = n.gsync_enabled {
                            if switch(ui, on, !self.busy, "G-SYNC") {
                                self.send(WorkerCommand::ApplyNvDrs {
                                    label: if on {
                                        self.t("Отключить G-SYNC (Base Profile)", "Disable G-SYNC")
                                            .into()
                                    } else {
                                        self.t("Включить G-SYNC (Base Profile)", "Enable G-SYNC")
                                            .into()
                                    },
                                    updates: nvidia::gsync_profile_updates(!on),
                                });
                            }
                        } else {
                            self.quick_tool(
                                ui,
                                self.t("Панель NVIDIA", "NVIDIA panel"),
                                "nvidia_panel",
                            );
                        }
                    },
                );
                let vib_live = n
                    .display
                    .vibrance
                    .map_or_else(|| unknown.into(), |v| format!("{v}%"));
                let vib_min = if n.display.vibrance_max > n.display.vibrance_min {
                    n.display.vibrance_min
                } else {
                    0
                };
                let vib_max = if n.display.vibrance_max > n.display.vibrance_min {
                    n.display.vibrance_max
                } else {
                    100
                };
                row_wide(
                    ui,
                    Mark::Palette,
                    self.t("Насыщенность (Digital Vibrance)", "Digital Vibrance"),
                    &format!(
                        "{}: {vib_live} · {}: {}%",
                        self.t("Сейчас", "Current"),
                        self.t("выбрано", "selected"),
                        self.nv_vibrance_draft
                    ),
                    |ui| {
                        let changed = n.display.vibrance != Some(self.nv_vibrance_draft);
                        if action(
                            ui,
                            self.t("Применить", "Apply"),
                            !self.busy && n.display.vibrance.is_some() && changed,
                        ) {
                            self.send(WorkerCommand::SetNvVibrance(self.nv_vibrance_draft));
                        }
                        if n.display.vibrance.is_some() {
                            ui.add(
                                egui::Slider::new(&mut self.nv_vibrance_draft, vib_min..=vib_max)
                                    .suffix("%")
                                    .show_value(false),
                            );
                        } else {
                            self.quick_tool(
                                ui,
                                self.t("Панель NVIDIA", "NVIDIA panel"),
                                "nvidia_panel",
                            );
                        }
                    },
                );
            }
        });
        if n.total > 0 && n.error.is_none() {
            group(ui, |ui| {
                let cur_sc = n.display.scaling.map_or(unknown, |m| m.label(self.ru));
                row_wide(
                    ui,
                    Mark::Monitor,
                    self.t("Масштабирование NVIDIA", "NVIDIA GPU Scaling"),
                    &format!("{}: {cur_sc}", self.t("Сейчас", "Current")),
                    |ui| {
                        if n.display.scaling.is_some() {
                            let changed = n.display.scaling != Some(self.nv_scaling_draft);
                            if action(ui, self.t("Применить", "Apply"), !self.busy && changed)
                            {
                                self.send(WorkerCommand::SetNvScaling(self.nv_scaling_draft));
                            }
                            egui::ComboBox::from_id_salt("nv_scaling_combo")
                                .width(150.)
                                .selected_text(self.nv_scaling_draft.label(self.ru))
                                .show_ui(ui, |ui| {
                                    for mode in [
                                        nvidia::NvScaling::Default,
                                        nvidia::NvScaling::FullScreen,
                                        nvidia::NvScaling::AspectRatio,
                                        nvidia::NvScaling::NoScaling,
                                    ] {
                                        ui.selectable_value(
                                            &mut self.nv_scaling_draft,
                                            mode,
                                            mode.label(self.ru),
                                        );
                                    }
                                });
                        } else {
                            self.quick_tool(
                                ui,
                                self.t("Панель NVIDIA", "NVIDIA panel"),
                                "nvidia_panel",
                            );
                        }
                    },
                )
            });
        }
        heading(ui, self.t("Звук и устройства", "Sound and devices"));
        group(ui, |ui| {
            for ep in &s.audio.endpoints {
                let fx_desc = match ep.enhancements_disabled {
                    Some(true) => self.t(
                        "Улучшения звука Windows (SysFx) отключены.",
                        "Windows audio enhancements (SysFx) disabled.",
                    ),
                    Some(false) => self.t(
                        "Улучшения звука Windows (SysFx) включены.",
                        "Windows audio enhancements (SysFx) enabled.",
                    ),
                    None => self.t(
                        "Выход звука (SysFx недоступен для этой записи).",
                        "Audio output (SysFx unavailable for this endpoint).",
                    ),
                };
                let fx_title = format!(
                    "{} · {}",
                    self.t("Улучшения звука (SysFx)", "Audio enhancements (SysFx)"),
                    ep.name
                );
                row(ui, Mark::Audio, &fx_title, fx_desc, |ui| {
                    if let Some(disabled) = ep.enhancements_disabled {
                        let fx_enabled = !disabled;
                        if switch(ui, fx_enabled, !self.busy && ep.has_fx_key, &fx_title) {
                            let ops = crate::audio::sysfx_toggle_ops(ep, fx_enabled);
                            if !ops.is_empty() {
                                self.send(WorkerCommand::ApplyOps {
                                    title: format!(
                                        "{} · {}",
                                        if fx_enabled {
                                            self.t(
                                                "Отключить улучшения звука (SysFx)",
                                                "Disable audio enhancements (SysFx)",
                                            )
                                        } else {
                                            self.t(
                                                "Включить улучшения звука (SysFx)",
                                                "Enable audio enhancements (SysFx)",
                                            )
                                        },
                                        ep.name
                                    ),
                                    ops,
                                });
                            }
                        }
                    } else {
                        self.quick_tool(ui, self.t("Настроить", "Configure"), "sound_settings");
                    }
                });
            }
            if s.audio.endpoints.is_empty() {
                row(
                    ui,
                    Mark::Audio,
                    self.t("Выходы звука", "Outputs"),
                    &if e.outputs.is_empty() {
                        unknown.into()
                    } else {
                        e.outputs.join("  ·  ")
                    },
                    |ui| self.quick_tool(ui, self.t("Настроить", "Configure"), "sound_settings"),
                );
            }
            row(
                ui,
                Mark::Audio,
                self.t("Микрофоны и входы", "Inputs"),
                &if e.inputs.is_empty() {
                    unknown.into()
                } else {
                    e.inputs.join("  ·  ")
                },
                |ui| self.quick_tool(ui, self.t("Настроить", "Configure"), "sound_settings"),
            );
            for (index, nic) in s.network_adapters.iter().enumerate() {
                row(
                    ui,
                    Mark::Network,
                    &nic.adapter.driver_desc,
                    &format!(
                        "{}  ·  {}",
                        nic.adapter.driver_stack.label(),
                        nic.adapter.driver_version.as_deref().unwrap_or(unknown)
                    ),
                    |ui| {
                        if action(ui, self.t("Параметры", "Settings"), true) {
                            self.selected_nic_idx = index;
                            self.net_mode = NetworkMode::OriginalLlc;
                            self.net_search.clear();
                            self.open_subpage(NavTab::Network);
                        }
                    },
                );
            }
            row(
                ui,
                Mark::Gear,
                "Энергосбережение устройств",
                "Групповая запись USB недоступна. Можно проверить параметры питания Windows.",
                |ui| self.quick_tool(ui, "Питание", "power_cpl"),
            );
        });
        heading(ui, "Планы питания");
        group(ui, |ui| {
            for (name, choice) in [
                ("LLC Balanced", PowerProfileChoice::FileBalanced),
                ("LLC Ultimate", PowerProfileChoice::FileUltimate),
            ] {
                row(
                    ui,
                    Mark::Bolt,
                    name,
                    &format!("Сейчас · {}", s.power.active_name),
                    |ui| {
                        if action(ui, "Применить", !self.busy && s.power.active_guid.is_some())
                        {
                            self.send(WorkerCommand::ActivatePowerProfile(choice));
                        }
                    },
                );
            }
            if let Some((id, before)) = self.power_undo {
                row(
                    ui,
                    Mark::Timer,
                    "Вернуть предыдущую схему",
                    &before.to_string(),
                    |ui| {
                        if action(ui, "Вернуть", !self.busy && s.power.active_guid == Some(id))
                        {
                            self.send(WorkerCommand::PowerBack(id, before));
                        }
                    },
                );
            }
            self.link_row(
                ui,
                Mark::Gear,
                "Управление схемами",
                "Сравнение AC и DC, экспорт и импорт .pow.",
                "Открыть",
                NavTab::Power,
            );
        });
        for err in &e.errors {
            ui.colored_label(ACCENT_AMBER, err);
        }
    }

    pub(super) fn games(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snapshot.clone() else {
            return;
        };
        let editable = !self.busy;
        section_header(
            ui,
            self.tab,
            self.t("Игры", "Games"),
            self.t(
                "Запись экрана, графика и обработка сетевых пакетов.",
                "Capture, graphics and network processing.",
            ),
        );
        group(ui, |ui| {
            for (id, title, desc, enable, disable) in [(
                "game_bar",
                "Game Bar / DVR",
                self.t(
                    "Оверлей и фоновая запись игр.",
                    "Overlay and background capture.",
                ),
                tweaks::game_bar_enable_ops(),
                tweaks::game_bar_disable_ops(),
            )] {
                let Some(cat) = s.category(id) else { continue };
                let off = cat.summary.total > 0 && cat.summary.applied == cat.summary.total;
                let explicit_on = matches_live(&cat.rows, &enable);
                // On stock Windows 11, AllowGameDVR policy is absent and Game Bar is enabled by default.
                let stock_on = !off
                    && cat.summary.access_denied == 0
                    && cat.rows.iter().all(|r| r.error.is_none());
                let on = explicit_on || stock_on;
                row(ui, Mark::Pad, title, desc, |ui| {
                    if !off && !on {
                        if action(ui, self.t("Сверить", "Review"), true) {
                            self.windows_page = WindowsPage::Gaming;
                            self.expanded_categories.insert(id.to_string());
                            self.open_subpage(NavTab::WindowsKernel);
                        }
                    } else if switch(ui, on, editable, title) {
                        self.send(WorkerCommand::ApplyOps {
                            title: title.into(),
                            ops: if off { enable } else { disable },
                        });
                    }
                });
            }
            row(
                ui,
                Mark::Driver,
                "Приложение Xbox",
                "Установка через Microsoft Store. Для некоторых игр требуется Game Pass.",
                |ui| self.quick_tool(ui, "Поставить", "xbox"),
            );
            row(
                ui,
                Mark::Timer,
                self.t("Сбросить кэш шейдеров", "Clear shader cache"),
                self.t(
                    "Сканирует DirectX, NVIDIA, AMD и Intel кэш и показывает точный объём перед удалением.",
                    "Scans DirectX, NVIDIA, AMD and Intel caches and previews exact size before removal.",
                ),
                |ui| {
                    if action(
                        ui,
                        self.t("Проверить и сбросить", "Scan & clear"),
                        editable && !self.demo,
                    ) {
                        self.send(WorkerCommand::ScanClean(cleaner::CleanKind::ShaderCache));
                    }
                },
            );
            let disabled =
                s.mpo.len() == 2 && s.mpo.iter().all(|r| r.status == RegDiffStatus::Applied);
            let stock = s.mpo.len() == 2
                && s.mpo
                    .iter()
                    .all(|r| r.current.is_none() && r.error.is_none());
            row(
                ui,
                Mark::Monitor,
                self.t("Отключить MPO", "Disable MPO"),
                self.t(
                    "Только при мерцании или артефактах. После изменения перезагрузите ПК.",
                    "For flickering or display artifacts only. Restart after changing.",
                ),
                |ui| {
                    if (stock || disabled) && switch(ui, disabled, editable, "MPO") {
                        self.send(WorkerCommand::ApplyOps {
                            title: if disabled {
                                self.t(
                                    "Включить MPO (стандарт Windows)",
                                    "Enable MPO (Windows default)",
                                )
                            } else {
                                self.t("Отключить MPO", "Disable MPO")
                            }
                            .into(),
                            ops: if disabled {
                                tweaks::mpo_enable_ops()
                            } else {
                                tweaks::mpo_disable_ops()
                            },
                        });
                    } else if !stock && !disabled && action(ui, self.t("Проверить", "Review"), true)
                    {
                        self.open_subpage(NavTab::Recovery);
                    }
                },
            );
        });
        heading(ui, self.t("Настройки для игр", "Game settings"));
        group(ui, |ui| {
            let n = &s.nvidia;
            if n.total > 0 && n.error.is_none() {
                let pwr_max = n.power_raw == Some(1);
                row(
                    ui,
                    Mark::Bolt,
                    self.t("Режим питания видеокарты", "GPU power mode"),
                    &format!(
                        "{}{}",
                        n.power
                            .as_deref()
                            .unwrap_or(self.t("Нет данных", "Unavailable")),
                        if s.health.is_laptop {
                            self.t(
                                " · Ноутбук: режим «Всегда P0» отключён для защиты батареи",
                                " · Laptop: Always P0 disabled for battery safety",
                            )
                        } else {
                            ""
                        }
                    ),
                    |ui| {
                        if n.power_raw.is_some() {
                            if switch(ui, pwr_max, editable, "GPU Power Mode") {
                                self.send(WorkerCommand::ApplyNvDrs {
                                    label: if pwr_max {
                                        self.t(
                                            "Питание GPU → Стандарт (Optimal)",
                                            "GPU Power → Normal",
                                        )
                                        .into()
                                    } else {
                                        self.t(
                                            "Питание GPU → Максимум в играх",
                                            "GPU Power → Prefer Max Performance",
                                        )
                                        .into()
                                    },
                                    updates: nvidia::gpu_power_drs_updates(!pwr_max),
                                });
                            }
                        } else {
                            self.quick_tool(
                                ui,
                                self.t("Панель NVIDIA", "NVIDIA panel"),
                                "nvidia_panel",
                            );
                        }
                    },
                );
                let cache_unlim = n.shader_cache_limit_raw == Some(u32::MAX);
                row(
                    ui,
                    Mark::Disk,
                    self.t("Кэш шейдеров без лимита", "Unlimited shader cache"),
                    n.shader_cache
                        .as_deref()
                        .unwrap_or(self.t("Нет данных", "Unavailable")),
                    |ui| {
                        if n.shader_cache_limit_raw.is_some() {
                            if switch(ui, cache_unlim, editable, "Shader Cache Unlimited") {
                                self.send(WorkerCommand::ApplyNvDrs {
                                    label: if cache_unlim {
                                        self.t(
                                            "Лимит кэша шейдеров → 16 ГБ",
                                            "Shader Cache → 16 GB",
                                        )
                                        .into()
                                    } else {
                                        self.t(
                                            "Кэш шейдеров → Без лимита",
                                            "Shader Cache → Unlimited",
                                        )
                                        .into()
                                    },
                                    updates: nvidia::shader_cache_updates(!cache_unlim),
                                });
                            }
                        } else {
                            self.quick_tool(
                                ui,
                                self.t("Панель NVIDIA", "NVIDIA panel"),
                                "nvidia_panel",
                            );
                        }
                    },
                );
            }
            row(
                ui,
                Mark::Timer,
                self.t("Приоритет активного окна", "Foreground priority"),
                &format!(
                    "Win32PrioritySeparation  ·  {}",
                    s.win32_priority_separation
                        .map_or_else(|| "—".into(), |v| format!("0x{v:02X}"))
                ),
                |ui| {
                    if action(ui, self.t("Параметры", "Settings"), true) {
                        self.windows_page = WindowsPage::Scheduler;
                        self.open_subpage(NavTab::WindowsKernel);
                    }
                },
            );
            let mc_desc = match s.health.memory_compression {
                Some(true) => self.t(
                    "Включено (MMAgent). Отключение освобождает ЦП от сжатия, но требует больше ОЗУ и перезагрузки.",
                    "Enabled (MMAgent). Disabling saves CPU overhead but uses more RAM and requires restart.",
                ),
                Some(false) => self.t(
                    "Отключено (MMAgent). После изменения требуется ручная перезагрузка.",
                    "Disabled (MMAgent). Manual restart required after changes.",
                ),
                None if !host::is_admin() => self.t(
                    "Для чтения и изменения MMAgent требуются права администратора.",
                    "Administrator privileges are required to read and change MMAgent.",
                ),
                None => self.t(
                    "Состояние MMAgent не подтверждено.",
                    "MMAgent status could not be confirmed.",
                ),
            };
            row(
                ui,
                Mark::Gear,
                self.t("Сжатие памяти", "Memory compression"),
                mc_desc,
                |ui| {
                    if let Some(mc_on) = s.health.memory_compression {
                        if switch(ui, mc_on, editable, "Memory compression") {
                            self.send(WorkerCommand::SetMemoryCompression(!mc_on));
                        }
                    } else if !host::is_admin() && !self.demo {
                        if action(ui, self.t("Администратор", "Elevate"), editable) {
                            let screen = SECTIONS.iter().position(|t| *t == self.tab).unwrap_or(2);
                            let _ = host::relaunch_as_admin(screen);
                        }
                    } else {
                        ui.label("—");
                    }
                },
            );
            row(
                ui,
                Mark::Audio,
                self.t(
                    "Буфер звука (WASAPI IAudioClient3)",
                    "Audio buffer (WASAPI IAudioClient3)",
                ),
                &s.audio.summary_line(self.ru),
                |ui| self.quick_tool(ui, self.t("Звук", "Sound"), "sound_settings"),
            );
            if s.health.is_laptop {
                let best_ac =
                    crate::health::is_ac_overlay_best_perf(s.health.ac_power_overlay.as_deref());
                let on_ac = s.health.on_ac_power == Some(true);
                let ac_desc = if !on_ac {
                    self.t(
                        "Работа от батареи — подключите зарядку, чтобы изменить режим питания от сети (AC Overlay).",
                        "On battery — plug in AC charger to change the AC power overlay mode.",
                    )
                } else if best_ac {
                    self.t(
                        "От сети: Максимальная производительность (AC Overlay активен).",
                        "On AC: Best Performance overlay active.",
                    )
                } else {
                    self.t(
                        "От сети: Сбалансированный режим (AC Overlay).",
                        "On AC: Balanced overlay active.",
                    )
                };
                row(
                    ui,
                    Mark::Bolt,
                    self.t(
                        "Ноутбук от сети · макс. производительность",
                        "Laptop on AC · Best Performance",
                    ),
                    ac_desc,
                    |ui| {
                        if switch(ui, best_ac, editable && on_ac, "AC Power Overlay") {
                            self.send(WorkerCommand::SetAcPowerOverlay(!best_ac));
                        }
                    },
                );
            }
            for wifi in &s.intel_wifi_adapters {
                let reduced = wifi.is_reduced();
                row(
                    ui,
                    Mark::Network,
                    self.t(
                        "Wi-Fi Intel · снизить фоновый поиск сетей",
                        "Intel Wi-Fi · reduce background roaming",
                    ),
                    &format!(
                        "{} · {}",
                        wifi.driver_desc,
                        if reduced {
                            self.t(
                                "Минимальная агрессивность роуминга",
                                "Lowest roaming aggressiveness",
                            )
                        } else {
                            self.t("Стандартный поиск сетей", "Default roaming scanning")
                        }
                    ),
                    |ui| {
                        if switch(ui, reduced, editable, "Intel Wi-Fi Roaming") {
                            let ops = network::intel_wifi_low_scan_ops(wifi, !reduced);
                            if !ops.is_empty() {
                                self.send(WorkerCommand::ApplyOps {
                                    title: format!("Wi-Fi Intel · {}", wifi.driver_desc),
                                    ops,
                                });
                            }
                        }
                    },
                );
            }
            for nic in s
                .network_adapters
                .iter()
                .filter(|n| !n.adapter.is_usb_or_rndis)
            {
                let desc = if nic.moderation.is_some() {
                    self.t(
                        "Отключение может увеличить нагрузку на процессор.",
                        "Disabling this can increase CPU usage.",
                    )
                } else {
                    self.t(
                        "Драйвер не подтвердил доступность настройки.",
                        "Driver support could not be confirmed.",
                    )
                };
                row(
                    ui,
                    Mark::Network,
                    self.t(
                        "Отключить модерацию прерываний",
                        "Disable interrupt moderation",
                    ),
                    &format!("{}  ·  {desc}", nic.adapter.driver_desc),
                    |ui| {
                        if let Some(on) = nic.moderation {
                            if switch(ui, !on, editable, "Interrupt moderation") {
                                self.send(WorkerCommand::ApplyNetwork {
                                    expected_adapter: nic.adapter.clone(),
                                    mode: if on {
                                        NetworkMode::ModerationOff
                                    } else {
                                        NetworkMode::ModerationOn
                                    },
                                });
                            }
                        } else {
                            ui.label("—");
                        }
                    },
                );
            }
        });
    }

    pub(super) fn look(&mut self, ui: &mut egui::Ui) {
        section_header(
            ui,
            self.tab,
            self.t("Вид и время", "Appearance and time"),
            self.t(
                "Оформление Windows, масштаб и часы.",
                "Windows personalisation, scaling and clock.",
            ),
        );
        group(ui, |ui| {
            ui.add_space(12.);
            ui.label(RichText::new("Оформление").family(semibold()));
            ui.add_space(10.);
            ui.columns(3, |cols| {
                for (i, ui) in cols.iter_mut().enumerate() {
                    let (r, res) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 100.),
                        Sense::click(),
                    );
                    if res.clicked() {
                        self.theme = i;
                        self.persist_ui_prefs();
                    }
                    let slot = ui.painter().add(egui::Shape::Noop);
                    draw_ribbon(
                        ui,
                        slot,
                        r,
                        [
                            Color32::from_rgb(0, 83, 255),
                            Color32::GRAY,
                            Color32::LIGHT_BLUE,
                        ][i],
                    );
                    let mut icon = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(egui::Rect::from_center_size(r.center(), Vec2::splat(44.))),
                    );
                    draw_exovance_emblem(&mut icon, 44.);
                    if i == self.theme || res.has_focus() {
                        ui.painter().rect_stroke(
                            r,
                            18.,
                            Stroke::new(2.0_f32, Color32::WHITE),
                            egui::StrokeKind::Inside,
                        );
                    }
                    ui.vertical_centered(|ui| {
                        ui.add_space(6.);
                        ui.label(["Синее", "Графит", "Лёд"][i]);
                    });
                }
            });
            ui.add_space(8.);
            row(
                ui,
                Mark::Palette,
                self.t("Оформление Windows", "Windows personalisation"),
                self.t(
                    "Выше выбирается акцент Studio (сохраняется между запусками). Обои и панель задач Windows настраиваются отдельно.",
                    "Studio accent above persists across restarts. Windows wallpaper and taskbar are configured separately.",
                ),
                |ui| self.quick_tool(ui, self.t("Темы", "Themes"), "themes"),
            );
            row(
                ui,
                Mark::Monitor,
                "Прозрачность панели задач",
                "Прозрачность и цвета выбираются в Windows.",
                |ui| self.quick_tool(ui, "Оформление", "personalization"),
            );
            row(
                ui,
                Mark::Driver,
                "StartAllBack",
                "Управление установленными приложениями.",
                |ui| self.quick_tool(ui, "Приложения", "apps"),
            );
            let cur_tz = self
                .snapshot
                .as_ref()
                .and_then(|s| s.health.timezone_id.clone())
                .unwrap_or_else(|| self.t("Неизвестно", "Unknown").into());
            let tz_list = self
                .snapshot
                .as_ref()
                .map(|s| s.health.available_timezones.clone())
                .unwrap_or_default();
            row_wide(
                ui,
                Mark::Timer,
                self.t("Часовой пояс", "Time zone"),
                &format!("{}: {cur_tz}", self.t("Сейчас", "Current")),
                |ui| {
                    if !tz_list.is_empty() {
                        let changed = !self.selected_tz.is_empty() && self.selected_tz != cur_tz;
                        if action(ui, self.t("Применить", "Apply"), !self.busy && changed)
                        {
                            self.send(WorkerCommand::SetTimezone(self.selected_tz.clone()));
                        }
                        let selected_display = tz_list
                            .iter()
                            .find(|(id, _)| id == &self.selected_tz)
                            .map(|(_, disp)| disp.as_str())
                            .unwrap_or(self.selected_tz.as_str());
                        egui::ComboBox::from_id_salt("studio_tz_combo")
                            .width(180.)
                            .selected_text(selected_display)
                            .show_ui(ui, |ui| {
                                for (id, disp) in &tz_list {
                                    ui.selectable_value(&mut self.selected_tz, id.clone(), disp);
                                }
                            });
                    } else {
                        self.quick_tool(ui, self.t("Часы", "Clock"), "datetime");
                    }
                },
            );
        });
    }
    fn health_rows(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snapshot.clone() else {
            return;
        };
        heading(ui, self.t("Проверка Windows", "Windows checks"));
        group(ui, |ui| {
            let h = &s.health;
            let reserved = match h.reserved_storage {
                Some(true) => self.t(
                    "Включено. Windows может использовать место для обновлений.",
                    "Enabled. Windows may use space for updates.",
                ),
                Some(false) => self.t("Выключено", "Disabled"),
                None => self.t(
                    "Статус недоступен. Для DISM нужны права администратора.",
                    "Unavailable. DISM requires administrator access.",
                ),
            };
            row(
                ui,
                Mark::Disk,
                self.t("Зарезервированное хранилище", "Reserved storage"),
                reserved,
                |ui| self.quick_tool(ui, self.t("Обновления", "Updates"), "updates"),
            );
            let count = h
                .media_sessions
                .map_or_else(|| "—".into(), |v| v.to_string());
            row(
                ui,
                Mark::Music,
                self.t("Медиасеансы Windows", "Windows media sessions"),
                &format!("{}  {count}", self.t("Видимых сеансов", "Visible sessions")),
                |ui| self.quick_tool(ui, self.t("Звук", "Audio"), "sound_settings"),
            );
            let sb_text = match h.secure_boot {
                Some(true) => format!(
                    "{}{}",
                    self.t("Включён", "Enabled"),
                    h.uefi_ca_2023
                        .as_deref()
                        .map(|c| format!(" · UEFI CA 2023: {c}"))
                        .unwrap_or_default()
                ),
                Some(false) => self.t("Выключен", "Disabled").into(),
                None => self.t("Не подтверждён", "Unavailable").into(),
            };
            row(
                ui,
                Mark::Driver,
                "Secure Boot & UEFI CA 2023",
                &sb_text,
                |ui| self.quick_tool(ui, self.t("Безопасность", "Security"), "security"),
            );
            let wu_broken = crate::health::broken_wu_repair_ops(h);
            let wu_desc = if wu_broken.is_empty() {
                self.t(
                    "Все ключевые службы Windows Update (wuauserv, UsoSvc, BITS, CryptSvc, BFE) активны.",
                    "All critical Windows Update services (wuauserv, UsoSvc, BITS, CryptSvc, BFE) are intact.",
                )
                .to_owned()
            } else {
                let names: Vec<_> = h
                    .wu_services
                    .iter()
                    .filter(|v| v.start == Some(4))
                    .map(|v| v.name.as_str())
                    .collect();
                format!(
                    "{}: {}",
                    self.t("Отключены службы WU", "Disabled WU services"),
                    names.join(", ")
                )
            };
            row(
                ui,
                Mark::Gear,
                self.t("Службы Windows Update", "Windows Update services"),
                &wu_desc,
                |ui| {
                    if !wu_broken.is_empty() {
                        if action(ui, self.t("Починить", "Repair"), !self.busy) {
                            self.send(WorkerCommand::ApplyOps {
                                title: self
                                    .t("Восстановить службы Windows Update", "Repair WU services")
                                    .into(),
                                ops: wu_broken.clone(),
                            });
                        }
                    } else {
                        self.quick_tool(ui, self.t("Обновления", "Updates"), "updates");
                    }
                },
            );
            for svc in &h.media_services {
                let state = match svc.running {
                    Some(true) => self.t("Работает", "Running"),
                    Some(false) => self.t("Остановлена", "Stopped"),
                    None => "—",
                };
                row(ui, Mark::Audio, &svc.name, state, |ui| {
                    ui.label(if svc.start == Some(4) {
                        self.t("Отключена", "Disabled")
                    } else {
                        ""
                    });
                });
            }
        });
    }
}

fn matches_live(rows: &[RegEntryAudit], target: &[RegEntrySpec]) -> bool {
    !target.is_empty()
        && target.iter().all(|op| {
            rows.iter().any(|r| {
                r.hive == op.hive
                    && r.subkey.eq_ignore_ascii_case(&op.subkey)
                    && r.name.eq_ignore_ascii_case(&op.name)
                    && r.status != RegDiffStatus::AccessDenied
                    && r.error.is_none()
                    && match &op.action {
                        registry::RegAction::Set { value, .. } => r.current.as_ref() == Some(value),
                        registry::RegAction::DeleteValue => r.current.is_none(),
                    }
            })
        })
}
