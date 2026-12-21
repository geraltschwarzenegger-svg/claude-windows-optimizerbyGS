use super::*;

impl ExovanceGuiApp {
    pub(in crate::gui) fn plan_details(&self, ui: &mut egui::Ui, cmd: &WorkerCommand) {
        if self.demo {
            ui.colored_label(
                ACCENT_AMBER,
                "Деморежим · только просмотр. Запись отключена.",
            );
        }
        if cmd.elevated() && !host::is_admin() && !self.demo {
            ui.label("Нужны права администратора. После UAC откроется новое окно для повторной проверки и подтверждения.");
        }
        let Some(s) = self.snapshot.as_ref() else {
            return;
        };
        match cmd {
            WorkerCommand::V5(a, _) => {
                ui.label("Глобальный профиль NVIDIA · закройте игры и перезапустите их после применения. Перезагрузка ПК обычно не нужна.");
                ui.label("Сохраняется копия DRS. Недоступные и защищённые параметры пропускаются.");
                ScrollArea::vertical().max_height(190.).show(ui, |ui| {
                    for v in &a.settings {
                        if let Some(reason) = &v.error {
                            ui.label(format!("{} · пропуск · {reason}", v.name));
                        } else if let Some(x) = v.current {
                            if x != v.expected || v.restore_default {
                                ui.label(format!("{} · {x:#010X} → {:#010X}", v.name, v.expected));
                            }
                        }
                    }
                });
            }
            WorkerCommand::ActivatePowerProfile(_)
            | WorkerCommand::PowerBack(..)
            | WorkerCommand::SwitchPowerScheme(_) => {
                ui.label(format!("Сейчас · {}\nОбласть · весь ПК, питание от сети и батареи. Перезагрузка не нужна.",s.power.active_name));
            }
            WorkerCommand::ApplyGpu { ops, .. } | WorkerCommand::ApplyOps { ops, .. } => {
                if let WorkerCommand::ApplyGpu { expected, .. } = cmd {
                    ui.label(&expected.name);
                }
                ui.label(
                    "Исходные значения сохранятся в JSON. Может потребоваться перезагрузка ПК.",
                );
                ScrollArea::vertical().max_height(180.).show(ui, |ui| {
                    for op in ops {
                        let target = match &op.action {
                            registry::RegAction::Set { value, .. } => value.display_short(),
                            registry::RegAction::DeleteValue => "удалить".to_string(),
                        };
                        ui.label(format!(
                            "{}\\{} · {} → {target}",
                            op.hive.as_prefix(),
                            op.subkey,
                            op.name
                        ));
                    }
                });
            }
            WorkerCommand::RestoreBackup(b) => {
                ui.label("После восстановления может потребоваться перезагрузка ПК.");
                ScrollArea::vertical().max_height(160.).show(ui, |ui| {
                    for e in &b.entries {
                        ui.label(format!(
                            "{} · {} → {}",
                            e.subkey,
                            e.name,
                            e.previous
                                .as_ref()
                                .map_or_else(|| "удалить".to_string(), RegValue::display_short)
                        ));
                    }
                });
            }
            WorkerCommand::ApplyNetwork {
                expected_adapter,
                mode,
            } => {
                ui.label("Для активации изменений может потребоваться перезагрузка ПК.");
                ScrollArea::vertical().max_height(160.).show(ui, |ui| {
                    for op in
                        network::build_network_ops(std::slice::from_ref(expected_adapter), *mode)
                    {
                        let target = match &op.action {
                            registry::RegAction::Set { value, .. } => value.display_short(),
                            registry::RegAction::DeleteValue => "удалить".into(),
                        };
                        ui.label(format!("{} → {target}", op.name));
                    }
                });
            }
            WorkerCommand::ApplyMaxRefreshRate(d) => {
                ui.label(format!("{} × {}. Затронут только выбранный выход, в том числе клоны. Если режим не подтвердится, Studio попробует вернуть исходную частоту. При запросе Windows потребуется перезагрузка.",d.current_width,d.current_height));
            }
            _ => {}
        }
    }

