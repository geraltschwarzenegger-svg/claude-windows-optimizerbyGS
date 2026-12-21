use crate::{
    journal::Journal,
    model::{Entry, Help},
    registry::{self, Hive, RegAction, RegEntrySpec, RegStore, RegValue, WindowsRegistry},
    ui::Ui,
};
use anyhow::{bail, Context, Result};
use serde_json::json;
use std::collections::BTreeMap;
use uuid::Uuid;

#[cfg_attr(not(windows), allow(dead_code))]
pub const SUB_NO_SUBGROUP: Uuid = uuid::uuid!("fea3413e-7e05-4911-9a71-700331f1c294");
pub const SUB_DISK: Uuid = uuid::uuid!("0012ee47-9041-4b5d-9b77-535fba8b1442");
pub const SUB_SLEEP: Uuid = uuid::uuid!("238c9fa8-0aad-41ed-83f4-97be242c8f20");
pub const SUB_USB: Uuid = uuid::uuid!("2a737441-1930-4402-8d77-b2bebba308a3");
pub const SUB_INTSTEER: Uuid = uuid::uuid!("48672f38-7a9a-4bb2-8bf8-3d85be19de4e");
pub const SUB_PROCESSOR: Uuid = uuid::uuid!("54533251-82be-4824-96c1-47b60b740d00");
pub const SUB_VIDEO: Uuid = uuid::uuid!("7516b95f-f776-4464-8c53-06167f40cc99");

