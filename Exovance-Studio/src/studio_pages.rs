use super::*;
use egui::emath::GuiRounding;

#[derive(Clone, Copy)]
enum Mark {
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
        _ => Mark::Gear,
    };
    symbol(ui, mark, size, color);
}

fn group(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(25, 25, 34, 236))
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
    let action_space = if full < 580. { 134. } else { 170. };
    let area = ui
        .horizontal(|ui| {
            ui.set_width(full);
            ui.set_min_height(65.);
            ui.spacing_mut().item_spacing.x = 12.;
            symbol(ui, mark, 19., TEXT_PRIMARY);
            ui.vertical(|ui| {
                ui.set_width((full - action_space - 43.).max(164.));
                ui.add_space(12.);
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
                ui.add_space(12.);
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
            Color32::from_rgba_unmultiplied(255, 255, 255, 14),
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
            self.send(if tool == "hz" {
                WorkerCommand::ApplyMaxRefreshRate
            } else {
                WorkerCommand::LaunchTool(tool.into())
            });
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
                    if action(ui, self.t("Параметры", "Settings"), found.is_some()) {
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
            if n.total > 0 || n.error.is_some() {
                let info = n.error.clone().unwrap_or_else(|| {
                    if n.unavailable == 0 {
                        return format!(
                            "{}  {} / {}",
                            self.t("Сверка с V5 для ПК", "V5 desktop sample"),
                            n.matched,
                            n.total
                        );
                    }
                    format!(
                        "{}  {} / {}   ·   {} {}",
                        self.t("Сверка с V5 для ПК", "V5 desktop sample"),
                        n.matched,
                        n.total,
                        self.t("нет данных", "unavailable"),
                        n.unavailable
                    )
                });
                row(
                    ui,
                    Mark::Driver,
                    self.t("Базовый профиль NVIDIA", "NVIDIA Base Profile"),
                    &info,
                    |ui| self.quick_tool(ui, "Inspector", "nvpi"),
                );
            }
        });
        heading(ui, self.t("Экран", "Display"));
        group(ui, |ui| {
            for (i, d) in e.monitors.iter().enumerate() {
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
                    if i == 0 && e.monitors.iter().any(|d| d.max_hz > d.hz && d.hz > 1) {
                        self.quick_tool(ui, self.t("Макс. на всех", "Max on all"), "hz");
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
                    |ui| self.quick_tool(ui, "Inspector", "nvpi"),
                );
                row(
                    ui,
                    Mark::Palette,
                    self.t("Насыщенность и масштабирование", "Vibrance and scaling"),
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
                self.t("Устройства и прерывания", "Devices and interrupts"),
                self.t(
                    "Контроллеры USB и привязка IRQ к ядрам процессора.",
                    "USB controllers and processor affinity.",
                ),
                |ui| self.quick_tool(ui, "Device Tweaker", "device_tweaker"),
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
        let editable = !self.demo && !self.busy;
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
            for (id, title, desc, enable, disable) in [
                (
                    "game_bar",
                    "Game Bar / DVR",
                    self.t(
                        "Оверлей и фоновая запись игр.",
                        "Overlay and background capture.",
                    ),
                    tweaks::game_bar_enable_ops(),
                    tweaks::game_bar_disable_ops(),
                ),
                (
                    "game_mode",
                    self.t("Игровой режим", "Game Mode"),
                    self.t(
                        "Планирование ресурсов Windows для игр.",
                        "Windows resource management for games.",
                    ),
                    tweaks::game_mode_enable_ops(),
                    tweaks::game_mode_disable_ops(),
                ),
                (
                    "fso",
                    self.t("Полноэкранная оптимизация", "Fullscreen optimizations"),
                    self.t(
                        "Режим вывода полноэкранных игр.",
                        "Presentation mode for fullscreen games.",
                    ),
                    tweaks::fso_enable_ops(),
                    tweaks::fso_disable_ops(),
                ),
            ] {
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
                    (self.t("Питание видеокарты", "GPU power mode"), &n.power),
                    (self.t("Кэш шейдеров", "Shader cache"), &n.shader_cache),
                    (self.t("Низкая задержка", "Low latency"), &n.low_latency),
                ] {
                    row(
                        ui,
                        Mark::Bolt,
                        title,
                        val.as_deref()
                            .unwrap_or(self.t("Нет данных", "Unavailable")),
                        |ui| self.quick_tool(ui, "Inspector", "nvpi"),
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
        let Some(s) = self.snapshot.clone() else {
            return;
        };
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
            for (m, title, desc, tool) in [
                (
                    Mark::Palette,
                    self.t("Цвет и фон", "Colour and background"),
                    self.t(
                        "Системная тема и обои рабочего стола.",
                        "System theme and desktop wallpaper.",
                    ),
                    "personalization",
                ),
                (
                    Mark::Monitor,
                    self.t("Масштаб", "Scale"),
                    &format!("Studio  ·  {:.0}%", 100. * ui.painter().pixels_per_point()),
                    "display_settings",
                ),
                (
                    Mark::Timer,
                    self.t("Дата и время", "Date and time"),
                    self.t(
                        "Часовой пояс и синхронизация часов.",
                        "Time zone and clock synchronisation.",
                    ),
                    "datetime",
                ),
            ] {
                row(ui, m, title, desc, |ui| {
                    self.quick_tool(ui, "Windows", tool)
                });
            }
        });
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