    pub(in crate::gui) fn home(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snapshot.clone() else {
            return;
        };
        let (a, t) = s.total_registry_audited();
        let w = ui.available_width();
        let slot = ui.painter().add(egui::Shape::Noop);
        let hero=Frame::new().inner_margin(Margin::symmetric(26,42)).show(ui,|ui|{
        ui.set_width(ui.available_width());
        ui.horizontal(|ui|{
            let (r,_)=ui.allocate_exact_size(Vec2::splat(if w>620.{136.}else{96.}),Sense::hover());
            let c=r.center();let radius=r.width()/2.-5.;
            ui.painter().circle_stroke(c,radius,Stroke::new(9.0_f32,Color32::from_white_alpha(42)));
            if a>0 && t>0{
                let n=((a as f32/t as f32)*160.).round() as usize;
                let points=(0..=n.max(1)).map(|k| c+egui::Vec2::angled((k as f32 /160.-0.25)*std::f32::consts::TAU)*radius).collect();
                ui.painter().add(egui::Shape::line(points,Stroke::new(9.0_f32,Color32::WHITE)));
            }
            ui.painter().text(c-egui::vec2(0.,10.),egui::Align2::CENTER_CENTER,a.to_string(),FontId::new(if w>620.{42.}else{28.},semibold()),TEXT_PRIMARY);
            ui.painter().text(c+egui::vec2(0.,23.),egui::Align2::CENTER_CENTER,format!("из {t}"),FontId::proportional(13.),TEXT_SECONDARY);
            ui.add_space(6.);
            ui.vertical(|ui|{
                ui.set_width((w*0.49).max(220.));
                ui.label(RichText::new(self.t("Проверка настроек","Settings check")).family(semibold()).size(24.));
                ui.label("Совпадения с наборами Studio. Число не отражает скорость или исправность ПК.");
                ui.add_space(4.);
                if ui.add_enabled(!self.busy,egui::Button::new(RichText::new(self.t("Проверить сейчас","Check now")).color(BG_CANVAS).family(semibold())).corner_radius(18.).fill(Color32::WHITE).min_size(egui::vec2(148.,32.))).clicked(){self.send(WorkerCommand::Refresh);}
            });
        });
    });
        draw_ribbon(ui, slot, hero.response.rect, Color32::from_rgb(0, 83, 255));
        ui.add_space(4.);
        group(ui, |ui| {
            self.link_row(
                ui,
                Mark::Bolt,
                "Питание",
                &s.power.active_name,
                "Показать",
                NavTab::Power,
            );
            self.link_row(
                ui,
                Mark::Chip,
                &s.cpu.name,
                &format!(
                    "{} ядер · {} потоков · видеоадаптеров {}",
                    s.cpu.physical_cores,
                    s.cpu.logical_threads,
                    s.equipment.gpus.len()
                ),
                "Железо",
                NavTab::Hardware,
            );
            self.link_row(
                ui,
                Mark::Driver,
                "Профиль ПК",
                if self.saved_profile.is_some() {
                    "Доступно сравнение сохранённых параметров с текущими."
                } else {
                    "Сохраните свою конфигурацию для сравнения после обновлений."
                },
                "Подробнее",
                NavTab::Details,
            );
        });
        self.startup_card(ui);
        heading(ui, "Инструменты Studio");
        group(ui, |ui| {
            self.link_row(
                ui,
                Mark::Timer,
                "Резервные копии",
                "Проверить значения перед откатом.",
                "Открыть",
                NavTab::Recovery,
            );
            row(
                ui,
                Mark::Disk,
                "Отчёт JSON",
                "Локальная диагностика текущего ПК.",
                |ui| {
                    if action(ui, "Сохранить", !self.busy && !self.demo) {
                        self.send(WorkerCommand::ExportDiagnostics);
                    }
                },
            );
        });
    }