pub const SET_DISPLAY_OFF: Uuid = uuid::uuid!("3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e");
pub const SET_CONSOLE_LOCK_OFF: Uuid = uuid::uuid!("8ec4b3a5-6868-48c2-be75-4f3044be88a7");
pub const SET_DISPLAY_DIM: Uuid = uuid::uuid!("17aaa29b-8b43-4b94-aafe-35f64daaf1ee");
pub const SET_ADAPTIVE_DISPLAY: Uuid = uuid::uuid!("90959d22-d6a1-49b9-af93-bce885ad335b");
pub const SET_SLEEP_AFTER: Uuid = uuid::uuid!("29f6c1db-86da-48c5-9fdb-f2b67b1f44da");
pub const SET_HIBERNATE_AFTER: Uuid = uuid::uuid!("9d7815a6-7ee4-497e-8888-515a05f02364");
pub const SET_UNATTENDED_SLEEP: Uuid = uuid::uuid!("7bc4a2f9-d8fc-4469-b07b-33eb785aaca0");
pub const SET_HYBRID_SLEEP: Uuid = uuid::uuid!("94ac6d29-73ce-41a6-809f-6363ba21b47e");
pub const SET_WAKE_TIMERS: Uuid = uuid::uuid!("bd3b718a-0680-4d9d-8ab2-e1d2b4ac806d");
pub const SET_USB_SEL_SUSPEND: Uuid = uuid::uuid!("48e6b7a6-50f5-4782-a5d4-53bb8f07e226");
pub const SET_HUB_SUSPEND_TIMEOUT: Uuid = uuid::uuid!("0853a681-27c8-4100-a2fd-82013e970683");
pub const SET_USB3_LPM: Uuid = uuid::uuid!("d4e98f31-5ffe-4ce1-be31-1b38b384c009");
pub const SET_USB_IOC_TDS: Uuid = uuid::uuid!("498c044a-201b-4631-a522-5c744ed4e678");
pub const SET_AHCI_LPM: Uuid = uuid::uuid!("0b2d69d7-a2a1-449c-9680-f91c70521c60");
pub const SET_DISK_IDLE: Uuid = uuid::uuid!("6738e2c4-e8a5-4a42-b16a-e040e769756e");
pub const SET_NVME_IDLE: Uuid = uuid::uuid!("d639518a-e56d-4345-8af2-b9f32fb26109");
pub const SET_NVME_LATENCY: Uuid = uuid::uuid!("fc95af4d-40e7-4b6d-835a-56d131dbc80e");
pub const SET_NVME_NOPPME: Uuid = uuid::uuid!("fc7372b6-ab2d-43ee-8797-15e9841f2cca");
pub const SET_MIN_CPU: Uuid = uuid::uuid!("893dee8e-2bef-41e0-89c6-b55d0929964c");
pub const SET_MAX_CPU: Uuid = uuid::uuid!("bc5038f7-23e0-4960-96da-33abaf5935ec");
pub const SET_CORE_PARK_MIN: Uuid = uuid::uuid!("0cc5b647-c1df-4637-891a-dec35c318583");
pub const SET_IDLE_DISABLE: Uuid = uuid::uuid!("5d76a2ca-e8c0-402f-a133-2158492d58ad");
pub const SET_INTSTEER_MODE: Uuid = uuid::uuid!("2bfc24f9-5ea2-4801-8213-3dbae01aa39d");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemeSummary {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum SettingKind {
    Range { min: u32, max: u32 },
    Options(Vec<(u32, String)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PowerSettingInfo {
    pub subgroup: Uuid,
    pub setting: Uuid,
    pub name: String,
    pub description: String,
    pub ac: Option<u32>,
    pub dc: Option<u32>,
    pub kind: SettingKind,
    pub hidden: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
pub struct BaselineExpectation {
    pub subgroup: Uuid,
    pub setting: Uuid,
    pub title: &'static str,
    pub expected: u32,
    pub expected_label: &'static str,
    pub check_dc: bool,
}

/// Proven Exovance v2 desktop baseline: zero display/USB/NVMe suspend,
/// 100% Min CPU with C-states preserved (IDLEDISABLE=0) to avoid unnecessary heat/throttling.
pub const ESPORTS_BASELINE: &[BaselineExpectation] = &[
    BaselineExpectation {
        subgroup: SUB_VIDEO,
        setting: SET_DISPLAY_OFF,
        title: "Экран: отключение дисплея через (VIDEOIDLE)",
        expected: 0,
        expected_label: "0 (Никогда)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_VIDEO,
        setting: SET_CONSOLE_LOCK_OFF,
        title: "Экран: отключение на экране блокировки",
        expected: 0,
        expected_label: "0 (Никогда)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_VIDEO,
        setting: SET_DISPLAY_DIM,
        title: "Экран: затемнение дисплея через",
        expected: 0,
        expected_label: "0 (Никогда)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_SLEEP,
        setting: SET_UNATTENDED_SLEEP,
        title: "Сон: таймаут автоматического сна",
        expected: 0,
        expected_label: "0 (Никогда)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_SLEEP,
        setting: SET_HYBRID_SLEEP,
        title: "Сон: гибридный спящий режим",
        expected: 0,
        expected_label: "0 (Выкл)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_SLEEP,
        setting: SET_WAKE_TIMERS,
        title: "Сон: таймеры пробуждения",
        expected: 0,
        expected_label: "0 (Отключено)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_USB,
        setting: SET_USB_SEL_SUSPEND,
        title: "USB: временное отключение USB-порта",
        expected: 0,
        expected_label: "0 (Отключено)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_USB,
        setting: SET_HUB_SUSPEND_TIMEOUT,
        title: "USB: таймаут приостановки концентратора",
        expected: 0,
        expected_label: "0 мс",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_USB,
        setting: SET_USB3_LPM,
        title: "USB: USB 3 Link Power Management",
        expected: 0,
        expected_label: "0 (Off)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_USB,
        setting: SET_USB_IOC_TDS,
        title: "USB: Setting IOC on all TDs (AC)",
        expected: 1,
        expected_label: "1 (Enabled)",
        check_dc: false,
    },
    BaselineExpectation {
        subgroup: SUB_DISK,
        setting: SET_AHCI_LPM,
        title: "Диск: AHCI Link Power Management (HIPM/DIPM)",
        expected: 0,
        expected_label: "0 (Active)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_DISK,
        setting: SET_DISK_IDLE,
        title: "Диск: отключение жёсткого диска",
        expected: 0,
        expected_label: "0 (Никогда)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_DISK,
        setting: SET_NVME_IDLE,
        title: "Диск: Primary NVMe Idle Timeout",
        expected: 0,
        expected_label: "0 мс",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_DISK,
        setting: SET_NVME_LATENCY,
        title: "Диск: Primary NVMe Transition Latency Tolerance",
        expected: 0,
        expected_label: "0 мс",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_DISK,
        setting: SET_NVME_NOPPME,
        title: "Диск: NVMe NOPPME (AC)",
        expected: 0,
        expected_label: "0 (Off)",
        check_dc: false,
    },
    BaselineExpectation {
        subgroup: SUB_PROCESSOR,
        setting: SET_MIN_CPU,
        title: "ЦП: минимальное состояние процессора",
        expected: 100,
        expected_label: "100%",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_PROCESSOR,
        setting: SET_IDLE_DISABLE,
        title: "ЦП: состояние простоя C-states (IDLEDISABLE)",
        expected: 0,
        expected_label: "0 (C-states включены)",
        check_dc: true,
    },
    BaselineExpectation {
        subgroup: SUB_INTSTEER,
        setting: SET_INTSTEER_MODE,
        title: "Прерывания: Interrupt Steering Mode",
        expected: 4,
        expected_label: "4 (Lock Interrupt Routing)",
        check_dc: true,
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditItem {
    pub expectation: &'static str,
    pub subgroup: Uuid,
    pub setting: Uuid,
    pub expected: u32,
    pub expected_label: &'static str,
    pub ac: Option<u32>,
    pub dc: Option<u32>,
    pub ok: bool,
    pub check_dc: bool,
}

pub trait PowerBackend {
    fn active_scheme(&self) -> Result<Uuid>;
    fn list_schemes(&self) -> Result<Vec<SchemeSummary>>;
    fn set_active_scheme(&mut self, scheme: Uuid) -> Result<()>;
    fn list_subgroups(&self, scheme: Uuid) -> Result<Vec<(Uuid, String)>>;
    fn list_settings(&self, scheme: Uuid, subgroup: Uuid) -> Result<Vec<PowerSettingInfo>>;
    fn read_value(
        &self,
        scheme: Uuid,
        subgroup: Uuid,
        setting: Uuid,
    ) -> Result<(Option<u32>, Option<u32>)>;
    fn write_value(
        &mut self,
        scheme: Uuid,
        subgroup: Uuid,
        setting: Uuid,
        ac: Option<u32>,
        dc: Option<u32>,
    ) -> Result<()>;
}

/// Builds a side-by-side diff report comparing AC and DC values across two power schemes.
pub fn compare_schemes_diff(
    backend: &impl PowerBackend,
    id_a: Uuid,
    name_a: &str,
    id_b: Uuid,
    name_b: &str,
) -> Result<String> {
    let subs = backend.list_subgroups(id_a)?;
    let mut diffs = Vec::new();
    let mut total = 0usize;
    for (sg_id, sg_name) in subs {
        let Ok(settings_a) = backend.list_settings(id_a, sg_id) else {
            continue;
        };
        let b_map: BTreeMap<Uuid, PowerSettingInfo> = backend
            .list_settings(id_b, sg_id)
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.setting, s))
            .collect();
        for sa in settings_a {
            total += 1;
            let sb = b_map.get(&sa.setting);
            let (ac_b, dc_b) = sb.map_or_else(
                || {
                    backend
                        .read_value(id_b, sg_id, sa.setting)
                        .unwrap_or((None, None))
                },
                |s| (s.ac, s.dc),
            );
            if sa.ac != ac_b || sa.dc != dc_b {
                diffs.push(format!(
                    "{sg_name} :: {} [{}]\n  {name_a}: AC={} | DC={}\n  {name_b}: AC={} | DC={}",
                    sa.name,
                    sa.setting,
                    format_setting_value(sa.ac, &sa.kind),
                    format_setting_value(sa.dc, &sa.kind),
                    format_setting_value(ac_b, &sa.kind),
                    format_setting_value(dc_b, &sa.kind),
                ));
            }
        }
    }
    let mut header = vec![
        format!("Сравнение схем: [{name_a}] ({id_a}) vs [{name_b}] ({id_b})"),
        format!("Проверено параметров: {total} · Отличий: {}", diffs.len()),
        String::new(),
    ];
    if diffs.is_empty() {
        header.push("Схемы полностью идентичны по всем проверяемым параметрам.".into());
    } else {
        header.extend(diffs);
    }
    Ok(header.join("\n\n"))
}

/// Evaluates a scheme against `ESPORTS_BASELINE` for both AC and DC.
pub fn audit_scheme(backend: &impl PowerBackend, scheme: Uuid) -> Result<Vec<AuditItem>> {
    audit_scheme_dyn(backend, scheme)
}

pub fn audit_scheme_dyn(backend: &dyn PowerBackend, scheme: Uuid) -> Result<Vec<AuditItem>> {
    let mut items = Vec::with_capacity(ESPORTS_BASELINE.len());
    for rule in ESPORTS_BASELINE {
        let (ac, dc) = backend
            .read_value(scheme, rule.subgroup, rule.setting)
            .unwrap_or((None, None));
        let ac_ok = ac == Some(rule.expected);
        let dc_ok = !rule.check_dc || dc == Some(rule.expected);
        items.push(AuditItem {
            expectation: rule.title,
            subgroup: rule.subgroup,
            setting: rule.setting,
            expected: rule.expected,
            expected_label: rule.expected_label,
            ac,
            dc,
            ok: ac_ok && dc_ok,
            check_dc: rule.check_dc,
        });
    }
    Ok(items)
}

pub fn format_audit_report(scheme: Uuid, scheme_name: &str, items: &[AuditItem]) -> String {
    let mismatches: Vec<&AuditItem> = items.iter().filter(|i| !i.ok).collect();
    let passed = items.len().saturating_sub(mismatches.len());
    let mut lines = vec![
        format!("Схема: {scheme_name} ({scheme})"),
        format!(
            "Проверка Exovance v2 Desktop: {} / {} параметров соответствуют эталону, отклонений: {}",
            passed,
            items.len(),
            mismatches.len()
        ),
        String::new(),
    ];
    if !mismatches.is_empty() {
        lines.push("=== ОТКЛОНЕНИЯ (требуют исправления) ===".into());
        for item in &mismatches {
            let ac_s = item.ac.map_or_else(|| "—".into(), |v| v.to_string());
            let dc_s = item.dc.map_or_else(|| "—".into(), |v| v.to_string());
            lines.push(format!(
                "[!] {} | сейчас AC={ac_s}, DC={dc_s} -> нужно {}",
                item.expectation, item.expected_label
            ));
        }
        lines.push(String::new());
    }
    lines.push("=== ВСЕ ПРОВЕРЯЕМЫЕ ПАРАМЕТРЫ ===".into());
    for item in items {
        let mark = if item.ok { "OK " } else { "FIX" };
        let ac_s = item.ac.map_or_else(|| "—".into(), |v| v.to_string());
        let dc_s = item.dc.map_or_else(|| "—".into(), |v| v.to_string());
        lines.push(format!(
            "[{mark}] {} | AC={ac_s} DC={dc_s} | цель {}",
            item.expectation, item.expected_label
        ));
    }
    lines.join("\n")
}

fn check_active(backend: &impl PowerBackend, scheme: Uuid) -> Result<()> {
    if backend.active_scheme()? != scheme {
        bail!("Активная схема изменилась. Обновите список перед повторной попыткой.");
    }
    Ok(())
}

pub fn set_idle_policy(backend: &mut impl PowerBackend, scheme: Uuid, value: u32) -> Result<()> {
    if value > 1 {
        bail!("Недопустимый IDLEDISABLE");
    }
    check_active(backend, scheme)?;
    let (ac, dc) = backend.read_value(scheme, SUB_PROCESSOR, SET_IDLE_DISABLE)?;
    if ac.is_none() || dc.is_none() {
        bail!("Не удалось прочитать IDLEDISABLE для сети и батареи. Запись отменена.");
    }
    if ac == Some(value) && dc == Some(value) {
        return Ok(());
    }
    backend.write_value(
        scheme,
        SUB_PROCESSOR,
        SET_IDLE_DISABLE,
        (ac != Some(value)).then_some(value),
        (dc != Some(value)).then_some(value),
    )?;
    check_active(backend, scheme)?;
    backend.set_active_scheme(scheme)?;
    check_active(backend, scheme)?;
    if backend.read_value(scheme, SUB_PROCESSOR, SET_IDLE_DISABLE)? != (Some(value), Some(value)) {
        bail!("Проверка IDLEDISABLE после записи не пройдена.");
    }
    Ok(())
}

/// Never infer a writable setting from a failed read. A partial write is an error.
pub fn apply_esports_baseline(
    backend: &mut impl PowerBackend,
    scheme: Uuid,
    log: &mut Journal,
) -> Result<usize> {
    check_active(backend, scheme)?;
    let items = audit_scheme(backend, scheme)?;
    let mut updated = 0;
    let mut errors = Vec::new();
    for item in items.iter().filter(|i| !i.ok) {
        if item.ac.is_none() || (item.check_dc && item.dc.is_none()) {
            errors.push(format!("{} — нет данных для проверки", item.expectation));
            continue;
        }
        check_active(backend, scheme)?;
        let result = backend.write_value(
            scheme,
            item.subgroup,
            item.setting,
            (item.ac != Some(item.expected)).then_some(item.expected),
            (item.check_dc && item.dc != Some(item.expected)).then_some(item.expected),
        );
        if let Err(e) = result {
            errors.push(format!("{} — {e:#}", item.expectation));
            continue;
        }
        updated += 1;
        log.event("info","power_setting_written",item.expectation,json!({
            "scheme":scheme,"subgroup":item.subgroup,"setting":item.setting,"value":item.expected,
            "previous_ac":item.ac,"previous_dc":item.dc
        }))?;
    }
    if updated > 0 {
        check_active(backend, scheme)?;
        backend.set_active_scheme(scheme)?;
        check_active(backend, scheme)?;
    }
    let remaining = audit_scheme(backend, scheme)?
        .into_iter()
        .filter(|i| !i.ok)
        .map(|i| i.expectation)
        .collect::<Vec<_>>();
    if !errors.is_empty() || !remaining.is_empty() {
        log.event(
            "warning",
            "power_baseline_partial",
            "Схема не полностью соответствует профилю",
            json!({"writes":updated,"errors":errors,"remaining":remaining}),
        )?;
        bail!(
            "Выполнено записей {updated}. Ошибок {}. Не подтверждено {}. Подробности в журнале.",
            errors.len(),
            remaining.len()
        );
    }
    Ok(updated)
}

/// Formats `AC`/`DC` index into a readable label using option names if present.
pub fn format_setting_value(val: Option<u32>, kind: &SettingKind) -> String {
    match val {
        None => "—".into(),
        Some(v) => match kind {
            SettingKind::Options(opts) => {
                if let Some((_, label)) = opts.iter().find(|(k, _)| *k == v) {
                    format!("{v} ({label})")
                } else {
                    v.to_string()
                }
            }
            SettingKind::Range { .. } => v.to_string(),
        },
    }
}

/// Reveals all PowerSettings subkeys in Control Panel (`Attributes = 2`) with reversible backup.
pub fn unhide_all_power_settings(
    store: &mut impl RegStore,
    backup_dir: &std::path::Path,
    log: &mut Journal,
) -> Result<registry::ApplyReport> {
    let base = r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings";
    let subgroups = store.enum_subkeys(Hive::Hklm, base)?;
    let mut specs = Vec::new();
    for sg in subgroups {
        let sg_path = format!(r"{base}\{sg}");
        let Ok(settings) = store.enum_subkeys(Hive::Hklm, &sg_path) else {
            continue;
        };
        for st in settings {
            specs.push(RegEntrySpec {
                hive: Hive::Hklm,
                subkey: format!(r"{sg_path}\{st}"),
                name: "Attributes".into(),
                action: RegAction::Set {
                    value: RegValue::Dword(2),
                    create_key: false,
                },
            });
        }
    }
    if specs.is_empty() {
        bail!("Не найдены параметры PowerSettings в реестре Windows");
    }
    let report = registry::apply_with_backup(
        store,
        "Power Scheme Manager - Unhide All Settings",
        &specs,
        Some(backup_dir),
    )?;
    log.event(
        "info",
        "power_settings_unhidden",
        &format!(
            "Attributes=2 записан: обновлено {}, без изменений {}, ошибок {}",
            report.updated, report.unchanged, report.failed
        ),
        json!({
            "total": report.total,
            "updated": report.updated,
            "backup": report.backup_path
        }),
    )?;
    Ok(report)
}

#[cfg(windows)]
mod native {
    use super::*;
    use std::ptr;
    use windows_sys::core::GUID;
    use windows_sys::Win32::Foundation::{
        LocalFree, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS,
    };
    use windows_sys::Win32::System::Power::{
        PowerEnumerate, PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex,
        PowerReadDescription, PowerReadFriendlyName, PowerReadPossibleFriendlyName,
        PowerReadValueMax, PowerReadValueMin, PowerSetActiveScheme, PowerWriteACValueIndex,
        PowerWriteDCValueIndex, ACCESS_INDIVIDUAL_SETTING, ACCESS_SCHEME, ACCESS_SUBGROUP,
        POWER_DATA_ACCESSOR,
    };

    fn to_win_guid(id: Uuid) -> GUID {
        let (d1, d2, d3, d4) = id.as_fields();
        GUID {
            data1: d1,
            data2: d2,
            data3: d3,
            data4: *d4,
        }
    }

    fn from_win_guid(g: GUID) -> Uuid {
        Uuid::from_fields(g.data1, g.data2, g.data3, &g.data4)
    }

    fn decode_utf16_bytes(bytes: &[u8]) -> String {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect();
        let end = units.iter().position(|&c| c == 0).unwrap_or(units.len());
        crate::model::clean(&String::from_utf16_lossy(&units[..end]))
    }

    fn read_wide_string(mut f: impl FnMut(*mut u8, *mut u32) -> u32) -> Option<String> {
        let mut size: u32 = 0;
        let rc = f(ptr::null_mut(), &mut size);
        if rc != ERROR_SUCCESS && rc != ERROR_MORE_DATA || size < 2 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let rc2 = f(buf.as_mut_ptr(), &mut size);
        if rc2 != ERROR_SUCCESS || size < 2 {
            return None;
        }
        let valid_len = (size as usize).min(buf.len());
        let text = decode_utf16_bytes(&buf[..valid_len]);
        (!text.is_empty()).then_some(text)
    }

    fn read_friendly_name(
        scheme: Option<&GUID>,
        sub: Option<&GUID>,
        set: Option<&GUID>,
    ) -> Option<String> {
        read_wide_string(|buf, sz| unsafe {
            PowerReadFriendlyName(
                ptr::null_mut(),
                scheme.map_or(ptr::null(), |g| g),
                sub.map_or(ptr::null(), |g| g),
                set.map_or(ptr::null(), |g| g),
                buf,
                sz,
            )
        })
    }

    fn read_description(
        scheme: Option<&GUID>,
        sub: Option<&GUID>,
        set: Option<&GUID>,
    ) -> Option<String> {
        read_wide_string(|buf, sz| unsafe {
            PowerReadDescription(
                ptr::null_mut(),
                scheme.map_or(ptr::null(), |g| g),
                sub.map_or(ptr::null(), |g| g),
                set.map_or(ptr::null(), |g| g),
                buf,
                sz,
            )
        })
    }

    fn enumerate_guids(
        scheme: Option<&GUID>,
        sub: Option<&GUID>,
        access: POWER_DATA_ACCESSOR,
    ) -> Vec<Uuid> {
        let mut out = Vec::new();
        let mut idx = 0u32;
        loop {
            let mut guid = GUID {
                data1: 0,
                data2: 0,
                data3: 0,
                data4: [0; 8],
            };
            let mut sz = std::mem::size_of::<GUID>() as u32;
            let rc = unsafe {
                PowerEnumerate(
                    ptr::null_mut(),
                    scheme.map_or(ptr::null(), |g| g),
                    sub.map_or(ptr::null(), |g| g),
                    access,
                    idx,
                    (&mut guid as *mut GUID).cast(),
                    &mut sz,
                )
            };
            if rc == ERROR_NO_MORE_ITEMS {
                break;
            }
            if rc != ERROR_SUCCESS {
                break;
            }
            out.push(from_win_guid(guid));
            idx += 1;
        }
        out
    }

    fn read_possible_options(sub: &GUID, set: &GUID) -> Vec<(u32, String)> {
        let mut opts = Vec::new();
        for idx in 0u32..32 {
            if let Some(label) = read_wide_string(|buf, sz| unsafe {
                PowerReadPossibleFriendlyName(ptr::null_mut(), sub, set, idx, buf, sz)
            }) {
                opts.push((idx, label));
            } else if (idx > 0 && opts.is_empty())
                || (!opts.is_empty() && idx > opts.last().map_or(0, |(k, _)| *k) + 2)
            {
                break;
            }
        }
        opts
    }

    fn read_setting_kind(sub: &GUID, set: &GUID) -> SettingKind {
        let opts = read_possible_options(sub, set);
        if !opts.is_empty() {
            return SettingKind::Options(opts);
        }
        let mut min = 0u32;
        let mut max = u32::MAX;
        unsafe {
            let _ = PowerReadValueMin(ptr::null_mut(), sub, set, &mut min);
            let _ = PowerReadValueMax(ptr::null_mut(), sub, set, &mut max);
        }
        SettingKind::Range { min, max }
    }

    fn read_hidden_flag(store: &WindowsRegistry, subgroup: Uuid, setting: Uuid) -> Option<bool> {
        let subkey =
            format!(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\{subgroup}\{setting}");
        match store.read_value(Hive::Hklm, &subkey, "Attributes") {
            Ok(Some(RegValue::Dword(v))) => Some((v & 1) == 1),
            _ => None,
        }
    }

    pub struct WinPowerBackend;

    impl PowerBackend for WinPowerBackend {
        fn active_scheme(&self) -> Result<Uuid> {
            let mut ptr_guid = ptr::null_mut();
            let rc = unsafe { PowerGetActiveScheme(ptr::null_mut(), &mut ptr_guid) };
            if rc != ERROR_SUCCESS || ptr_guid.is_null() {
                return Err(std::io::Error::from_raw_os_error(rc as i32))
                    .context("PowerGetActiveScheme");
            }
            let g = unsafe { *ptr_guid };
            unsafe { LocalFree(ptr_guid.cast()) };
            Ok(from_win_guid(g))
        }

        fn list_schemes(&self) -> Result<Vec<SchemeSummary>> {
            let active = self.active_scheme().ok();
            let guids = enumerate_guids(None, None, ACCESS_SCHEME);
            if guids.is_empty() {
                bail!("PowerEnumerate не вернул ни одной схемы питания");
            }
            Ok(guids
                .into_iter()
                .map(|id| {
                    let wg = to_win_guid(id);
                    let name =
                        read_friendly_name(Some(&wg), None, None).unwrap_or_else(|| id.to_string());
                    SchemeSummary {
                        id,
                        name,
                        active: active == Some(id),
                    }
                })
                .collect())
        }

        fn set_active_scheme(&mut self, scheme: Uuid) -> Result<()> {
            let wg = to_win_guid(scheme);
            let rc = unsafe { PowerSetActiveScheme(ptr::null_mut(), &wg) };
            if rc != ERROR_SUCCESS {
                return Err(std::io::Error::from_raw_os_error(rc as i32))
                    .with_context(|| format!("PowerSetActiveScheme({scheme})"));
            }
            Ok(())
        }

        fn list_subgroups(&self, scheme: Uuid) -> Result<Vec<(Uuid, String)>> {
            let ws = to_win_guid(scheme);
            let mut subs = enumerate_guids(Some(&ws), None, ACCESS_SUBGROUP);
            if !subs.contains(&SUB_NO_SUBGROUP) {
                subs.insert(0, SUB_NO_SUBGROUP);
            }
            let mut res = Vec::with_capacity(subs.len());
            for sg in subs {
                let wsg = to_win_guid(sg);
                let name = if sg == SUB_NO_SUBGROUP {
                    "Общие параметры схемы (Без подгруппы)".into()
                } else {
                    read_friendly_name(Some(&ws), Some(&wsg), None)
                        .or_else(|| read_friendly_name(None, Some(&wsg), None))
                        .unwrap_or_else(|| sg.to_string())
                };
                res.push((sg, name));
            }
            Ok(res)
        }

        fn list_settings(&self, scheme: Uuid, subgroup: Uuid) -> Result<Vec<PowerSettingInfo>> {
            let ws = to_win_guid(scheme);
            let wsg = to_win_guid(subgroup);
            let st_guids = enumerate_guids(Some(&ws), Some(&wsg), ACCESS_INDIVIDUAL_SETTING);
            let reg = WindowsRegistry::new();
            let mut list = Vec::with_capacity(st_guids.len());
            for st in st_guids {
                let wst = to_win_guid(st);
                let name = read_friendly_name(Some(&ws), Some(&wsg), Some(&wst))
                    .or_else(|| read_friendly_name(None, Some(&wsg), Some(&wst)))
                    .unwrap_or_else(|| st.to_string());
                let description = read_description(Some(&ws), Some(&wsg), Some(&wst))
                    .or_else(|| read_description(None, Some(&wsg), Some(&wst)))
                    .unwrap_or_default();
                let (ac, dc) = self
                    .read_value(scheme, subgroup, st)
                    .unwrap_or((None, None));
                let kind = read_setting_kind(&wsg, &wst);
                let hidden = read_hidden_flag(&reg, subgroup, st);
                list.push(PowerSettingInfo {
                    subgroup,
                    setting: st,
                    name,
                    description,
                    ac,
                    dc,
                    kind,
                    hidden,
                });
            }
            list.sort_by_key(|a| a.name.to_lowercase());
            Ok(list)
        }

        fn read_value(
            &self,
            scheme: Uuid,
            subgroup: Uuid,
            setting: Uuid,
        ) -> Result<(Option<u32>, Option<u32>)> {
            let ws = to_win_guid(scheme);
            let wsg = to_win_guid(subgroup);
            let wst = to_win_guid(setting);
            let mut ac = 0u32;
            let mut dc = 0u32;
            let ac_rc = unsafe { PowerReadACValueIndex(ptr::null_mut(), &ws, &wsg, &wst, &mut ac) };
            let dc_rc = unsafe { PowerReadDCValueIndex(ptr::null_mut(), &ws, &wsg, &wst, &mut dc) };
            Ok((
                (ac_rc == ERROR_SUCCESS).then_some(ac),
                (dc_rc == ERROR_SUCCESS).then_some(dc),
            ))
        }

        fn write_value(
            &mut self,
            scheme: Uuid,
            subgroup: Uuid,
            setting: Uuid,
            ac: Option<u32>,
            dc: Option<u32>,
        ) -> Result<()> {
            let ws = to_win_guid(scheme);
            let wsg = to_win_guid(subgroup);
            let wst = to_win_guid(setting);
            if let Some(val) = ac {
                let rc = unsafe { PowerWriteACValueIndex(ptr::null_mut(), &ws, &wsg, &wst, val) };
                if rc != ERROR_SUCCESS {
                    return Err(std::io::Error::from_raw_os_error(rc as i32))
                        .with_context(|| format!("PowerWriteACValueIndex({setting}, {val})"));
                }
            }
            if let Some(val) = dc {
                let rc = unsafe { PowerWriteDCValueIndex(ptr::null_mut(), &ws, &wsg, &wst, val) };
                if rc != ERROR_SUCCESS {
                    return Err(std::io::Error::from_raw_os_error(rc as i32))
                        .with_context(|| format!("PowerWriteDCValueIndex({setting}, {val})"));
                }
            }
            Ok(())
        }
    }
}

#[cfg(not(windows))]
mod native {
    use super::*;
    pub struct WinPowerBackend;
    impl PowerBackend for WinPowerBackend {
        fn active_scheme(&self) -> Result<Uuid> {
            bail!("Управление схемами питания через powrprof.dll доступно только в Windows")
        }
        fn list_schemes(&self) -> Result<Vec<SchemeSummary>> {
            bail!("Доступно только в Windows")
        }
        fn set_active_scheme(&mut self, _: Uuid) -> Result<()> {
            bail!("Доступно только в Windows")
        }
        fn list_subgroups(&self, _: Uuid) -> Result<Vec<(Uuid, String)>> {
            bail!("Доступно только в Windows")
        }
        fn list_settings(&self, _: Uuid, _: Uuid) -> Result<Vec<PowerSettingInfo>> {
            bail!("Доступно только в Windows")
        }
        fn read_value(&self, _: Uuid, _: Uuid, _: Uuid) -> Result<(Option<u32>, Option<u32>)> {
            bail!("Доступно только в Windows")
        }
        fn write_value(
            &mut self,
            _: Uuid,
            _: Uuid,
            _: Uuid,
            _: Option<u32>,
            _: Option<u32>,
        ) -> Result<()> {
            bail!("Доступно только в Windows")
        }
    }
}

pub use native::WinPowerBackend;

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone)]
pub struct PowerSubgroupData {
    pub id: Uuid,
    pub name: String,
    pub settings: Vec<PowerSettingInfo>,
}

/// Loads EVERY subgroup and EVERY setting (visible + hidden) of a power scheme via powrprof.dll.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn load_full_scheme_tree(
    backend: &dyn PowerBackend,
    scheme: Uuid,
) -> Result<Vec<PowerSubgroupData>> {
    let subgroups = backend.list_subgroups(scheme)?;
    let mut out = Vec::with_capacity(subgroups.len());
    for (id, name) in subgroups {
        let settings = backend.list_settings(scheme, id).unwrap_or_default();
        if !settings.is_empty() {
            out.push(PowerSubgroupData { id, name, settings });
        }
    }
    Ok(out)
}

/// Extracts the first RFC-4122 GUID from `powercfg.exe` output text (UTF-8 safe for Cyrillic/localized output).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn extract_first_guid(text: &str) -> Option<Uuid> {
    let bytes = text.as_bytes();
    if bytes.len() < 36 {
        return None;
    }
    for i in 0..=bytes.len() - 36 {
        let win = &bytes[i..i + 36];
        if win[8] == b'-' && win[13] == b'-' && win[18] == b'-' && win[23] == b'-' {
            if let Ok(slice) = std::str::from_utf8(win) {
                if let Ok(id) = Uuid::parse_str(slice) {
                    return Some(id);
                }
            }
        }
    }
    None
}

/// Duplicates an existing Windows power scheme cleanly via `powercfg /duplicatescheme`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn duplicate_scheme(source: Uuid) -> Result<Uuid> {
    let out = crate::host::run(
        "powercfg.exe",
        &["/duplicatescheme".into(), source.to_string()],
    )?;
    extract_first_guid(&out)
        .ok_or_else(|| anyhow::anyhow!("powercfg /duplicatescheme не вернул GUID: {}", out.trim()))
}

