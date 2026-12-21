//! Clean-room, hardware-aware step-by-step optimization pipeline (0% -> 100%).
//! Builds an explicit, user-editable plan from the live PC snapshot.
//! Never disables Windows security, never installs hidden agents, and never
//! triggers an automatic reboot.
use crate::{inspector::FullPcSnapshot, registry::RegEntrySpec, tweaks};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WizardStepId {
    PowerPlan,
    GamingScheduler,
    GameBarOff,
    NvidiaV5,
    NetworkPowerSaving,
    MmcssTuned,
    WuExcludeDrivers,
    SaveProfile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WizardStepStatus {
    Pending,
    Running,
    Done { detail: String },
    Skipped { reason: String },
    Failed { error: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WizardStep {
    pub id: WizardStepId,
    pub enabled: bool,
    pub available: bool,
    pub already_applied: bool,
    pub needs_admin: bool,
    pub needs_reboot: bool,
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub desc_ru: String,
    pub desc_en: String,
    pub status: WizardStepStatus,
}

impl WizardStep {
    pub fn title(&self, ru: bool) -> &'static str {
        if ru {
            self.title_ru
        } else {
            self.title_en
        }
    }

    pub fn desc(&self, ru: bool) -> &str {
        if ru {
            &self.desc_ru
        } else {
            &self.desc_en
        }
    }
}

/// Builds a safe, hardware-aware ordered optimization plan from a live snapshot.
pub fn build_wizard_plan(snap: &FullPcSnapshot) -> Vec<WizardStep> {
    let mut steps = Vec::with_capacity(8);

    // 1. Power Plan (Exovance v2 desktop plan — keeps C-states IDLEDISABLE=0 to avoid overheating)
    let power_choice_name = if snap.health.is_laptop {
        "LLC Balanced"
    } else {
        "Exovance v2"
    };
    let power_target_id = if snap.health.is_laptop {
        crate::power::IMPORT_BALANCED.id
    } else {
        crate::power::EXOVANCE.id
    };
    let power_already = snap.power.active_guid == Some(power_target_id);
    steps.push(WizardStep {
        id: WizardStepId::PowerPlan,
        enabled: !power_already && snap.power.active_guid.is_some(),
        available: snap.power.active_guid.is_some(),
        already_applied: power_already,
        needs_admin: true,
        needs_reboot: false,
        title_ru: "Схема питания Windows",
        title_en: "Windows Power Plan",
        desc_ru: if power_already {
            format!("Уже активна схема «{power_choice_name}».")
        } else if snap.health.is_laptop {
            format!(
                "Сейчас «{}» → активирует «{power_choice_name}» (с экспортом .pow-копии текущей схемы).",
                snap.power.active_name
            )
        } else {
            format!(
                "Сейчас «{}» → активирует «{power_choice_name}» (сохраняет C-states без лишнего нагрева, экспорт .pow-копии).",
                snap.power.active_name
            )
        },
        desc_en: if power_already {
            format!("Power plan '{power_choice_name}' is already active.")
        } else {
            format!(
                "Current '{}' → activates '{power_choice_name}' (exports .pow backup first).",
                snap.power.active_name
            )
        },
        status: WizardStepStatus::Pending,
    });

    // 2. Gaming Scheduler & Input (Win32PrioritySeparation=0x18, HAGS=2, Mouse Accel Off, Game Mode Off)
    let sched_ops = gaming_scheduler_ops();
    let sched_already = snap.win32_priority_separation == Some(0x18)
        && snap.hags_mode == Some(2)
        && snap
            .category("mouse_accel")
            .is_some_and(|c| c.summary.total > 0 && c.summary.applied == c.summary.total)
        && snap
            .category("game_mode")
            .is_some_and(|c| c.summary.total > 0 && c.summary.applied == c.summary.total);
    steps.push(WizardStep {
        id: WizardStepId::GamingScheduler,
        enabled: !sched_already,
        available: true,
        already_applied: sched_already,
        needs_admin: true,
        needs_reboot: true,
        title_ru: "Планировщик, HAGS и мышь без акселерации",
        title_en: "Scheduler, HAGS & Raw Mouse Input",
        desc_ru: if sched_already {
            "Все параметры планировщика (0x18), HAGS и мыши уже применены.".into()
        } else {
            format!(
                "Win32PrioritySeparation=0x18, HAGS=2, отключение акселерации мыши и игрового режима ({} параметров + JSON-бэкап).",
                sched_ops.len()
            )
        },
        desc_en: if sched_already {
            "Scheduler (0x18), HAGS and pointer acceleration settings are already applied.".into()
        } else {
            format!(
                "Win32PrioritySeparation=0x18, HAGS=2, disable pointer acceleration and Game Mode ({} values + JSON backup).",
                sched_ops.len()
            )
        },
        status: WizardStepStatus::Pending,
    });

    // 3. Game Bar / DVR Off (optional, unchecked if already disabled)
    let gb_off = snap
        .category("game_bar")
        .is_some_and(|c| c.summary.total > 0 && c.summary.applied == c.summary.total);
    steps.push(WizardStep {
        id: WizardStepId::GameBarOff,
        enabled: !gb_off,
        available: true,
        already_applied: gb_off,
        needs_admin: true,
        needs_reboot: false,
        title_ru: "Отключить Game Bar / фоновую запись DVR",
        title_en: "Disable Game Bar / Background DVR",
        desc_ru: if gb_off {
            "Game Bar / DVR уже отключён.".into()
        } else {
            "Убирает фоновую запись экрана и оверлей GameDVR (7 параметров + JSON-бэкап).".into()
        },
        desc_en: if gb_off {
            "Game Bar / DVR is already disabled.".into()
        } else {
            "Disables GameDVR background capture and overlay (7 values + JSON backup).".into()
        },
        status: WizardStepStatus::Pending,
    });

    // 4. NVIDIA V5 Base Profile (only if NVIDIA DRS is detected and has pending public changes)
    let nv_changes = snap
        .nvidia
        .settings
        .iter()
        .filter(|s| s.error.is_none() && s.current.is_some() && s.current != Some(s.expected))
        .count();
    let nv_present = snap.nvidia.total > 0 && snap.nvidia.error.is_none();
    let nv_already = nv_present && nv_changes == 0;
    steps.push(WizardStep {
        id: WizardStepId::NvidiaV5,
        enabled: nv_present && nv_changes > 0,
        available: nv_present,
        already_applied: nv_already,
        needs_admin: true,
        needs_reboot: false,
        title_ru: "Глобальный профиль NVIDIA V5 (DRS)",
        title_en: "NVIDIA V5 Global Profile (DRS)",
        desc_ru: if !nv_present {
            snap.nvidia
                .error
                .clone()
                .unwrap_or_else(|| "Видеокарта NVIDIA или NVAPI недоступны.".into())
        } else if nv_already {
            format!(
                "Все поддерживаемые публичные параметры V5 ({} из {}) уже применены.",
                snap.nvidia.matched, snap.nvidia.total
            )
        } else {
            format!(
                "Применит {nv_changes} публичных DWORD-настроек Base Profile (с автоматической копией DRS для отката)."
            )
        },
        desc_en: if !nv_present {
            snap.nvidia
                .error
                .clone()
                .unwrap_or_else(|| "NVIDIA GPU or NVAPI unavailable.".into())
        } else if nv_already {
            format!(
                "All supported public V5 parameters ({} of {}) already match.",
                snap.nvidia.matched, snap.nvidia.total
            )
        } else {
            format!(
                "Applies {nv_changes} public Base Profile DWORD settings with automatic DRS backup."
            )
        },
        status: WizardStepStatus::Pending,
    });

    // 5. Wired Ethernet Power Saving Off (safe, non-destructive, keeps RSS/RSC/USO intact)
    let wired_nics: Vec<_> = snap
        .network_adapters
        .iter()
        .filter(|n| !n.adapter.is_usb_or_rndis)
        .collect();
    let nic_available = !wired_nics.is_empty();
    let nic_already = nic_available
        && wired_nics.iter().all(|n| {
            n.powersaving_summary.total > 0
                && n.powersaving_summary.applied == n.powersaving_summary.total
        });
    steps.push(WizardStep {
        id: WizardStepId::NetworkPowerSaving,
        enabled: nic_available && !nic_already,
        available: nic_available,
        already_applied: nic_already,
        needs_admin: true,
        needs_reboot: true,
        title_ru: "Проводная сеть · отключить энергосбережение (EEE/Green)",
        title_en: "Wired Ethernet · disable power saving (EEE/Green)",
        desc_ru: if !nic_available {
            "Физические проводные Ethernet-адаптеры не найдены.".into()
        } else if nic_already {
            "Энергосбережение на проводных адаптерах уже отключено.".into()
        } else {
            let names: Vec<_> = wired_nics
                .iter()
                .map(|n| n.adapter.driver_desc.as_str())
                .collect();
            format!(
                "{} · отключает EEE, Green Ethernet и сон адаптера (без сброса RSS/RSC/USO + JSON-бэкап).",
                names.join(", ")
            )
        },
        desc_en: if !nic_available {
            "No physical wired Ethernet adapters detected.".into()
        } else if nic_already {
            "Ethernet power saving is already disabled.".into()
        } else {
            let names: Vec<_> = wired_nics
                .iter()
                .map(|n| n.adapter.driver_desc.as_str())
                .collect();
            format!(
                "{} · disables EEE, Green Ethernet and adapter sleep (keeps RSS/RSC/USO + JSON backup).",
                names.join(", ")
            )
        },
        status: WizardStepStatus::Pending,
    });

    // 6. MMCSS Tuned Profile (safe across both NDIS and NetAdapterCx)
    let mmcss_cat = snap.category("mmcss");
    let mmcss_applied = mmcss_cat.map_or(0, |c| c.summary.applied);
    let mmcss_total = mmcss_cat.map_or(0, |c| c.summary.total);
    let audio_sum = crate::registry::summarize_audit(&snap.mmcss_audio_rows);
    let stage = tweaks::detect_mmcss_stage(
        snap.mmcss_start,
        mmcss_applied,
        mmcss_total,
        audio_sum.applied,
        audio_sum.total,
    );
    let mmcss_already = snap.mmcss_start == Some(2)
        && matches!(
            stage,
            tweaks::MmcssStage::Tuned | tweaks::MmcssStage::TunedAudio
        );
    steps.push(WizardStep {
        id: WizardStepId::MmcssTuned,
        enabled: snap.mmcss_start.is_some() && !mmcss_already,
        available: snap.mmcss_start.is_some(),
        already_applied: mmcss_already,
        needs_admin: true,
        needs_reboot: true,
        title_ru: "MMCSS · оптимизированный профиль звука и сети",
        title_en: "MMCSS · Tuned audio & network profile",
        desc_ru: if snap.mmcss_start.is_none() {
            "Служба MMCSS не обнаружена в реестре.".into()
        } else if mmcss_already {
            format!("Профиль MMCSS уже настроен ({}).", stage.label(true))
        } else {
            "Настраивает Multimedia\\SystemProfile и приоритеты Audio/Pro Audio (с JSON-бэкапом).".into()
        },
        desc_en: if snap.mmcss_start.is_none() {
            "MMCSS service not found in registry.".into()
        } else if mmcss_already {
            format!("MMCSS is already configured ({}).", stage.label(false))
        } else {
            "Configures Multimedia\\SystemProfile and Audio/Pro Audio task priorities (with JSON backup).".into()
        },
        status: WizardStepStatus::Pending,
    });

    // 7. Exclude GPU/NIC drivers from Windows Update (U03 — keeps security updates intact!)
    let wu_already = snap.wu_drivers_excluded == Some(true);
    steps.push(WizardStep {
        id: WizardStepId::WuExcludeDrivers,
        enabled: !wu_already,
        available: true,
        already_applied: wu_already,
        needs_admin: true,
        needs_reboot: false,
        title_ru: "Защита драйверов от перезаписи Windows Update",
        title_en: "Prevent Windows Update driver overwrites",
        desc_ru: if wu_already {
            "Исключение драйверов из Windows Update уже активно.".into()
        } else {
            "Запрещает WU молча заменять драйверы GPU и сети (обновления безопасности Windows сохраняются).".into()
        },
        desc_en: if wu_already {
            "Windows Update driver exclusion is already active.".into()
        } else {
            "Stops WU from overwriting GPU/NIC drivers while keeping Windows security updates intact.".into()
        },
        status: WizardStepStatus::Pending,
    });

    // 8. Save PC Profile Watchdog snapshot
    steps.push(WizardStep {
        id: WizardStepId::SaveProfile,
        enabled: true,
        available: true,
        already_applied: false,
        needs_admin: false,
        needs_reboot: false,
        title_ru: "Сохранить эталонный профиль ПК (Watchdog)",
        title_en: "Save PC Profile Snapshot (Watchdog)",
        desc_ru: "Запоминает применённые параметры и версии драйверов для быстрого контроля после обновлений.".into(),
        desc_en: "Saves matched settings and driver fingerprints to detect drift after updates.".into(),
        status: WizardStepStatus::Pending,
    });

    steps
}

pub fn gaming_scheduler_ops() -> Vec<RegEntrySpec> {
    let mut ops = tweaks::win32_priority_separation_ops(0x18);
    ops.extend(tweaks::hags_enable_ops());
    ops.extend(tweaks::mouse_acceleration_disable_ops());
    ops.extend(tweaks::game_mode_disable_ops());
    ops
}

pub fn selected_count(steps: &[WizardStep]) -> usize {
    steps.iter().filter(|s| s.available && s.enabled).count()
}

pub fn requires_admin(steps: &[WizardStep]) -> bool {
    steps
        .iter()
        .any(|s| s.available && s.enabled && s.needs_admin)
}

pub fn requires_reboot(steps: &[WizardStep]) -> bool {
    steps
        .iter()
        .any(|s| s.needs_reboot && matches!(s.status, WizardStepStatus::Done { .. }))
}

/// Computes deterministic 0..=100 progress across enabled & available steps.
/// Running steps contribute half-weight so the bar smoothly advances while working.
pub fn progress_percent(steps: &[WizardStep]) -> u8 {
    let active: Vec<&WizardStep> = steps.iter().filter(|s| s.available && s.enabled).collect();
    if active.is_empty() {
        return 0;
    }
    let total_units = active.len() * 2;
    let done_units: usize = active
        .iter()
        .map(|s| match s.status {
            WizardStepStatus::Pending => 0,
            WizardStepStatus::Running => 1,
            WizardStepStatus::Done { .. }
            | WizardStepStatus::Skipped { .. }
            | WizardStepStatus::Failed { .. } => 2,
        })
        .sum();
    ((done_units * 100) / total_units).min(100) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{inspector, registry::MockRegistry};

    #[test]
    fn builds_hardware_aware_plan_and_tracks_0_to_100_progress() {
        let reg = MockRegistry::new();
        let mut snap = inspector::collect_snapshot_with_store(&reg, None, None, false);
        snap.power.active_guid = Some(uuid::Uuid::nil());
        snap.power.active_name = "Windows Balanced".into();
        snap.mmcss_start = Some(2);

        let mut plan = build_wizard_plan(&snap);
        assert_eq!(plan.len(), 8);
        assert_eq!(progress_percent(&plan), 0);
        assert!(requires_admin(&plan));
        assert!(!requires_reboot(&plan));

        // NVIDIA and wired NIC are unavailable in empty mock store.
        assert!(
            !plan
                .iter()
                .find(|s| s.id == WizardStepId::NvidiaV5)
                .unwrap()
                .available
        );
        assert!(
            !plan
                .iter()
                .find(|s| s.id == WizardStepId::NetworkPowerSaving)
                .unwrap()
                .available
        );

        let active_total = selected_count(&plan);
        assert!(active_total >= 5);

        // Simulate monotonic progression from 0% -> 100%
        let mut prev = 0u8;
        for idx in 0..plan.len() {
            if !plan[idx].available || !plan[idx].enabled {
                continue;
            }
            plan[idx].status = WizardStepStatus::Running;
            let mid = progress_percent(&plan);
            assert!(mid >= prev);
            prev = mid;

            plan[idx].status = WizardStepStatus::Done {
                detail: "ok".into(),
            };
            let end = progress_percent(&plan);
            assert!(end >= prev);
            prev = end;
        }
        assert_eq!(progress_percent(&plan), 100);
        assert!(requires_reboot(&plan));
    }

    #[test]
    fn gaming_scheduler_ops_are_complete_and_valid() {
        let ops = gaming_scheduler_ops();
        assert_eq!(ops.len(), 7);
        let mut reg = MockRegistry::new();
        let report =
            crate::registry::apply_with_backup(&mut reg, "Wizard Test", &ops, None).unwrap();
        assert_eq!(report.failed, 0);
        assert_eq!(report.verified, 7);
    }
}
