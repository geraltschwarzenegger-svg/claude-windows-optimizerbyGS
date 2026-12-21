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
            WorkerCommand::SetNvVibrance(pct) => {
                let cur = s
                    .nvidia
                    .display
                    .vibrance
                    .map_or_else(|| "—".into(), |v| format!("{v}%"));
                ui.label(format!(
                    "{}: {cur} → {pct}% (стандарт: {}%)",
                    self.t("Насыщенность", "Digital Vibrance"),
                    s.nvidia.display.vibrance_default
                ));
            }
            WorkerCommand::SetNvScaling(mode) => {
                let cur = s
                    .nvidia
                    .display
                    .scaling
                    .map_or(self.t("Неизвестно", "Unknown"), |m| {
                        m.label(self.ru)
                    });
                ui.label(format!(
                    "{}: {cur} → {}",
                    self.t("Масштабирование", "GPU Scaling"),
                    mode.label(self.ru)
                ));
            }
            WorkerCommand::ApplyNvDrs { label, updates } => {
                ui.label(format!("NVIDIA Base Profile · {label}"));
                for (id, val) in updates {
                    let target = val.map_or_else(
                        || self.t("По умолчанию драйвера", "Driver default").into(),
                        |v| format!("0x{v:08X}"),
                    );
                    ui.monospace(format!("0x{id:08X} → {target}"));
                }
            }
            WorkerCommand::ExecuteClean(_, plan) => {
                ui.label(format!(
                    "{}: {} ({} {})",
                    self.t("Будет проверено к удалению", "Eligible for removal"),
                    cleaner::format_bytes(plan.total_bytes),
                    plan.total_files,
                    self.t("файлов", "files")
                ));
                ScrollArea::vertical().max_height(170.).show(ui, |ui| {
                    for t in &plan.targets {
                        if t.file_count > 0 {
                            ui.label(format!(
                                "{} · {} ({} {})",
                                t.label,
                                cleaner::format_bytes(t.total_bytes),
                                t.file_count,
                                self.t("ф.", "f.")
                            ));
                        }
                    }
                });
            }
            WorkerCommand::SetAcPowerOverlay(best) => {
                let cur =
                    if crate::health::is_ac_overlay_best_perf(s.health.ac_power_overlay.as_deref())
                    {
                        self.t("Максимальная производительность", "Best Performance")
                    } else {
                        self.t("Сбалансированный / стандарт", "Balanced / default")
                    };
                let target = if *best {
                    self.t("Максимальная производительность", "Best Performance")
                } else {
                    self.t("Сбалансированный", "Balanced")
                };
                ui.label(format!("{cur} → {target}"));
            }
            WorkerCommand::SetMemoryCompression(enable) => {
                let cur = match s.health.memory_compression {
                    Some(true) => self.t("Включено", "Enabled"),
                    Some(false) => self.t("Отключено", "Disabled"),
                    None => self.t("Не определено", "Unknown"),
                };
                let target = if *enable {
                    self.t("Включено", "Enabled")
                } else {
                    self.t("Отключено", "Disabled")
                };
                ui.label(format!("{cur} → {target}"));
                if let Some(st) = s.health.sysmain_start {
                    ui.label(format!(
                        "SysMain: {}",
                        ServiceStateRow::start_mode_label(Some(st), self.ru)
                    ));
                }
            }
            WorkerCommand::SetTimezone(tz) => {
                let cur = s
                    .health
                    .timezone_id
                    .as_deref()
                    .unwrap_or(self.t("Неизвестно", "Unknown"));
                ui.label(format!("{cur} → {tz}"));
            }
            WorkerCommand::RunWizard { steps, .. } => {
                ui.label(self.t(
                    "Будут выполнены выбранные шаги с резервным копированием и проверкой каждого этапа:",
                    "The following steps will run sequentially with backups and readback verification:",
                ));
                ScrollArea::vertical().max_height(170.).show(ui, |ui| {
                    for (idx, id) in steps.iter().enumerate() {
                        if let Some(step) = self.wizard_steps.iter().find(|st| st.id == *id) {
                            ui.label(format!("{}. {}", idx + 1, step.title(self.ru)));
                        }
                    }
                });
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
        draw_ribbon(
            ui,
            slot,
            hero.response.rect,
            ui.ctx()
                .data(|d| d.get_temp::<Color32>(egui::Id::new("studio_tint")))
                .unwrap_or(Color32::from_rgb(0, 83, 255)),
        );
        ui.add_space(4.);
        group(ui, |ui| {
            row(
                ui,
                Mark::Bolt,
                self.t("Мастер настройки ПК (0 → 100%)", "Guided PC Setup (0 → 100%)"),
                self.t(
                    "Пошаговая автоматическая настройка питания, планировщика, NVIDIA V5, сети и MMCSS с бэкапами.",
                    "Step-by-step automated setup for power, scheduler, NVIDIA V5, Ethernet and MMCSS with backups.",
                ),
                |ui| {
                    if action(ui, self.t("Открыть мастер", "Open wizard"), true) {
                        if self.wizard_steps.is_empty() {
                            self.wizard_steps = wizard::build_wizard_plan(&s);
                        }
                        self.open_subpage(NavTab::Wizard);
                    }
                },
            );
            self.link_row(
                ui,
                Mark::Bolt,
                self.t("Питание", "Power"),
                &s.power.active_name,
                self.t("Показать", "Show"),
                NavTab::Power,
            );
            self.link_row(
                ui,
                Mark::Chip,
                &s.cpu.name,
                &format!(
                    "{} {} · {} {} · {} {}",
                    s.cpu.physical_cores,
                    self.t("ядер", "cores"),
                    s.cpu.logical_threads,
                    self.t("потоков", "threads"),
                    self.t("видеоадаптеров", "GPUs"),
                    s.equipment.gpus.len()
                ),
                self.t("Железо", "Hardware"),
                NavTab::Hardware,
            );
            self.link_row(
                ui,
                Mark::Driver,
                self.t("Профиль ПК", "PC Profile"),
                if self.saved_profile.is_some() {
                    self.t(
                        "Доступно сравнение сохранённых параметров с текущими.",
                        "Compare saved configuration against current values.",
                    )
                } else {
                    self.t(
                        "Сохраните свою конфигурацию для сравнения после обновлений.",
                        "Save your baseline configuration to track drift after updates.",
                    )
                },
                self.t("Подробнее", "Details"),
                NavTab::Details,
            );
        });
        self.startup_card(ui);
        let wu_repair = crate::health::broken_wu_repair_ops(&s.health);
        let low_disk = s.health.disk.as_ref().is_some_and(|d| d.low_space());
        let has_alerts =
            !wu_repair.is_empty() || !s.health.anticheat_disabled.is_empty() || low_disk;
        if has_alerts {
            heading(ui, self.t("Требует внимания", "Needs attention"));
            group(ui, |ui| {
                if low_disk {
                    if let Some(d) = &s.health.disk {
                        row(
                            ui,
                            Mark::Disk,
                            self.t("Мало места на системном диске", "Low system drive space"),
                            &format!(
                                "{} · {:.1} / {:.0} GiB",
                                d.drive,
                                d.free_gib(),
                                d.total_gib()
                            ),
                            |ui| {
                                if action(ui, self.t("Освободить", "Free space"), !self.busy)
                                {
                                    self.tab = NavTab::Maintenance;
                                }
                            },
                        );
                    }
                }
                if !wu_repair.is_empty() {
                    let names: Vec<_> = s
                        .health
                        .wu_services
                        .iter()
                        .filter(|v| v.start == Some(4))
                        .map(|v| v.name.as_str())
                        .collect();
                    row(
                        ui,
                        Mark::Gear,
                        self.t(
                            "Отключены службы обновлений Windows",
                            "Windows Update services disabled",
                        ),
                        &names.join(", "),
                        |ui| {
                            if action(ui, self.t("Починить", "Repair"), !self.busy) {
                                self.send(WorkerCommand::ApplyOps {
                                    title: self
                                        .t(
                                            "Восстановить службы Windows Update",
                                            "Repair WU services",
                                        )
                                        .into(),
                                    ops: wu_repair.clone(),
                                });
                            }
                        },
                    );
                }
                if !s.health.anticheat_disabled.is_empty() {
                    row(
                        ui,
                        Mark::Driver,
                        self.t("Отключена служба античита", "Anti-cheat service disabled"),
                        &format!(
                            "{} · {}",
                            s.health.anticheat_disabled.join(", "),
                            self.t(
                                "Игры с этим античитом могут не запускаться.",
                                "Games requiring this anti-cheat may fail to launch."
                            )
                        ),
                        |ui| self.quick_tool(ui, self.t("Службы", "Services"), "services"),
                    );
                }
            });
        }
        heading(ui, self.t("Инструменты Studio", "Studio tools"));
        group(ui, |ui| {
            self.link_row(
                ui,
                Mark::Timer,
                self.t("Резервные копии", "Backups"),
                self.t(
                    "Проверить значения перед откатом.",
                    "Inspect saved values before restoring.",
                ),
                self.t("Открыть", "Open"),
                NavTab::Recovery,
            );
            row(
                ui,
                Mark::Disk,
                self.t("Отчёт JSON", "JSON Report"),
                self.t(
                    "Локальная диагностика текущего ПК.",
                    "Local read-only diagnostics of this PC.",
                ),
                |ui| {
                    if action(ui, self.t("Сохранить", "Save"), !self.busy && !self.demo) {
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
            row(
                ui,
                Mark::Network,
                "Bluetooth",
                &if s.health.paired_bluetooth_count > 0 {
                    format!(
                        "{} ({}) · {}",
                        self.t("Сопряжённых устройств", "Paired devices"),
                        s.health.paired_bluetooth_count,
                        self.t(
                            "Отключение остановит работу BT-мыши или гарнитуры.",
                            "Disabling will stop paired BT mice or headsets."
                        )
                    )
                } else {
                    self.t(
                        "Службы Bluetooth (bthserv, BTAGService, BthAvctpSvc).",
                        "Bluetooth services (bthserv, BTAGService, BthAvctpSvc).",
                    )
                    .to_owned()
                },
                |ui| {
                    if let Some(bt_on) = s.bluetooth_enabled {
                        if switch(ui, bt_on, !self.busy, "Bluetooth") {
                            let title = if bt_on && s.health.paired_bluetooth_count > 0 {
                                format!(
                                    "{} (⚠ {} {})",
                                    self.t("Отключить Bluetooth", "Disable Bluetooth"),
                                    self.t("сопряжённых устройств:", "paired devices:"),
                                    s.health.paired_bluetooth_count
                                )
                            } else if bt_on {
                                self.t("Отключить Bluetooth", "Disable Bluetooth").into()
                            } else {
                                self.t("Включить Bluetooth", "Enable Bluetooth").into()
                            };
                            self.send(WorkerCommand::ApplyOps {
                                title,
                                ops: if bt_on {
                                    tweaks::bluetooth_disable_ops()
                                } else {
                                    tweaks::bluetooth_enable_ops()
                                },
                            });
                        }
                    } else {
                        self.quick_tool(ui, "Windows", "bluetooth");
                    }
                },
            );
            row(
                ui,
                Mark::Driver,
                self.t(
                    "Драйверы через Windows Update",
                    "Drivers via Windows Update",
                ),
                self.t(
                    "Отключение запрещает WU перезаписывать драйверы GPU/NIC (обновления безопасности сохраняются).",
                    "Disabling prevents WU from overwriting GPU/NIC drivers (security updates stay intact).",
                ),
                |ui| {
                    let excluded = s.wu_drivers_excluded.unwrap_or(false);
                    if switch(ui, !excluded, !self.busy, "WU Drivers") {
                        self.send(WorkerCommand::ApplyOps {
                            title: if excluded {
                                self.t(
                                    "Разрешить драйверы через Windows Update",
                                    "Allow drivers via Windows Update",
                                )
                                .into()
                            } else {
                                self.t(
                                    "Исключить драйверы из Windows Update",
                                    "Exclude drivers from Windows Update",
                                )
                                .into()
                            },
                            ops: if excluded {
                                tweaks::wu_drivers_restore_ops()
                            } else {
                                tweaks::wu_drivers_exclude_ops()
                            },
                        });
                    }
                },
            );
            for (icon, title, desc, tool) in [
                (
                    Mark::Pad,
                    "Microsoft Store",
                    self.t("Открыть магазин Windows.", "Open Microsoft Store."),
                    "store",
                ),
                (
                    Mark::Driver,
                    "Microsoft Defender",
                    self.t(
                        "Защита Windows. Изменение отключено в Studio.",
                        "Windows security. Modification disabled in Studio.",
                    ),
                    "security",
                ),
                (
                    Mark::Chip,
                    self.t("Целостность памяти (VBS)", "Memory Integrity (VBS)"),
                    self.t(
                        "Сведения доступны в разделе «Безопасность устройства».",
                        "View status in Windows Device Security.",
                    ),
                    "security",
                ),
                (
                    Mark::Timer,
                    self.t("Автообновление Windows", "Windows Update"),
                    self.t("Проверить обновления системы.", "Check for system updates."),
                    "updates",
                ),
                (
                    Mark::Network,
                    self.t("Брандмауэр Windows", "Windows Firewall"),
                    self.t(
                        "Защита сети. Изменение отключено в Studio.",
                        "Network protection. Modification disabled in Studio.",
                    ),
                    "security",
                ),
                (
                    Mark::Driver,
                    self.t("Проверка CFG в программах", "Control Flow Guard (CFG)"),
                    self.t(
                        "Защита от эксплойтов. Управляется Windows.",
                        "Exploit protection managed by Windows.",
                    ),
                    "security",
                ),
                (
                    Mark::Chip,
                    self.t(
                        "Защиты процессов (SEHOP, Spectre, Meltdown)",
                        "Process mitigations (SEHOP, Spectre, Meltdown)",
                    ),
                    self.t(
                        "Изменение системной защиты отключено в Studio.",
                        "Changing system mitigations is disabled in Studio.",
                    ),
                    "security",
                ),
            ] {
                row(ui, icon, title, desc, |ui| {
                    self.quick_tool(ui, self.t("Открыть", "Open"), tool)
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
        let disk_desc = self
            .snapshot
            .as_ref()
            .and_then(|s| s.health.disk.as_ref())
            .map(|d| {
                format!(
                    "{} · {} {:.1} GiB {} {:.0} GiB{}",
                    d.drive,
                    self.t("свободно", "free"),
                    d.free_gib(),
                    self.t("из", "of"),
                    d.total_gib(),
                    if d.low_space() {
                        self.t(" · МАЛО МЕСТА (<20 GiB)", " · LOW SPACE (<20 GiB)")
                    } else {
                        ""
                    }
                )
            })
            .unwrap_or_else(|| {
                self.t(
                    "Временные файлы (>7 дн.), CrashDumps, WER и Minidump. Сначала показывается план.",
                    "Temp files (>7d), CrashDumps, WER and Minidump. Preview plan first.",
                )
                .to_owned()
            });
        section_header(
            ui,
            self.tab,
            self.t("Обслуживание", "Maintenance"),
            self.t(
                "Место на диске, автозагрузка и проверка настроек ПК.",
                "Disk space, startup entries and Windows health checks.",
            ),
        );
        group(ui, |ui| {
            row(
                ui,
                Mark::Disk,
                self.t("Системный диск и очистка", "System drive & cleanup"),
                &disk_desc,
                |ui| {
                    if action(
                        ui,
                        self.t("Освободить место", "Free space"),
                        !self.busy && !self.demo,
                    ) {
                        self.send(WorkerCommand::ScanClean(
                            cleaner::CleanKind::SafeDiskCleanup,
                        ));
                    }
                },
            );
            row(
                ui,
                Mark::Driver,
                self.t("Что запускается вместе с Windows", "Startup entries"),
                self.t(
                    "Run (HKCU/HKLM), папки автозагрузки, статус StartupApproved и метки защиты.",
                    "Run (HKCU/HKLM), Startup folders, StartupApproved status and safety locks.",
                ),
                |ui| {
                    if action(ui, self.t("Показать", "Show"), true) {
                        self.show_startup = !self.show_startup;
                    }
                },
            );
            if self.show_startup {
                self.startup_card(ui);
                row(
                    ui,
                    Mark::Timer,
                    self.t("Приложения при входе", "Startup apps"),
                    self.t(
                        "Управление автозагрузкой в Windows.",
                        "Manage startup apps in Windows.",
                    ),
                    |ui| self.quick_tool(ui, "Windows", "startup"),
                );
            }
            row(
                ui,
                Mark::Timer,
                self.t("Проверка при входе в Windows", "Startup check"),
                self.t(
                    "Фоновый агент не устанавливается. Доступна ручная проверка.",
                    "No background agent is installed. Manual check is available.",
                ),
                |ui| {
                    if action(ui, self.t("Проверить", "Check"), !self.busy) {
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
            self.t("Эксперименты", "Experiments"),
            self.t(
                "Меняйте по одному параметру и проверяйте работу игры.",
                "Change one setting at a time and test in-game.",
            ),
        );
        let has_netcx = s
            .network_adapters
            .iter()
            .any(|n| n.adapter.driver_stack == network::DriverStack::NetAdapterCx);
        let mmcss_cat = s.category("mmcss");
        let tuned_applied = mmcss_cat.map_or(0, |c| c.summary.applied);
        let tuned_total = mmcss_cat.map_or(0, |c| c.summary.total);
        let audio_sum = registry::summarize_audit(&s.mmcss_audio_rows);
        let stage = tweaks::detect_mmcss_stage(
            s.mmcss_start,
            tuned_applied,
            tuned_total,
            audio_sum.applied,
            audio_sum.total,
        );
        let stack_note = if has_netcx {
            self.t(
                "Сетевой стек: NetAdapterCx (поддерживает Off → Tuned → Tuned Audio).",
                "NIC stack: NetAdapterCx (supports Off → Tuned → Tuned Audio).",
            )
        } else {
            self.t(
                "Сетевой стек: NDIS (рекомендуется Tuned → Tuned Audio, без отключения MMCSS).",
                "NIC stack: NDIS (recommended Tuned → Tuned Audio, keep MMCSS enabled).",
            )
        };
        group(ui, |ui| {
            row(
                ui,
                Mark::Shuffle,
                self.t("Прерывания по ядрам", "IRQ core affinity"),
                self.t(
                    "Тонкая привязка IRQ, Core Map и USB xHCI вынесены в отдельный Exovance Device Tweaker.",
                    "IRQ affinity, Core Map and USB xHCI management live in Exovance Device Tweaker.",
                ),
                |ui| {
                    switch(ui, false, false, "IRQ");
                },
            );
            row_wide(
                ui,
                Mark::Audio,
                self.t(
                    "MMCSS · приоритеты звука и сети",
                    "MMCSS · audio & network priorities",
                ),
                &format!(
                    "{}: {} · {} · {stack_note}",
                    self.t("Текущий профиль", "Current stage"),
                    stage.label(self.ru),
                    ServiceStateRow::start_mode_label(s.mmcss_start, self.ru)
                ),
                |ui| {
                    if let Some(v @ 2..=4) = s.mmcss_start {
                        if switch(ui, v != 4, !self.busy, "MMCSS") {
                            self.send(WorkerCommand::ApplyOps {
                                title: self.t("Служба MMCSS", "MMCSS service").into(),
                                ops: if v == 4 {
                                    tweaks::mmcss_enable_ops()
                                } else {
                                    tweaks::mmcss_disable_ops()
                                },
                            });
                        }
                    }
                    if action(
                        ui,
                        self.t("Звук заикается", "Audio stutters"),
                        !self.busy && s.mmcss_start.is_some(),
                    ) {
                        let mut ops = tweaks::mmcss_enable_ops();
                        ops.extend(tweaks::mmcss_fix_audio_stutters_ops());
                        self.send(WorkerCommand::ApplyOps {
                            title: self
                                .t(
                                    "MMCSS · профиль без заиканий звука",
                                    "MMCSS · Audio stutter fix",
                                )
                                .into(),
                            ops,
                        });
                    }
                    if action(
                        ui,
                        self.t("Tuned", "Tuned"),
                        !self.busy && s.mmcss_start.is_some(),
                    ) {
                        let mut ops = tweaks::mmcss_enable_ops();
                        ops.extend(tweaks::mmcss_optimize_ops());
                        self.send(WorkerCommand::ApplyOps {
                            title: self
                                .t(
                                    "MMCSS · оптимизированный профиль (Tuned)",
                                    "MMCSS · Tuned profile",
                                )
                                .into(),
                            ops,
                        });
                    }
                },
            );
        });
    }

    pub(in crate::gui) fn wizard_page(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snapshot.clone() else {
            return;
        };
        if self.wizard_steps.is_empty() {
            self.wizard_steps = wizard::build_wizard_plan(&s);
        }

        // Advance read-only demo simulation smoothly from 0% -> 100% without touching Windows.
        if self.demo && self.wizard_running {
            let now = std::time::Instant::now();
            if self.wizard_demo_next.is_none_or(|t| now >= t) {
                let mut advanced = false;
                for step in &mut self.wizard_steps {
                    if !step.available || !step.enabled {
                        continue;
                    }
                    match step.status {
                        wizard::WizardStepStatus::Running => {
                            step.status = wizard::WizardStepStatus::Done {
                                detail: if self.ru {
                                    "Демо-симуляция · проверено (запись отключена)".into()
                                } else {
                                    "Demo simulation · verified (writes disabled)".into()
                                },
                            };
                            advanced = true;
                            break;
                        }
                        wizard::WizardStepStatus::Pending => {
                            step.status = wizard::WizardStepStatus::Running;
                            advanced = true;
                            break;
                        }
                        _ => {}
                    }
                }
                if advanced {
                    self.wizard_demo_next = Some(now + std::time::Duration::from_millis(260));
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(60));
                } else {
                    self.wizard_running = false;
                    self.wizard_finished = true;
                    self.wizard_demo_next = None;
                }
            } else {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(60));
            }
        }

        let pct = wizard::progress_percent(&self.wizard_steps);
        let selected = wizard::selected_count(&self.wizard_steps);
        let done_cnt = self
            .wizard_steps
            .iter()
            .filter(|st| matches!(st.status, wizard::WizardStepStatus::Done { .. }))
            .count();
        let skip_cnt = self
            .wizard_steps
            .iter()
            .filter(|st| matches!(st.status, wizard::WizardStepStatus::Skipped { .. }))
            .count();
        let fail_cnt = self
            .wizard_steps
            .iter()
            .filter(|st| matches!(st.status, wizard::WizardStepStatus::Failed { .. }))
            .count();
        let active_title = self
            .wizard_steps
            .iter()
            .find(|st| matches!(st.status, wizard::WizardStepStatus::Running))
            .map(|st| st.title(self.ru));

        let w = ui.available_width();
        let slot = ui.painter().add(egui::Shape::Noop);
        let hero = Frame::new()
            .inner_margin(Margin::symmetric(24, 24))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let ring_sz = if w > 620. { 118. } else { 88. };
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(ring_sz), Sense::hover());
                    let c = r.center();
                    let radius = r.width() / 2. - 6.;
                    ui.painter().circle_stroke(
                        c,
                        radius,
                        Stroke::new(8.5_f32, Color32::from_white_alpha(38)),
                    );
                    if pct > 0 {
                        let segs = ((f32::from(pct) / 100.) * 120.).round() as usize;
                        let ring_col = if fail_cnt > 0 && self.wizard_finished {
                            ACCENT_AMBER
                        } else if self.wizard_finished {
                            ACCENT_CYAN
                        } else {
                            ACCENT_LAVENDER
                        };
                        let pts: Vec<_> = (0..=segs.max(1))
                            .map(|k| {
                                c + egui::Vec2::angled(
                                    (k as f32 / 120. - 0.25) * std::f32::consts::TAU,
                                ) * radius
                            })
                            .collect();
                        ui.painter()
                            .add(egui::Shape::line(pts, Stroke::new(8.5_f32, ring_col)));
                    }
                    ui.painter().text(
                        c - egui::vec2(0., 6.),
                        egui::Align2::CENTER_CENTER,
                        format!("{pct}%"),
                        FontId::new(if w > 620. { 30. } else { 22. }, semibold()),
                        TEXT_PRIMARY,
                    );
                    ui.painter().text(
                        c + egui::vec2(0., 20.),
                        egui::Align2::CENTER_CENTER,
                        if self.wizard_finished {
                            self.t("Готово", "Done")
                        } else if self.wizard_running {
                            self.t("В процессе", "Running")
                        } else {
                            self.t("План", "Plan")
                        },
                        FontId::proportional(12.),
                        TEXT_SECONDARY,
                    );
                    ui.add_space(10.);
                    ui.vertical(|ui| {
                        ui.set_width((w - ring_sz - 90.).max(220.));
                        ui.label(
                            RichText::new(if self.wizard_finished {
                                self.t("Настройка завершена · 100%", "Setup complete · 100%")
                            } else if self.wizard_running {
                                self.t("Применяем настройки шаг за шагом…", "Applying settings step by step…")
                            } else {
                                self.t("Мастер быстрой настройки Exovance", "Exovance Guided Setup Wizard")
                            })
                            .family(semibold())
                            .size(22.),
                        );
                        ui.add_space(3.);
                        let sub = if let Some(title) = active_title {
                            format!("{}: {title}", self.t("Текущий этап", "Active step"))
                        } else if self.wizard_finished {
                            if self.ru {
                                format!(
                                    "Подтверждено: {done_cnt} · Пропущено: {skip_cnt} · Ошибок: {fail_cnt}"
                                )
                            } else {
                                format!(
                                    "Verified: {done_cnt} · Skipped: {skip_cnt} · Failed: {fail_cnt}"
                                )
                            }
                        } else {
                            self.t(
                                "Выберите нужные шаги ниже. Перед каждым изменением создаётся резервная копия и проверяется запись. Защита Windows не отключается.",
                                "Select steps below. Backups and readback checks run automatically for every write. Windows security is never disabled.",
                            )
                            .to_owned()
                        };
                        ui.label(RichText::new(sub).size(13.5).color(TEXT_SECONDARY));
                        ui.add_space(8.);
                        progress_bar(
                            ui,
                            f32::from(pct) / 100.,
                            if self.wizard_finished && fail_cnt == 0 {
                                ACCENT_CYAN
                            } else {
                                ACCENT_VIOLET
                            },
                        );
                        ui.add_space(8.);
                        ui.horizontal_wrapped(|ui| {
                            if self.wizard_running {
                                ui.spinner();
                                if !self.demo
                                    && ui
                                        .button(
                                            RichText::new(self.t("Остановить", "Stop"))
                                                .color(ACCENT_CRIMSON),
                                        )
                                        .clicked()
                                {
                                    self.wizard_cancel
                                        .store(true, std::sync::atomic::Ordering::Relaxed);
                                }
                            } else if self.wizard_finished {
                                if ui
                                    .button(self.t("Собрать новый план", "New plan"))
                                    .clicked()
                                {
                                    self.wizard_finished = false;
                                    self.wizard_steps = wizard::build_wizard_plan(&s);
                                }
                                if ui
                                    .button(self.t("Резервные копии", "Backups"))
                                    .clicked()
                                {
                                    self.open_subpage(NavTab::Recovery);
                                }
                            } else {
                                let launch_text = if self.demo {
                                    format!(
                                        "{} ({selected})",
                                        self.t("Демо-прогон 0 → 100%", "Demo run 0 → 100%")
                                    )
                                } else {
                                    format!(
                                        "{} ({selected})",
                                        self.t("Запустить настройку", "Start setup")
                                    )
                                };
                                if ui
                                    .add_enabled(
                                        selected > 0 && !self.busy,
                                        egui::Button::new(
                                            RichText::new(launch_text)
                                                .family(semibold())
                                                .color(Color32::WHITE),
                                        )
                                        .corner_radius(18.)
                                        .fill(ACCENT_VIOLET)
                                        .min_size(egui::vec2(170., 34.)),
                                    )
                                    .clicked()
                                {
                                    if self.demo {
                                        self.wizard_running = true;
                                        self.wizard_finished = false;
                                        self.wizard_demo_next = Some(std::time::Instant::now());
                                        for step in &mut self.wizard_steps {
                                            step.status = wizard::WizardStepStatus::Pending;
                                        }
                                    } else {
                                        let chosen: Vec<_> = self
                                            .wizard_steps
                                            .iter()
                                            .filter(|st| st.available && st.enabled)
                                            .map(|st| st.id)
                                            .collect();
                                        let needs_admin =
                                            wizard::requires_admin(&self.wizard_steps);
                                        let expected_nvidia = chosen
                                            .contains(&wizard::WizardStepId::NvidiaV5)
                                            .then(|| Box::new(s.nvidia.clone()));
                                        self.send(WorkerCommand::RunWizard {
                                            steps: chosen,
                                            is_laptop: s.health.is_laptop,
                                            expected_nvidia,
                                            expected_power_guid: s.power.active_guid,
                                            needs_admin,
                                        });
                                    }
                                }
                                if ui
                                    .button(self.t("Рекомендуемые", "Recommended"))
                                    .clicked()
                                {
                                    self.wizard_steps = wizard::build_wizard_plan(&s);
                                }
                                if ui.button(self.t("Снять всё", "Clear all")).clicked() {
                                    for st in &mut self.wizard_steps {
                                        st.enabled = false;
                                    }
                                }
                            }
                        });
                    });
                });
            });
        draw_ribbon(
            ui,
            slot,
            hero.response.rect,
            ui.ctx()
                .data(|d| d.get_temp::<Color32>(egui::Id::new("studio_tint")))
                .unwrap_or(Color32::from_rgb(0, 83, 255)),
        );

        // Completion restart recommendation banner (NEVER triggers forced auto-reboot).
        if self.wizard_finished && wizard::requires_reboot(&self.wizard_steps) {
            ui.add_space(6.);
            accent_card(ui, ACCENT_AMBER, 0., |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(self.t(
                            "Рекомендуется перезагрузить ПК вручную",
                            "Manual PC restart recommended",
                        ))
                        .size(16.)
                        .family(semibold())
                        .color(ACCENT_AMBER),
                    );
                    pill_badge(
                        ui,
                        self.t("Без авто-перезагрузки", "No auto-reboot"),
                        ACCENT_LAVENDER,
                    );
                });
                ui.label(
                    RichText::new(self.t(
                        "Закройте открытые приложения и перезагрузите Windows вручную, чтобы параметры HAGS, планировщика, сети и MMCSS полностью вступили в силу. Все резервные копии сохранены в разделе «Восстановление».",
                        "Close open apps and restart Windows manually so HAGS, scheduler, Ethernet and MMCSS changes take full effect. All backups are saved in Recovery.",
                    ))
                    .size(13.)
                    .color(TEXT_SECONDARY),
                );
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(self.t("Готово · перезагружу позже", "Done · restart later"))
                        .clicked()
                    {
                        self.wizard_finished = false;
                        self.tab = NavTab::Dashboard;
                    }
                    if ui
                        .button(self.t("Открыть резервные копии", "Open backups"))
                        .clicked()
                    {
                        self.open_subpage(NavTab::Recovery);
                    }
                });
            });
        }

        heading(ui, self.t("Этапы настройки", "Setup stages"));
        let ru = self.ru;
        let tr = |r: &'static str, e: &'static str| if ru { r } else { e };
        group(ui, |ui| {
            let can_toggle = !self.wizard_running && !self.wizard_finished;
            for step in &mut self.wizard_steps {
                let is_running = matches!(step.status, wizard::WizardStepStatus::Running);
                let (badge_text, badge_col) = match &step.status {
                    wizard::WizardStepStatus::Pending => {
                        if !step.available {
                            (tr("Недоступно", "Unavailable"), TEXT_MUTED)
                        } else if step.already_applied {
                            (tr("Уже применено", "Already set"), ACCENT_CYAN)
                        } else if step.enabled {
                            (tr("В плане", "Queued"), ACCENT_LAVENDER)
                        } else {
                            (tr("Пропуск", "Skipped"), TEXT_MUTED)
                        }
                    }
                    wizard::WizardStepStatus::Running => {
                        (tr("Выполняется…", "Running…"), ACCENT_VIOLET)
                    }
                    wizard::WizardStepStatus::Done { .. } => {
                        (tr("Подтверждено", "Verified"), ACCENT_CYAN)
                    }
                    wizard::WizardStepStatus::Skipped { .. } => {
                        (tr("Пропущено", "Skipped"), ACCENT_AMBER)
                    }
                    wizard::WizardStepStatus::Failed { .. } => {
                        (tr("Ошибка", "Failed"), ACCENT_CRIMSON)
                    }
                };
                let detail = match &step.status {
                    wizard::WizardStepStatus::Done { detail } => detail.clone(),
                    wizard::WizardStepStatus::Skipped { reason } => reason.clone(),
                    wizard::WizardStepStatus::Failed { error } => error.clone(),
                    _ => step.desc(ru).to_owned(),
                };
                let detail_col = match step.status {
                    wizard::WizardStepStatus::Failed { .. } => ACCENT_CRIMSON,
                    wizard::WizardStepStatus::Done { .. } => ACCENT_CYAN,
                    _ => TEXT_SECONDARY,
                };
                let title_text = step.title(ru);
                let step_available = step.available;
                let step_reboot = step.needs_reboot;

                Frame::new()
                    .fill(if is_running {
                        Color32::from_rgba_unmultiplied(118, 77, 219, 26)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(10.)
                    .inner_margin(Margin::symmetric(8, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if can_toggle {
                                ui.add_enabled(
                                    step_available,
                                    egui::Checkbox::without_text(&mut step.enabled),
                                );
                            } else if is_running {
                                ui.spinner();
                            }
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(title_text)
                                            .size(14.5)
                                            .family(semibold())
                                            .color(if step_available {
                                                TEXT_PRIMARY
                                            } else {
                                                TEXT_MUTED
                                            }),
                                    );
                                    pill_badge(ui, badge_text, badge_col);
                                    if step_reboot && step_available {
                                        pill_badge(ui, tr("Перезагрузка", "Restart"), TEXT_MUTED);
                                    }
                                });
                                ui.label(RichText::new(&detail).size(12.5).color(detail_col));
                            });
                        });
                    });
            }
        });
    }
}