    pub(in crate::gui) fn system_page(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snapshot.clone() else {
            return;
        };
        section_header(
            ui,
            self.tab,
            "Windows",
            "Печать, поиск, приложения и безопасность Windows.",
        );
        group(ui, |ui| {
            for (name, title, tool, icon) in [
                ("Spooler", "Печать", "printers", Mark::Driver),
                ("WSearch", "Поиск по файлам", "search", Mark::Gear),
            ] {
                let svc = s.services.iter().find(|r| r.name == name);
                let mode = svc.and_then(|r| r.current_start);
                let text = format!(
                    "{name} · тип запуска · {}. Может потребоваться перезагрузка.",
                    ServiceStateRow::start_mode_label(mode, self.ru)
                );
                row(ui, icon, title, &text, |ui| {
                    if let Some(v @ 2..=4) = mode {
                        if switch(ui, v != 4, !self.busy, title) {
                            let new = if v == 4 {
                                svc.unwrap().default_start
                            } else {
                                4
                            };
                            self.send(WorkerCommand::ApplyOps {
                                title: title.into(),
                                ops: vec![RegEntrySpec::dword(
                                    Hive::Hklm,
                                    format!(r"SYSTEM\CurrentControlSet\Services\{name}"),
                                    "Start",
                                    new,
                                    false,
                                )],
                            });
                        }
                    } else {
                        self.quick_tool(ui, "Windows", tool);
                    }
                });
            }
            for (icon, title, desc, tool) in [
                (
                    Mark::Pad,
                    "Microsoft Store",
                    "Открыть магазин Windows.",
                    "store",
                ),
                (
                    Mark::Network,
                    "Bluetooth",
                    "Подключение и состояние устройств в Windows.",
                    "bluetooth",
                ),
                (
                    Mark::Driver,
                    "Microsoft Defender",
                    "Проверить состояние защиты в Windows.",
                    "security",
                ),
                (
                    Mark::Chip,
                    "Целостность памяти (VBS)",
                    "Сведения доступны в разделе «Безопасность устройства».",
                    "security",
                ),
                (
                    Mark::Timer,
                    "Автообновление Windows",
                    "Проверить обновления системы.",
                    "updates",
                ),
                (
                    Mark::Driver,
                    "Драйверы через Windows Update",
                    "Проверить дополнительные обновления.",
                    "updates",
                ),
                (
                    Mark::Network,
                    "Брандмауэр Windows",
                    "Проверить состояние профилей сети.",
                    "security",
                ),
                (
                    Mark::Driver,
                    "Проверка CFG в программах",
                    "Защита от эксплойтов. Управляется Windows.",
                    "security",
                ),
                (
                    Mark::Chip,
                    "Защиты процессов (SEHOP, Spectre, Meltdown)",
                    "Изменение системной защиты отключено в Studio.",
                    "security",
                ),
            ] {
                row(ui, icon, title, desc, |ui| {
                    self.quick_tool(ui, "Открыть", tool)
                });
            }
        });
        heading(ui, "Дополнительно");
        group(ui, |ui| {
            self.link_row(
                ui,
                Mark::Gear,
                "Ядро и таймеры",
                "Планировщик, мышь и игровые настройки.",
                "Подробнее",
                NavTab::WindowsKernel,
            );
            self.link_row(
                ui,
                Mark::Timer,
                "Службы",
                "Типы запуска служб Windows.",
                "Показать",
                NavTab::Services,
            );
        });
    }

    pub(in crate::gui) fn maintenance(&mut self, ui: &mut egui::Ui) {
        section_header(
            ui,
            self.tab,
            "Обслуживание",
            "Место на диске, автозагрузка и проверка настроек ПК.",
        );
        group(ui, |ui| {
            row(
                ui,
                Mark::Disk,
                "Место на диске",
                "Откройте хранилище Windows, чтобы выбрать временные файлы для удаления.",
                |ui| self.quick_tool(ui, "Хранилище", "storage"),
            );
            row(
                ui,
                Mark::Driver,
                "Что запускается вместе с Windows",
                "Просмотреть записи Run. Для управления откройте параметры Windows.",
                |ui| {
                    if action(ui, "Показать", true) {
                        self.show_startup = !self.show_startup;
                    }
                },
            );
            if self.show_startup {
                self.startup_card(ui);
                row(
                    ui,
                    Mark::Timer,
                    "Приложения при входе",
                    "Управление автозагрузкой.",
                    |ui| self.quick_tool(ui, "Windows", "startup"),
                );
            }
            row(
                ui,
                Mark::Timer,
                "Проверка при входе в Windows",
                "Фоновый агент не устанавливается. Доступна ручная проверка.",
                |ui| {
                    if action(ui, "Проверить", !self.busy) {
                        self.send(WorkerCommand::Refresh);
                    }
                },
            );
        });
        self.health_rows(ui);
    }
    pub(in crate::gui) fn experiments(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snapshot.clone() else {
            return;
        };
        section_header(
            ui,
            self.tab,
            "Эксперименты",
            "Меняйте по одному параметру и проверяйте работу игры.",
        );
        group(ui, |ui| {
            row(
                ui,
                Mark::Shuffle,
                "Прерывания по ядрам",
                "Раскладка IRQ для этого ПК не подтверждена. Автопривязка недоступна.",
                |ui| {
                    switch(ui, false, false, "IRQ");
                },
            );
            row(
                ui,
                Mark::Audio,
                "MMCSS · приоритеты звука и сети",
                &format!(
                    "Тип запуска · {}. При сбоях аудио проверьте профиль.",
                    ServiceStateRow::start_mode_label(s.mmcss_start, true)
                ),
                |ui| {
                    if let Some(v @ 2..=4) = s.mmcss_start {
                        if switch(ui, v != 4, !self.busy, "MMCSS") {
                            self.send(WorkerCommand::ApplyOps {
                                title: "Служба MMCSS".into(),
                                ops: if v == 4 {
                                    tweaks::mmcss_enable_ops()
                                } else {
                                    tweaks::mmcss_disable_ops()
                                },
                            });
                        }
                    }
                    if action(ui, "Звук заикается", !self.busy && s.mmcss_start.is_some())
                    {
                        self.send(WorkerCommand::ApplyOps {
                            title: "Профиль звука MMCSS".into(),
                            ops: tweaks::mmcss_fix_audio_stutters_ops(),
                        });
                    }
                },
            );
        });
    }
}