/// Renames a Windows power scheme via `powercfg /changename`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn rename_scheme(scheme: Uuid, new_name: &str) -> Result<()> {
    let clean = crate::model::clean(new_name).trim().to_string();
    if clean.is_empty() {
        bail!("Имя схемы питания не может быть пустым.");
    }
    let _ = crate::host::run(
        "powercfg.exe",
        &["/changename".into(), scheme.to_string(), clean],
    )?;
    Ok(())
}

/// Deletes an inactive Windows power scheme (refuses to delete the active scheme).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn delete_scheme(backend: &dyn PowerBackend, scheme: Uuid) -> Result<()> {
    let active = backend.active_scheme()?;
    if active == scheme {
        bail!("Нельзя удалить активную схему питания — сначала переключитесь на другую схему.");
    }
    let _ = crate::host::run("powercfg.exe", &["/delete".into(), scheme.to_string()])?;
    Ok(())
}

/// Exports a Windows power scheme into a `.pow` file.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn export_scheme_pow(scheme: Uuid, out_path: &std::path::Path) -> Result<std::path::PathBuf> {
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if out_path.exists() {
        bail!("Файл экспорта уже существует.");
    }
    let _ = crate::host::run(
        "powercfg.exe",
        &[
            "/export".into(),
            out_path.to_string_lossy().into_owned(),
            scheme.to_string(),
        ],
    )?;
    if std::fs::metadata(out_path)?.len() == 0 {
        bail!("Windows создала пустой файл схемы.");
    }
    Ok(out_path.to_path_buf())
}

