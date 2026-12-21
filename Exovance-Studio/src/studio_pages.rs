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
    let full = ui.available_width();
    let action_space = if full < 580. { 150. } else { 183. };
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
                self.tab = tab;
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
                            self.tab = NavTab::GpuStudio;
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
                        Err(e) => row(ui, Mark::Timer, "Откат NVIDIA недоступен", &e, |_| {}),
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
            if n.total > 0 {
                row(
                    ui,
                    Mark::Driver,
                    "G-SYNC",
                    &format!(
                        "{}  ·  {}",
                        n.gsync.as_deref().unwrap_or(unknown),
                        self.t(
                            "Настройка профиля. Поддержку монитора проверьте отдельно.",
                            "Profile only. Check display support separately."
                        )
                    ),
                    |ui| self.quick_tool(ui, "Панель NVIDIA", "nvidia_panel"),
                );
                row(
                    ui,
                    Mark::Palette,
                    self.t("Насыщенность", "Vibrance"),
                    self.t(
                        "Настройте цвет и режим вывода в панели NVIDIA.",
                        "Adjust colour and scaling in the NVIDIA panel.",
                    ),
                    |ui| {
                        self.quick_tool(ui, self.t("Панель NVIDIA", "NVIDIA panel"), "nvidia_panel")
                    },
                );
            }
        });
        if n.total > 0 {
            group(ui, |ui| {
                row(
                    ui,
                    Mark::Monitor,
                    "Масштабирование",
                    "Режим вывода выбирается в панели NVIDIA.",
                    |ui| self.quick_tool(ui, "Панель NVIDIA", "nvidia_panel"),
                )
            });
        }
        heading(ui, self.t("Звук и устройства", "Sound and devices"));
        group(ui, |ui| {
            for (title, items) in [
                (self.t("Выходы звука", "Outputs"), &e.outputs),
                (self.t("Микрофоны и входы", "Inputs"), &e.inputs),
            ] {
                row(
                    ui,
                    Mark::Audio,
                    title,
                    &if items.is_empty() {
                        unknown.into()
                    } else {
                        items.join("  ·  ")
                    },
                    |ui| self.quick_tool(ui, self.t("Настроить", "Configure"), "sound_settings"),
                );
            }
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
                            self.tab = NavTab::Network;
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
                let on = matches_live(&cat.rows, &enable);
                row(ui, Mark::Pad, title, desc, |ui| {
                    if !off && !on {
                        if action(ui, self.t("Сверить", "Review"), true) {
                            self.tab = NavTab::WindowsKernel;
                            self.windows_page = WindowsPage::Gaming;
                            self.expanded_categories.insert(id.to_string());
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
                "Сбросить кэш шейдеров",
                "В хранилище Windows выберите временные файлы и кэш шейдеров DirectX.",
                |ui| self.quick_tool(ui, "Хранилище", "storage"),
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
                    if stock && switch(ui, false, editable, "MPO") {
                        self.send(WorkerCommand::ApplyOps {
                            title: self.t("Отключить MPO", "Disable MPO").into(),
                            ops: tweaks::mpo_disable_ops(),
                        });
                    } else if !stock
                        && action(
                            ui,
                            if disabled {
                                self.t("Откат из копии", "Use backup")
                            } else {
                                self.t("Проверить", "Review")
                            },
                            true,
                        )
                    {
                        self.tab = NavTab::Recovery;
                    }
                },
            );
        });
        heading(ui, self.t("Настройки для игр", "Game settings"));
        group(ui, |ui| {
            let n = &s.nvidia;
            if n.total > 0 {
                for (title, val) in [
                    (
                        self.t("Режим питания видеокарты", "GPU power mode"),
                        &n.power,
                    ),
                    (
                        self.t("Кэш шейдеров без лимита", "Shader cache limit"),
                        &n.shader_cache,
                    ),
                ] {
                    row(
                        ui,
                        Mark::Bolt,
                        title,
                        val.as_deref()
                            .unwrap_or(self.t("Нет данных", "Unavailable")),
                        |ui| self.quick_tool(ui, "Панель NVIDIA", "nvidia_panel"),
                    );
                }
            }
            self.link_row(
                ui,
                Mark::Timer,
                self.t("Приоритет активного окна", "Foreground priority"),
                &format!(
                    "Win32PrioritySeparation  ·  {}",
                    s.win32_priority_separation
                        .map_or_else(|| "—".into(), |v| format!("0x{v:02X}"))
                ),
                self.t("Параметры", "Settings"),
                NavTab::WindowsKernel,
            );
            row(
                ui,
                Mark::Gear,
                "Сжатие памяти",
                "Состояние не подтверждено. Изменение недоступно.",
                |_| {},
            );
            row(
                ui,
                Mark::Audio,
                "Малый буфер звука",
                "Размер буфера драйвера не определён.",
                |ui| self.quick_tool(ui, "Звук", "sound_settings"),
            );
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
            row(ui,Mark::Palette,"Оформление Windows","Выше меняется подсветка Studio до закрытия окна. Обои и панель задач настраиваются отдельно.",|ui|self.quick_tool(ui,"Темы","themes"));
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
            row(
                ui,
                Mark::Timer,
                "Часовой пояс",
                "Выберите регион и синхронизируйте часы в Windows.",
                |ui| self.quick_tool(ui, "Часы", "datetime"),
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