/// Imports a `.pow` file into Windows Power Schemes and returns its new GUID.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn import_scheme_pow(pow_path: &std::path::Path) -> Result<Uuid> {
    if !pow_path.is_file() {
        bail!("Файл схемы питания не найден: {}", pow_path.display());
    }
    let out = crate::host::run(
        "powercfg.exe",
        &["/import".into(), pow_path.to_string_lossy().into_owned()],
    )?;
    extract_first_guid(&out)
        .ok_or_else(|| anyhow::anyhow!("powercfg /import не вернул GUID: {}", out.trim()))
}

/// Toggles visibility (`Attributes = 2` visible vs `1` hidden) of a single power setting with JSON backup.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn set_setting_visibility(
    store: &mut impl RegStore,
    subgroup: Uuid,
    setting: Uuid,
    visible: bool,
    log_dir: Option<&std::path::Path>,
) -> Result<registry::ApplyReport> {
    let subkey =
        format!(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\{subgroup}\{setting}");
    let attr = if visible { 2u32 } else { 1u32 };
    let ops = vec![RegEntrySpec::dword(
        Hive::Hklm,
        subkey,
        "Attributes",
        attr,
        false,
    )];
    let title = if visible {
        format!("Power Setting Unhide ({setting})")
    } else {
        format!("Power Setting Hide ({setting})")
    };
    registry::apply_with_backup(store, &title, &ops, log_dir)
}

fn active_scheme_label(backend: &impl PowerBackend) -> Result<(Uuid, String)> {
    let active = backend.active_scheme()?;
    let schemes = backend.list_schemes().unwrap_or_default();
    let name = schemes
        .into_iter()
        .find(|s| s.id == active)
        .map(|s| s.name)
        .unwrap_or_else(|| active.to_string());
    Ok((active, name))
}

fn edit_single_setting(
    ui: &mut Ui,
    backend: &mut impl PowerBackend,
    scheme: Uuid,
    info: &PowerSettingInfo,
    log: &mut Journal,
) -> Result<()> {
    let mut desc = format!(
        "{}\nПодгруппа: {}\nGUID: {}\nAC сейчас: {}\nDC сейчас: {}\n{}",
        info.name,
        info.subgroup,
        info.setting,
        format_setting_value(info.ac, &info.kind),
        format_setting_value(info.dc, &info.kind),
        if info.description.is_empty() {
            String::new()
        } else {
            format!("\nОписание: {}", info.description)
        }
    );
    match &info.kind {
        SettingKind::Options(opts) => {
            desc.push_str("\n\nДоступные варианты:");
            for (k, label) in opts {
                desc.push_str(&format!("\n  {k} = {label}"));
            }
        }
        SettingKind::Range { min, max } => {
            desc.push_str(&format!("\n\nДиапазон: {min} .. {max}"));
        }
    }
    desc.push_str("\n\nВведи новое целое число (или оставь пустым для отмены):");
    let Some(raw) = ui.input("Изменить параметр питания", &desc)? else {
        return Ok(());
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let val: u32 = trimmed
        .parse()
        .with_context(|| format!("Некорректное число: {trimmed}"))?;
    match &info.kind {
        SettingKind::Options(opts) if !opts.iter().any(|(k, _)| *k == val) => {
            bail!("Значение {val} отсутствует в списке допустимых вариантов этого параметра.");
        }
        SettingKind::Range { min, max } if val < *min || val > *max => {
            bail!("Значение {val} вне допустимого диапазона {min}..{max}.");
        }
        _ => {}
    }

    let targets = vec![
        Entry::action(0, "Применить для ОБОИХ (AC + DC) [Рекомендуется]", "both"),
        Entry::action(1, "Только от сети (AC)", "ac"),
        Entry::action(2, "Только от батареи (DC)", "dc"),
        Entry::action(3, "Отмена", "cancel"),
    ];
    let Some(target) = ui.choose("Режим записи значения", &targets, &info.name)?
    else {
        return Ok(());
    };
    let (ac, dc) = match target {
        0 => (Some(val), Some(val)),
        1 => (Some(val), None),
        2 => (None, Some(val)),
        _ => return Ok(()),
    };
    backend.write_value(scheme, info.subgroup, info.setting, ac, dc)?;
    backend.set_active_scheme(scheme)?;
    log.event(
        "info",
        "power_manager_edited",
        &format!("Изменён параметр {}: AC={ac:?}, DC={dc:?}", info.name),
        json!({
            "scheme": scheme.to_string(),
            "subgroup": info.subgroup.to_string(),
            "setting": info.setting.to_string(),
            "ac": ac,
            "dc": dc
        }),
    )?;
    let (new_ac, new_dc) = backend
        .read_value(scheme, info.subgroup, info.setting)
        .unwrap_or((ac, dc));
    ui.text(
        "Параметр обновлён",
        &format!(
            "{}\nAC: {}\nDC: {}",
            info.name,
            format_setting_value(new_ac, &info.kind),
            format_setting_value(new_dc, &info.kind)
        ),
        "Применено через PowerWriteValueIndex + PowerSetActiveScheme",
    )?;
    Ok(())
}

fn browse_subgroups_and_settings(
    ui: &mut Ui,
    backend: &mut impl PowerBackend,
    scheme: Uuid,
    scheme_name: &str,
    log: &mut Journal,
) -> Result<()> {
    let subs = backend.list_subgroups(scheme)?;
    loop {
        let mut sg_entries = Vec::with_capacity(subs.len() + 2);
        sg_entries.push(Entry::action(
            0,
            "ВСЕ ПАРАМЕТРЫ СРАЗУ (удобный поиск по `/` по всем подгруппам)",
            "all",
        ));
        for (idx, (id, name)) in subs.iter().enumerate() {
            let mut e = Entry::action(idx + 1, &format!("{name}  [{id}]"), "sub");
            e.help = Help {
                summary: name.clone(),
                r#where: format!("Subgroup GUID {id}"),
                recommendation:
                    "Откройте подгруппу, чтобы увидеть все обычные и скрытые параметры Windows."
                        .into(),
                ..Default::default()
            };
            sg_entries.push(e);
        }
        let back_idx = subs.len() + 1;
        sg_entries.push(Entry::action(back_idx, "Back", "back"));

        let Some(sg_choice) = ui.choose(
            &format!("Подгруппы · {scheme_name}"),
            &sg_entries,
            "/ поиск · Enter открыть · F1 GUID",
        )?
        else {
            return Ok(());
        };
        if sg_choice == back_idx {
            return Ok(());
        }

        let settings = if sg_choice == 0 {
            let mut all = Vec::new();
            for (sg_id, _) in &subs {
                if let Ok(mut list) = backend.list_settings(scheme, *sg_id) {
                    all.append(&mut list);
                }
            }
            all.sort_by_key(|a| a.name.to_lowercase());
            all
        } else {
            let (sg_id, _) = subs[sg_choice - 1];
            backend.list_settings(scheme, sg_id)?
        };

        if settings.is_empty() {
            ui.text(
                "Пусто",
                "В этой подгруппе нет настраиваемых параметров.",
                "OK",
            )?;
            continue;
        }

        loop {
            let mut st_entries = Vec::with_capacity(settings.len() + 1);
            for (i, s) in settings.iter().enumerate() {
                let (cur_ac, cur_dc) = backend
                    .read_value(scheme, s.subgroup, s.setting)
                    .unwrap_or((s.ac, s.dc));
                let tag = match s.hidden {
                    Some(true) => "[скрыт]",
                    Some(false) => "[виден]",
                    None => "",
                };
                let label = format!(
                    "{} {} | AC: {} | DC: {}",
                    s.name,
                    tag,
                    format_setting_value(cur_ac, &s.kind),
                    format_setting_value(cur_dc, &s.kind),
                );
                let mut e = Entry::action(i, &label, "st");
                e.help = Help {
                    summary: s.name.clone(),
                    effect: if s.description.is_empty() {
                        "Описание отсутствует в локальном пакете Windows.".into()
                    } else {
                        s.description.clone()
                    },
                    r#where: format!("Subgroup {} · Setting {}", s.subgroup, s.setting),
                    recommendation: "Нажми Enter чтобы задать новое значение AC/DC.".into(),
                    ..Default::default()
                };
                st_entries.push(e);
            }
            let st_back = settings.len();
            st_entries.push(Entry::action(st_back, "Back", "back"));
            let Some(st_choice) = ui.choose(
                &format!("Параметры ({}) · / поиск", settings.len()),
                &st_entries,
                "/ поиск по названию/GUID · F1 описание · Enter изменить",
            )?
            else {
                break;
            };
            if st_choice == st_back {
                break;
            }
            edit_single_setting(ui, backend, scheme, &settings[st_choice], log)?;
        }
    }
}

fn run_quick_toggles(
    ui: &mut Ui,
    backend: &mut impl PowerBackend,
    scheme: Uuid,
    log: &mut Journal,
) -> Result<()> {
    loop {
        let (idle_ac, _) = backend
            .read_value(scheme, SUB_PROCESSOR, SET_IDLE_DISABLE)
            .unwrap_or((None, None));
        let (steer_ac, _) = backend
            .read_value(scheme, SUB_INTSTEER, SET_INTSTEER_MODE)
            .unwrap_or((None, None));
        let (disp_ac, disp_dc) = backend
            .read_value(scheme, SUB_VIDEO, SET_DISPLAY_OFF)
            .unwrap_or((None, None));
        let (park_ac, park_dc) = backend
            .read_value(scheme, SUB_PROCESSOR, SET_CORE_PARK_MIN)
            .unwrap_or((None, None));

        let idle_next = if idle_ac == Some(1) { 0 } else { 1 };
        let mut entries = vec![
            Entry::action(
                0,
                &format!(
                    "IDLEDISABLE (C-states OS): сейчас {:?} -> переключить на {idle_next}",
                    idle_ac
                ),
                "idle",
            ),
            Entry::action(
                1,
                &format!(
                    "Interrupt Steering Mode: сейчас {:?} (4=Lock, 3=Any Unparked, 0=Default)",
                    steer_ac
                ),
                "steer",
            ),
            Entry::action(
                2,
                &format!(
                    "Дисплей/Сон: принудительно НИКОГДА (сейчас Display AC={:?}, DC={:?})",
                    disp_ac, disp_dc
                ),
                "disp",
            ),
            Entry::action(
                3,
                &format!(
                    "Отключить парковку ядер и минимум CPU 100% (сейчас AC={:?}%, DC={:?}%)",
                    park_ac, park_dc
                ),
                "park",
            ),
            Entry::action(4, "Back", "back"),
        ];
        entries[0].help = Help {
            summary: "Отключение C-states на уровне Windows (Processor idle disable).".into(),
            effect: "0 = C-states разрешены (нужно для макс. Turbo Boost / Thermal Velocity Boost, если C-states включены в BIOS); 1 = 0% C-states (максимальный отклик, повышенные температуры, выключает часть буста на части ЦП).".into(),
            r#where: "GUID 54533251... / 5d76a2ca...".into(),
            recommendation: "Если C-states уже отключены в BIOS, 0 достаточно; при необходимости протестируй 1 в LatencyMon / игре.".into(),
            ..Default::default()
        };
        entries[1].help = Help {
            summary: "Маршрутизация аппаратных прерываний (Interrupt Steering Mode).".into(),
            effect: "0=Default, 1=Any, 2=Any unparked+delay, 3=Any unparked, 4=Lock Interrupt Routing, 5=CPU0, 6=CPU1.".into(),
            r#where: "GUID 48672f38... / 2bfc24f9...".into(),
            recommendation: "Обычно лучше всего 4 (Lock Interrupt Routing) или 3 / 0 в зависимости от DPC задержек платы.".into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose(
            "Быстрые киберспортивные переключатели",
            &entries,
            "F1 пояснение · Enter применить",
        )?
        else {
            return Ok(());
        };
        match choice {
            0 => {
                set_idle_policy(backend, scheme, idle_next)?;
                log.event(
                    "info",
                    "power_idle_disable_toggled",
                    &format!("IDLEDISABLE установлен в {idle_next}"),
                    json!({"value": idle_next}),
                )?;
            }
            1 => {
                let modes = [
                    (0, "0 - Default"),
                    (1, "1 - Any processor"),
                    (2, "2 - Any unparked with time delay"),
                    (3, "3 - Any unparked processor"),
                    (4, "4 - Lock Interrupt Routing (Pro-Esports Default)"),
                    (5, "5 - Processor 0"),
                    (6, "6 - Processor 1"),
                ];
                let mut m_entries: Vec<Entry> = modes
                    .iter()
                    .enumerate()
                    .map(|(i, (_, text))| Entry::action(i, text, "mode"))
                    .collect();
                m_entries.push(Entry::action(modes.len(), "Отмена", "cancel"));
                if let Some(m) = ui.choose("Выбери Interrupt Steering Mode", &m_entries, "AC+DC")?
                {
                    if let Some((val, label)) = modes.get(m) {
                        backend.write_value(
                            scheme,
                            SUB_INTSTEER,
                            SET_INTSTEER_MODE,
                            Some(*val),
                            Some(*val),
                        )?;
                        backend.set_active_scheme(scheme)?;
                        log.event(
                            "info",
                            "power_intsteer_changed",
                            &format!("Interrupt Steering: {label}"),
                            json!({"value": val}),
                        )?;
                    }
                }
            }
            2 => {
                for (sg, st) in [
                    (SUB_VIDEO, SET_DISPLAY_OFF),
                    (SUB_VIDEO, SET_CONSOLE_LOCK_OFF),
                    (SUB_VIDEO, SET_DISPLAY_DIM),
                    (SUB_VIDEO, SET_ADAPTIVE_DISPLAY),
                    (SUB_SLEEP, SET_SLEEP_AFTER),
                    (SUB_SLEEP, SET_HIBERNATE_AFTER),
                    (SUB_SLEEP, SET_UNATTENDED_SLEEP),
                ] {
                    let _ = backend.write_value(scheme, sg, st, Some(0), Some(0));
                }
                backend.set_active_scheme(scheme)?;
                ui.text(
                    "Готово",
                    "Все таймеры отключения экрана, затемнения, блокировки, сна и гибернации установлены в 0 (Никогда) для AC и DC.",
                    "Enter назад",
                )?;
            }
            3 => {
                for (sg, st, v) in [
                    (SUB_PROCESSOR, SET_CORE_PARK_MIN, 100),
                    (SUB_PROCESSOR, SET_MIN_CPU, 100),
                    (SUB_PROCESSOR, SET_MAX_CPU, 100),
                ] {
                    let _ = backend.write_value(scheme, sg, st, Some(v), Some(v));
                }
                backend.set_active_scheme(scheme)?;
                ui.text(
                    "Готово",
                    "Core Parking Min = 100%, Min/Max CPU = 100% для AC и DC.",
                    "Enter назад",
                )?;
            }
            _ => return Ok(()),
        }
    }
}

/// Interactive native Windows Power Scheme Manager powered by `powrprof.dll`.
pub fn run_power_manager_menu(ui: &mut Ui, log: &mut Journal) -> Result<()> {
    let mut backend = native::WinPowerBackend;
    loop {
        let (scheme, scheme_name) = match active_scheme_label(&backend) {
            Ok(pair) => pair,
            Err(err) => {
                ui.text(
                    "Power Scheme Manager",
                    &format!("{err:#}"),
                    "Только Windows",
                )?;
                return Ok(());
            }
        };
        let status = format!("Активная схема: {scheme_name} · {scheme}");
        let mut entries = vec![
            Entry::action(
                0,
                "Аудит активной схемы (найти баги: экран / сон / USB / NVMe / ЦП)",
                "audit",
            ),
            Entry::action(
                1,
                "Применить эталон Exovance v2 к активной схеме (AC + DC)",
                "fix_all",
            ),
            Entry::action(
                2,
                "Быстрые переключатели (IDLEDISABLE 0/1, Interrupt Steering 0..6, Экран=Никогда)",
                "quick",
            ),
            Entry::action(
                3,
                "Проводник ВСЕХ подгрупп и скрытых параметров Windows (powrprof.dll)",
                "browse",
            ),
            Entry::action(4, "Переключить активную схему питания", "switch"),
            Entry::action(5, "Сравнить две схемы питания (Diff)", "compare"),
            Entry::action(
                6,
                "Показать все скрытые настройки в Панели управления (Attributes=2 с бэкапом)",
                "unhide",
            ),
            Entry::action(7, "Back", "back"),
        ];
        entries[0].help = Help {
            summary:
                "Сверяет текущую схему Windows по параметрам Exovance v2 (без перегрева CPU/VRM)."
                    .into(),
            effect:
                "Находит скрытые таймеры экрана, сна, USB3 LPM, Selective Suspend, NVMe и Min CPU."
                    .into(),
            r#where: "powrprof.dll (только чтение)".into(),
            recommendation: "Запустите первым шагом на текущей схеме или после импорта .pow."
                .into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose(
            "Power Scheme Manager · Нативный движок Windows",
            &entries,
            &status,
        )?
        else {
            return Ok(());
        };
        if choice == 7 {
            return Ok(());
        }

        let res: Result<()> = (|| {
            match choice {
                0 => {
                    let items = audit_scheme(&backend, scheme)?;
                    let report = format_audit_report(scheme, &scheme_name, &items);
                    ui.text(
                        "Аудит активной схемы питания",
                        &report,
                        "Стрелки/PgUp/PgDn чтение · Enter/Esc назад",
                    )?;
                }
                1 => {
                    let items = audit_scheme(&backend, scheme)?;
                    let bad_count = items.iter().filter(|i| !i.ok).count();
                    if bad_count == 0 {
                        ui.text(
                            "Уже идеально",
                            &format!("Схема {scheme_name} уже полностью соответствует эталону Exovance v2 ({} / {}).", items.len(), items.len()),
                            "OK",
                        )?;
                        return Ok(());
                    }
                    let count = apply_esports_baseline(&mut backend, scheme, log)?;
                    ui.text(
                        "Настройки Exovance v2 применены",
                        &format!("Схема: {scheme_name}\nОбновлено параметров: {count}\nАктивная схема обновлена через PowerSetActiveScheme."),
                        "Готово",
                    )?;
                }
                2 => run_quick_toggles(ui, &mut backend, scheme, log)?,
                3 => browse_subgroups_and_settings(ui, &mut backend, scheme, &scheme_name, log)?,
                4 => {
                    let schemes = backend.list_schemes()?;
                    let mut list_entries: Vec<Entry> = schemes
                        .iter()
                        .enumerate()
                        .map(|(i, s)| {
                            Entry::action(
                                i,
                                &format!(
                                    "{} {} ({})",
                                    if s.active { "●" } else { "○" },
                                    s.name,
                                    s.id
                                ),
                                "scheme",
                            )
                        })
                        .collect();
                    list_entries.push(Entry::action(schemes.len(), "Отмена", "cancel"));
                    if let Some(pick) = ui.choose(
                        "Выбери схему для активации",
                        &list_entries,
                        "Enter применить",
                    )? {
                        if let Some(target) = schemes.get(pick) {
                            backend.set_active_scheme(target.id)?;
                            log.event(
                                "info",
                                "power_manager_switched",
                                &format!("Активная схема переключена на {}", target.name),
                                json!({"guid": target.id.to_string()}),
                            )?;
                            ui.text(
                                "Схема активирована",
                                &format!("Активна: {} ({})", target.name, target.id),
                                "Готово",
                            )?;
                        }
                    }
                }
                5 => {
                    let schemes = backend.list_schemes()?;
                    if schemes.len() < 2 {
                        ui.text(
                            "Сравнение схем",
                            "Для сравнения нужно минимум две схемы питания в системе.",
                            "OK",
                        )?;
                        return Ok(());
                    }
                    let mut entries_a: Vec<Entry> = schemes
                        .iter()
                        .enumerate()
                        .map(|(i, s)| Entry::action(i, &format!("{} ({})", s.name, s.id), "a"))
                        .collect();
                    entries_a.push(Entry::action(schemes.len(), "Отмена", "cancel"));
                    let Some(pick_a) =
                        ui.choose("Сравнение: выбери ПЕРВУЮ схему", &entries_a, "Шаг 1 из 2")?
                    else {
                        return Ok(());
                    };
                    let Some(sa) = schemes.get(pick_a) else {
                        return Ok(());
                    };
                    let Some(pick_b) =
                        ui.choose("Сравнение: выбери ВТОРУЮ схему", &entries_a, "Шаг 2 из 2")?
                    else {
                        return Ok(());
                    };
                    let Some(sb) = schemes.get(pick_b) else {
                        return Ok(());
                    };
                    let diff = compare_schemes_diff(&backend, sa.id, &sa.name, sb.id, &sb.name)?;
                    ui.text(
                        "Diff схем питания",
                        &diff,
                        "Стрелки/PgUp/PgDn чтение · Enter/Esc назад",
                    )?;
                }
                6 => {
                    let mut store = WindowsRegistry::new();
                    let backup_dir = log.directory.clone();
                    let report = unhide_all_power_settings(&mut store, &backup_dir, log)?;
                    ui.text(
                        "Готово",
                        &registry::format_apply_summary(&report),
                        "Теперь все скрытые настройки видны и в control powercfg.cpl",
                    )?;
                }
                _ => return Ok(()),
            }
            Ok(())
        })();

        if let Err(error) = res {
            log.event(
                "error",
                "power_manager_failed",
                &format!("{error:#}"),
                json!({}),
            )?;
            ui.text(
                "Ошибка Power Scheme Manager",
                &format!("{error:#}"),
                &status,
            )?;
        }
    }
}

/// Groups static `ESPORTS_BASELINE` rules by subgroup GUID for reporting or UI summaries.
#[allow(dead_code)]
pub fn baseline_by_subgroup() -> BTreeMap<Uuid, Vec<&'static BaselineExpectation>> {
    let mut map: BTreeMap<Uuid, Vec<&'static BaselineExpectation>> = BTreeMap::new();
    for item in ESPORTS_BASELINE {
        map.entry(item.subgroup).or_default().push(item);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MockRegistry;

    type PowerValueMap = BTreeMap<(Uuid, Uuid, Uuid), (Option<u32>, Option<u32>)>;

    struct MockPowerBackend {
        active: Uuid,
        schemes: Vec<SchemeSummary>,
        values: PowerValueMap,
        set_active_calls: usize,
    }

    impl MockPowerBackend {
        fn with_scheme(id: Uuid, name: &str) -> Self {
            Self {
                active: id,
                schemes: vec![SchemeSummary {
                    id,
                    name: name.into(),
                    active: true,
                }],
                values: BTreeMap::new(),
                set_active_calls: 0,
            }
        }
    }

    impl PowerBackend for MockPowerBackend {
        fn active_scheme(&self) -> Result<Uuid> {
            Ok(self.active)
        }
        fn list_schemes(&self) -> Result<Vec<SchemeSummary>> {
            Ok(self.schemes.clone())
        }
        fn set_active_scheme(&mut self, scheme: Uuid) -> Result<()> {
            self.active = scheme;
            self.set_active_calls += 1;
            Ok(())
        }
        fn list_subgroups(&self, _scheme: Uuid) -> Result<Vec<(Uuid, String)>> {
            Ok(vec![
                (SUB_VIDEO, "Display".into()),
                (SUB_PROCESSOR, "CPU".into()),
            ])
        }
        fn list_settings(&self, scheme: Uuid, subgroup: Uuid) -> Result<Vec<PowerSettingInfo>> {
            let mut list = Vec::new();
            for ((s_id, sg_id, st_id), (ac, dc)) in &self.values {
                if *s_id == scheme && *sg_id == subgroup {
                    list.push(PowerSettingInfo {
                        subgroup: *sg_id,
                        setting: *st_id,
                        name: st_id.to_string(),
                        description: String::new(),
                        ac: *ac,
                        dc: *dc,
                        kind: SettingKind::Range { min: 0, max: 1000 },
                        hidden: None,
                    });
                }
            }
            Ok(list)
        }
        fn read_value(
            &self,
            scheme: Uuid,
            subgroup: Uuid,
            setting: Uuid,
        ) -> Result<(Option<u32>, Option<u32>)> {
            Ok(self
                .values
                .get(&(scheme, subgroup, setting))
                .copied()
                .unwrap_or((None, None)))
        }
        fn write_value(
            &mut self,
            scheme: Uuid,
            subgroup: Uuid,
            setting: Uuid,
            ac: Option<u32>,
            dc: Option<u32>,
        ) -> Result<()> {
            let entry = self
                .values
                .entry((scheme, subgroup, setting))
                .or_insert((None, None));
            if let Some(a) = ac {
                entry.0 = Some(a);
            }
            if let Some(d) = dc {
                entry.1 = Some(d);
            }
            Ok(())
        }
    }

    #[test]
    fn audit_catches_15min_display_off_and_fixes_both_ac_and_dc() {
        let id = uuid::uuid!("11111111-1111-1111-1111-111111111111");
        let mut backend = MockPowerBackend::with_scheme(id, "Balanced Buggy");
        for item in ESPORTS_BASELINE {
            backend.values.insert(
                (id, item.subgroup, item.setting),
                (Some(item.expected), Some(item.expected)),
            );
        }
        // Seed old 900/300 display timeout bug and USB Selective Suspend = 1
        backend
            .values
            .insert((id, SUB_VIDEO, SET_DISPLAY_OFF), (Some(900), Some(300)));
        backend
            .values
            .insert((id, SUB_USB, SET_USB_SEL_SUSPEND), (Some(1), Some(1)));

        let items = audit_scheme(&backend, id).unwrap();
        let display = items.iter().find(|i| i.setting == SET_DISPLAY_OFF).unwrap();
        assert!(!display.ok);
        assert_eq!(display.ac, Some(900));
        assert_eq!(display.dc, Some(300));

        let temp = std::env::temp_dir().join(format!("exo-pm-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&temp).unwrap();
        let mut log = Journal::create(&temp).unwrap();

        let changed = apply_esports_baseline(&mut backend, id, &mut log).unwrap();
        assert_eq!(changed, 2);
        assert_eq!(backend.set_active_calls, 1);

        let after = audit_scheme(&backend, id).unwrap();
        assert!(
            after.iter().all(|i| i.ok),
            "All items must match Pro-Esports baseline after apply"
        );
        drop(log);
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn idle_policy_rejects_stale_schemes_and_unreadable_values() {
        let id = Uuid::new_v4();
        let mut b = MockPowerBackend::with_scheme(id, "Test");
        assert!(set_idle_policy(&mut b, id, 1).is_err());
        let key = (id, SUB_PROCESSOR, SET_IDLE_DISABLE);
        b.values.insert(key, (Some(0), Some(0)));
        assert!(set_idle_policy(&mut b, Uuid::new_v4(), 1).is_err());
        assert!(set_idle_policy(&mut b, id, 2).is_err());
        assert_eq!(b.set_active_calls, 0);
        set_idle_policy(&mut b, id, 1).unwrap();
        assert_eq!(b.values[&key], (Some(1), Some(1)));
    }

    #[test]
    fn incomplete_power_baseline_never_reports_success_or_creates_missing_settings() {
        let id = Uuid::new_v4();
        let mut b = MockPowerBackend::with_scheme(id, "Test");
        let key = (id, SUB_VIDEO, SET_DISPLAY_OFF);
        b.values.insert(key, (Some(900), Some(300)));
        let temp = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let mut log = Journal::create(&temp).unwrap();
        assert!(apply_esports_baseline(&mut b, Uuid::new_v4(), &mut log).is_err());
        assert_eq!(b.values[&key], (Some(900), Some(300)));
        assert!(apply_esports_baseline(&mut b, id, &mut log).is_err());
        assert_eq!(b.values.len(), 1);
        assert_eq!(b.values[&key], (Some(0), Some(0)));
        drop(log);
        let _ = std::fs::remove_dir_all(temp);
    }

    #[test]
    fn unhide_creates_reversible_backup_snapshot() {
        let mut reg = MockRegistry::default();
        reg.seed(
            Hive::Hklm,
            &format!(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\{SUB_VIDEO}\{SET_DISPLAY_OFF}"),
            "Attributes",
            RegValue::Dword(1),
        );
        reg.seed(
            Hive::Hklm,
            &format!(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\{SUB_PROCESSOR}\{SET_IDLE_DISABLE}"),
            "Attributes",
            RegValue::Dword(1),
        );
        let temp = std::env::temp_dir().join(format!("exo-unhide-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&temp).unwrap();
        let mut log = Journal::create(&temp).unwrap();

        let report = unhide_all_power_settings(&mut reg, &temp, &mut log).unwrap();
        assert_eq!(report.total, 2);
        assert!(report.backup_path.is_some());
        assert_eq!(
            reg.read_value(
                Hive::Hklm,
                &format!(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\{SUB_VIDEO}\{SET_DISPLAY_OFF}"),
                "Attributes"
            )
            .unwrap(),
            Some(RegValue::Dword(2))
        );
        drop(log);
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[cfg(windows)]
    #[test]
    fn embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated() {
        if !crate::host::is_admin() {
            return;
        }
        struct TempSchemeGuard(Uuid);
        impl Drop for TempSchemeGuard {
            fn drop(&mut self) {
                let _ = crate::host::run("powercfg.exe", &["/delete".into(), self.0.to_string()]);
            }
        }

        let scheme_id = Uuid::new_v4();
        let tmp_pow = std::env::temp_dir().join(format!("exovance-v2-test-{scheme_id}.pow"));
        std::fs::write(&tmp_pow, include_bytes!("../../POWER-PLAN/EXOVANCE.pow")).unwrap();
        let _guard = TempSchemeGuard(scheme_id);
        crate::host::run(
            "powercfg.exe",
            &[
                "/import".into(),
                tmp_pow.to_string_lossy().into_owned(),
                scheme_id.to_string(),
            ],
        )
        .unwrap();
        let _ = std::fs::remove_file(&tmp_pow);

        let backend = native::WinPowerBackend;
        for (sg, st, expected) in [
            (SUB_VIDEO, SET_DISPLAY_OFF, 0),
            (SUB_VIDEO, SET_CONSOLE_LOCK_OFF, 0),
            (SUB_VIDEO, SET_DISPLAY_DIM, 0),
            (SUB_USB, SET_USB_SEL_SUSPEND, 0),
            (SUB_USB, SET_USB3_LPM, 0),
            (SUB_DISK, SET_NVME_IDLE, 0),
            (SUB_PROCESSOR, SET_MIN_CPU, 100),
            (SUB_PROCESSOR, SET_IDLE_DISABLE, 0),
            (SUB_INTSTEER, SET_INTSTEER_MODE, 4),
        ] {
            let (ac, dc) = backend.read_value(scheme_id, sg, st).unwrap();
            assert_eq!(ac, Some(expected), "AC mismatch for {sg}/{st}");
            assert_eq!(dc, Some(expected), "DC mismatch for {sg}/{st}");
        }
    }

    #[test]
    fn compare_schemes_diff_highlights_differences() {
        let a = uuid::uuid!("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa");
        let b = uuid::uuid!("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb");
        let mut backend = MockPowerBackend::with_scheme(a, "Esports");
        backend
            .values
            .insert((a, SUB_VIDEO, SET_DISPLAY_OFF), (Some(0), Some(0)));
        backend
            .values
            .insert((b, SUB_VIDEO, SET_DISPLAY_OFF), (Some(900), Some(300)));
        let text = compare_schemes_diff(&backend, a, "Esports", b, "Balanced").unwrap();
        assert!(text.contains("Отличий: 1"));
        assert!(text.contains("900"));
    }

    #[test]
    fn rust_power_scheme_manager_tree_visibility_and_safety_work() {
        let a = uuid::uuid!("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa");
        let mut backend = MockPowerBackend::with_scheme(a, "Exovance v2");
        backend
            .values
            .insert((a, SUB_VIDEO, SET_DISPLAY_OFF), (Some(0), Some(0)));
        backend
            .values
            .insert((a, SUB_PROCESSOR, SET_IDLE_DISABLE), (Some(0), Some(0)));

        let tree = load_full_scheme_tree(&backend, a).unwrap();
        assert!(!tree.is_empty());
        assert!(tree.iter().any(|sg| sg.id == SUB_PROCESSOR));

        // Active scheme deletion must fail closed
        assert!(delete_scheme(&backend, a).is_err());

        // GUID extraction from localized powercfg output
        let parsed = extract_first_guid(
            "Схема управления питанием GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)",
        );
        assert_eq!(
            parsed,
            Some(uuid::uuid!("381b4222-f694-41f0-9685-ff5bb260df2e"))
        );

        // Single setting visibility toggle with backup + readback
        let mut reg = crate::registry::MockRegistry::new();
        let subkey = format!(
            r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\{SUB_PROCESSOR}\{SET_IDLE_DISABLE}"
        );
        reg.seed(Hive::Hklm, &subkey, "Attributes", RegValue::Dword(1));
        let report =
            set_setting_visibility(&mut reg, SUB_PROCESSOR, SET_IDLE_DISABLE, true, None).unwrap();
        assert_eq!(report.updated, 1);
        assert_eq!(report.verified, 1);
        assert!(report.verify_mismatches.is_empty());
    }
}
