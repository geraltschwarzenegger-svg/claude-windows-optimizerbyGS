//! Native Windows GPU-accelerated Midnight Violet GUI for Exovance (`eframe` / `egui`).
//! All registry and power actions run on a background worker thread so the UI never freezes.

use crate::{
    bundle::Bundle,
    cleaner, diagnostics,
    gpu::{self, GpuKeyGroup, GpuVendor},
    host,
    inspector::{self, FullPcSnapshot, ServiceStateRow, TweakOrigin},
    journal::Journal,
    launchers,
    network::{self, NetworkMode},
    power,
    power_manager::{self, PowerBackend, PowerSubgroupData, SettingKind, WinPowerBackend},
    prefs,
    profile::{self, PcProfile, ProfileDriftReport},
    registry::{
        self, BackupSnapshot, Hive, RegDiffStatus, RegEntryAudit, RegEntrySpec, RegValue,
        WindowsRegistry,
    },
    startup, tweaks, wizard,
};
use anyhow::{bail, Result};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Layout, Margin, RichText, ScrollArea, Sense, Stroke, TextStyle, Vec2,
};
use serde_json::json;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
};
use uuid::Uuid;
#[path = "demo_review.rs"]
mod demo_review;
#[path = "review_data.rs"]
mod review_data;
#[path = "studio_pages.rs"]
mod studio_pages;
use crate::nvidia;
const SECTIONS: [NavTab; 7] = [
    NavTab::Dashboard,
    NavTab::Hardware,
    NavTab::Games,
    NavTab::System,
    NavTab::Maintenance,
    NavTab::Look,
    NavTab::Experiments,
];

// Midnight Violet Flagship Palette (Strictly ZERO green)
const BG_CANVAS: Color32 = Color32::from_rgb(10, 11, 16);
const BG_SIDEBAR: Color32 = Color32::from_rgb(13, 14, 20);
const BG_CARD: Color32 = Color32::from_rgb(23, 24, 32);
const BG_CARD_ALT: Color32 = Color32::from_rgb(38, 38, 48); // #1B1B30
const BG_INPUT: Color32 = Color32::from_rgb(13, 13, 25); // #0D0D19
const BORDER: Color32 = Color32::from_rgb(43, 41, 63); // #2A2A46
const ACCENT_VIOLET: Color32 = Color32::from_rgb(118, 77, 219);
const ACCENT_LAVENDER: Color32 = Color32::from_rgb(196, 181, 253); // #C4B5FD
const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248); // #38BDF8 (Applied)
const ACCENT_GPU: Color32 = Color32::from_rgb(96, 165, 250); // #60A5FA
const ACCENT_PINK: Color32 = Color32::from_rgb(244, 114, 182); // #F472B6
const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11); // #F59E0B (Drift / Warn)
const ACCENT_CRIMSON: Color32 = Color32::from_rgb(251, 70, 104); // #FB4668 (Error / Reset)
const TEXT_PRIMARY: Color32 = Color32::from_rgb(244, 246, 252); // #F4F6FC
const TEXT_SECONDARY: Color32 = Color32::from_rgb(182, 183, 207); // #9CA8C0
const TEXT_MUTED: Color32 = Color32::from_rgb(170, 171, 197);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavTab {
    Hardware,
    Games,
    Look,
    Dashboard,
    GpuStudio,
    WindowsKernel,
    Power,
    Network,
    Services,
    System,
    Maintenance,
    Experiments,
    Details,
    Recovery,
    Wizard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowsPage {
    Scheduler,
    Gaming,
    Security,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
    Unavailable,
    All,
    Applied,
    NotApplied,
    Drift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DashboardFilter {
    All,
    Changed,
    Unchanged,
    OnlyExovance,
    OnlyLlc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PowerSubTab {
    ProfilesAndAudit,
    FullSchemeManager,
    SchemeDiff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PowerVisFilter {
    All,
    HiddenOnly,
    VisibleOnly,
}

#[derive(Debug, Clone)]
struct ConsoleEntry {
    time: String,
    level: LogLevel,
    message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LogLevel {
    Info,
    Success,
    Warn,
    Error,
}

enum WorkerCommand {
    Refresh,
    AcceptStartup(Box<startup::StartupReport>),
    ApplyOps {
        title: String,
        ops: Vec<RegEntrySpec>,
    },
    ApplyGpu {
        expected: gpu::GpuTarget,
        title: String,
        ops: Vec<RegEntrySpec>,
    },
    ApplyNetwork {
        expected_adapter: network::NetworkAdapter,
        mode: NetworkMode,
    },
    ActivatePowerProfile(PowerProfileChoice),
    SwitchPowerScheme(Uuid),
    ApplyPowerBaseline(Uuid),
    SetPowerIdleDisable {
        scheme: Uuid,
        value: u32,
    },
    ComparePowerSchemes {
        id_a: Uuid,
        name_a: String,
        id_b: Uuid,
        name_b: String,
    },
    LoadPowerTree(Uuid),
    WritePowerSetting {
        previous: (Option<u32>, Option<u32>),
        scheme: Uuid,
        subgroup: Uuid,
        setting: Uuid,
        name: String,
        ac: Option<u32>,
        dc: Option<u32>,
    },
    DuplicatePowerScheme(Uuid),
    RenamePowerScheme {
        scheme: Uuid,
        new_name: String,
    },
    DeletePowerScheme(Uuid),
    ExportPowerScheme {
        scheme: Uuid,
        name: String,
    },
    ImportPowerScheme(PathBuf),
    UnhideAllPowerSettings,
    SetPowerSettingVisibility {
        scheme: Uuid,
        subgroup: Uuid,
        setting: Uuid,
        visible: bool,
    },
    RestoreBackup(BackupSnapshot),
    ApplyMaxRefreshRate(launchers::DisplaySnapshot),
    LaunchTool(String),
    V5(Box<nvidia::NvidiaAudit>, bool),
    ClearStaleNvidiaBackup,
    PowerBack(Uuid, Uuid),
    ConfirmedPower(PowerProfileChoice, Uuid),
    ExportDiagnostics,
    SaveProfile,
    DeleteProfile,
    AcceptCurrentFingerprints,
    ResyncProfile(Box<(PcProfile, profile::ProfileResyncPlan)>),
    SetNvVibrance(i32),
    SetNvScaling(nvidia::NvScaling),
    ApplyNvDrs {
        label: String,
        updates: Vec<(u32, Option<u32>)>,
    },
    ScanClean(cleaner::CleanKind),
    ExecuteClean(cleaner::CleanKind, cleaner::CleanPlan),
    SetAcPowerOverlay(bool),
    SetMemoryCompression(bool),
    SetTimezone(String),
    RunWizard {
        steps: Vec<wizard::WizardStepId>,
        is_laptop: bool,
        expected_nvidia: Option<Box<nvidia::NvidiaAudit>>,
        expected_power_guid: Option<Uuid>,
        needs_admin: bool,
    },
}

#[derive(Debug, Clone, Copy)]
enum PowerProfileChoice {
    ExovanceV2,
    Arsenza,
    LlcBalanced,
    FileBalanced,
    FileUltimate,
}

impl WorkerCommand {
    fn read_only(&self) -> bool {
        matches!(
            self,
            Self::Refresh
                | Self::ComparePowerSchemes { .. }
                | Self::LoadPowerTree(_)
                | Self::ExportDiagnostics
                | Self::ScanClean(_)
                | Self::LaunchTool(_)
        )
    }
    fn elevated(&self) -> bool {
        match self {
            Self::ApplyOps { ops, .. } => ops.iter().any(|op| op.hive == Hive::Hklm),
            Self::RestoreBackup(b) => b.entries.iter().any(|e| e.hive == Hive::Hklm),
            Self::ExecuteClean(_, plan) => plan.needs_admin(),
            Self::ApplyGpu { .. }
            | Self::ApplyNetwork { .. }
            | Self::ResyncProfile(_)
            | Self::ActivatePowerProfile(_)
            | Self::ConfirmedPower(_, _)
            | Self::SwitchPowerScheme(_)
            | Self::PowerBack(_, _)
            | Self::ApplyPowerBaseline(_)
            | Self::SetPowerIdleDisable { .. }
            | Self::WritePowerSetting { .. }
            | Self::DuplicatePowerScheme(_)
            | Self::RenamePowerScheme { .. }
            | Self::DeletePowerScheme(_)
            | Self::ImportPowerScheme(_)
            | Self::SetPowerSettingVisibility { .. }
            | Self::UnhideAllPowerSettings
            | Self::SetAcPowerOverlay(_)
            | Self::SetMemoryCompression(_)
            | Self::SetTimezone(_)
            | Self::V5(_, _)
            | Self::ApplyNvDrs { .. } => true,
            Self::RunWizard { needs_admin, .. } => *needs_admin,
            _ => false,
        }
    }
}
enum WorkerEvent {
    V5Undo(Option<Result<Box<nvidia::NvidiaAudit>, String>>),
    PowerUndo(Option<(Uuid, Uuid)>),
    Snapshot(Box<FullPcSnapshot>),
    Profile(Option<PcProfile>),
    Startup(Arc<startup::StartupReport>),
    PowerTree {
        scheme: Uuid,
        subgroups: Vec<PowerSubgroupData>,
    },
    PowerDiff(String),
    Log(ConsoleEntry),
    Toast {
        level: LogLevel,
        text: String,
    },
    Busy(bool),
    CleanPlanReady(cleaner::CleanKind, cleaner::CleanPlan),
    WizardUpdate {
        id: wizard::WizardStepId,
        status: wizard::WizardStepStatus,
    },
    WizardFinished,
    WizardAborted,
}

struct ExovanceGuiApp {
    ru: bool,
    data_root: Option<PathBuf>,
    review: Option<demo_review::Review>,
    v5_undo: Option<Result<Box<nvidia::NvidiaAudit>, String>>,
    power_undo: Option<(Uuid, Uuid)>,
    theme: usize,
    tab: NavTab,
    return_tab: NavTab,
    nv_vibrance_draft: i32,
    nv_scaling_draft: nvidia::NvScaling,
    selected_tz: String,
    snapshot: Option<Arc<FullPcSnapshot>>,
    demo: bool,
    saved_profile: Option<PcProfile>,
    drift_report: Option<ProfileDriftReport>,
    startup: Option<Arc<startup::StartupReport>>,
    show_startup: bool,
    audit_details: bool,
    show_subsystems: bool,
    busy: bool,
    cmd_tx: Sender<WorkerCommand>,
    evt_rx: Receiver<WorkerEvent>,
    console_open: bool,
    console_logs: Vec<ConsoleEntry>,
    toast: Option<(LogLevel, String)>,
    confirmation: Option<(String, WorkerCommand)>,

    // Dashboard filter
    dash_filter: DashboardFilter,

    // GPU Studio state
    selected_gpu_idx: usize,
    gpu_selected_keys: HashSet<String>,
    gpu_selection_initialized_for: Option<String>,
    gpu_search: String,
    gpu_group_filter: Option<GpuKeyGroup>,
    gpu_status_filter: StatusFilter,

    // Windows & Kernel expandable cards
    windows_page: WindowsPage,
    expanded_categories: HashSet<String>,

    // Network expandable details
    selected_nic_idx: usize,
    net_mode: NetworkMode,
    net_show_keys: bool,
    net_search: String,

    // Power scheme manager & diff viewer
    power_subtab: PowerSubTab,
    power_mgr_scheme: Option<Uuid>,
    power_mgr_loaded_for: Option<Uuid>,
    power_mgr_requested: Option<Uuid>,
    power_mgr_tree: Vec<PowerSubgroupData>,
    power_mgr_subgroup: Option<Uuid>,
    power_mgr_search: String,
    power_mgr_vis_filter: PowerVisFilter,
    power_mgr_drafts: HashMap<(Uuid, Uuid), (Option<u32>, Option<u32>)>,
    power_mgr_rename_buf: String,
    power_mgr_import_buf: String,
    power_diff_target: Option<Uuid>,
    power_diff_text: Option<String>,

    // Recovery preview
    selected_backup_path: Option<PathBuf>,
    selected_backup_preview: Option<BackupSnapshot>,

    // Guided 0% -> 100% Setup Wizard
    wizard_steps: Vec<wizard::WizardStep>,
    wizard_running: bool,
    wizard_finished: bool,
    wizard_cancel: Arc<AtomicBool>,
    wizard_demo_next: Option<std::time::Instant>,
}

pub fn run(
    external_root: Option<PathBuf>,
    read_only_demo: bool,
    review: Option<PathBuf>,
    screen: usize,
) -> Result<()> {
    if review
        .as_ref()
        .is_some_and(|p| !read_only_demo || p.exists() || !p.is_absolute())
    {
        bail!("Для проверки нужен новый абсолютный путь и --demo");
    }
    let marker = review.as_ref().map(|d| d.join("review-ok.txt"));
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: if review.is_some() {
            demo_review::viewport()
        } else {
            egui::ViewportBuilder::default()
                .with_title(format!("Exovance Studio {}", env!("CARGO_PKG_VERSION")))
                .with_inner_size([1000.0, 700.0])
                .with_min_inner_size([800.0, 520.0])
                .with_decorations(false)
        },
        ..Default::default()
    };

    eframe::run_native(
        "Exovance Studio",
        options,
        Box::new(move |cc| {
            setup_fonts(&cc.egui_ctx);
            setup_midnight_violet_theme(&cc.egui_ctx);
            Ok(Box::new(ExovanceGuiApp::new(
                cc.egui_ctx.clone(),
                external_root,
                read_only_demo,
                review,
                screen,
            )))
        }),
    )
    .map_err(|err| anyhow::anyhow!("Ошибка запуска графического интерфейса: {err}"))?;
    if marker.is_some_and(|p| !p.is_file()) {
        bail!("Демонстрационная проверка не завершена");
    }
    Ok(())
}

fn semibold() -> FontFamily {
    FontFamily::Name("Studio Semibold".into())
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let font_dir = PathBuf::from(system_root).join("Fonts");

    for (name, file) in [
        ("SegoeUIVar", "SegUIVar.ttf"),
        ("SegoeUI", "segoeui.ttf"),
        ("SegoeUISemibold", "seguisb.ttf"),
    ] {
        let path = font_dir.join(file);
        if let Ok(bytes) = std::fs::read(&path) {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
        }
    }

    if fonts.font_data.contains_key("SegoeUI") {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "SegoeUI".to_owned());
    }
    if fonts.font_data.contains_key("SegoeUIVar") {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "SegoeUIVar".to_owned());
    }

    // egui's strong() changes text colour only. Register an actual heavier
    // face with the same Cyrillic and symbol fallbacks as the body text.
    let mut headings = fonts.families[&FontFamily::Proportional].clone();
    if fonts.font_data.contains_key("SegoeUISemibold") {
        headings.insert(0, "SegoeUISemibold".to_owned());
    }
    fonts.families.insert(semibold(), headings);

    for mono_file in ["CascadiaMono.ttf", "consola.ttf", "lucon.ttf"] {
        let path = font_dir.join(mono_file);
        if let Ok(bytes) = std::fs::read(&path) {
            fonts
                .font_data
                .insert("WinMono".to_owned(), Arc::new(FontData::from_owned(bytes)));
            let fam = fonts.families.entry(FontFamily::Monospace).or_default();
            fam.insert(0, "WinMono".to_owned());
            if fonts.font_data.contains_key("SegoeUI") {
                fam.push("SegoeUI".to_owned());
            }
            break;
        }
    }

    ctx.set_fonts(fonts);
}

fn setup_midnight_violet_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = BG_CARD;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.faint_bg_color = BG_CARD_ALT;
    visuals.code_bg_color = BG_INPUT;
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(139, 92, 246, 90);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_VIOLET);
    visuals.hyperlink_color = ACCENT_LAVENDER;
    visuals.warn_fg_color = ACCENT_AMBER;
    visuals.error_fg_color = ACCENT_CRIMSON;
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(7);

    visuals.widgets.inactive.bg_fill = BG_CARD_ALT;
    visuals.widgets.inactive.weak_bg_fill = BG_CARD_ALT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(7);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 34, 68);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(38, 34, 68);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_VIOLET);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(7);

    visuals.widgets.active.bg_fill = ACCENT_VIOLET;
    visuals.widgets.active.weak_bg_fill = ACCENT_VIOLET;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_LAVENDER);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(7);

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 8.0;
    style.spacing.item_spacing = Vec2::new(10.0, 9.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.window_margin = Margin::same(14);
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(23.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(12.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.5, FontFamily::Monospace),
    );
    ctx.set_style(style);
}

impl ExovanceGuiApp {
    fn new(
        ctx: egui::Context,
        external_root: Option<PathBuf>,
        read_only_demo: bool,
        review: Option<PathBuf>,
        screen: usize,
    ) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (evt_tx, evt_rx) = mpsc::channel();
        let data_root = if review.is_some() {
            None
        } else {
            host::data_root().ok()
        };
        let worker_data_root = data_root.clone();
        let fixture = review.is_some();
        let wizard_cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&wizard_cancel);
        if !fixture {
            thread::spawn(move || {
                worker_loop(
                    ctx,
                    cmd_rx,
                    evt_tx,
                    external_root,
                    worker_data_root,
                    read_only_demo,
                    worker_cancel,
                );
            });

            let _ = cmd_tx.send(WorkerCommand::Refresh);
        }
        let loaded_prefs = if fixture || read_only_demo {
            prefs::UiPrefs::default()
        } else {
            data_root.as_deref().map(prefs::load).unwrap_or_default()
        };

        Self {
            ru: loaded_prefs.ru,
            data_root,
            theme: loaded_prefs.theme,
            review: review.map(demo_review::Review::new),
            v5_undo: None,
            power_undo: None,
            tab: SECTIONS.get(screen).copied().unwrap_or(NavTab::Dashboard),
            return_tab: NavTab::Dashboard,
            nv_vibrance_draft: 50,
            nv_scaling_draft: nvidia::NvScaling::FullScreen,
            selected_tz: String::new(),
            snapshot: fixture.then(|| Arc::new(review_data::snapshot())),
            demo: read_only_demo,
            saved_profile: None,
            drift_report: None,
            startup: None,
            show_startup: false,
            audit_details: false,
            show_subsystems: false,
            busy: !fixture,
            cmd_tx,
            evt_rx,
            console_open: false,
            console_logs: vec![ConsoleEntry {
                time: chrono::Local::now().format("%H:%M:%S").to_string(),
                level: LogLevel::Info,
                message: "Запуск живого сканирования ПК и реестра Windows...".into(),
            }],
            toast: None,
            confirmation: None,
            dash_filter: DashboardFilter::All,
            selected_gpu_idx: 0,
            gpu_selected_keys: HashSet::new(),
            gpu_selection_initialized_for: None,
            gpu_search: String::new(),
            gpu_group_filter: None,
            gpu_status_filter: StatusFilter::All,
            windows_page: WindowsPage::Scheduler,
            expanded_categories: HashSet::new(),
            selected_nic_idx: 0,
            net_mode: NetworkMode::OriginalLlc,
            net_show_keys: false,
            net_search: String::new(),
            power_subtab: PowerSubTab::ProfilesAndAudit,
            power_mgr_scheme: None,
            power_mgr_loaded_for: None,
            power_mgr_requested: None,
            power_mgr_tree: Vec::new(),
            power_mgr_subgroup: None,
            power_mgr_search: String::new(),
            power_mgr_vis_filter: PowerVisFilter::All,
            power_mgr_drafts: HashMap::new(),
            power_mgr_rename_buf: String::new(),
            power_mgr_import_buf: String::new(),
            power_diff_target: None,
            power_diff_text: None,
            selected_backup_path: None,
            selected_backup_preview: None,
            wizard_steps: Vec::new(),
            wizard_running: false,
            wizard_finished: false,
            wizard_cancel,
            wizard_demo_next: None,
        }
    }

    fn t<'a>(&self, ru: &'a str, en: &'a str) -> &'a str {
        if self.ru {
            ru
        } else {
            en
        }
    }

    fn persist_ui_prefs(&self) {
        if self.demo || self.review.is_some() {
            return;
        }
        if let Some(root) = self.data_root.as_deref() {
            let _ = prefs::save(
                root,
                prefs::UiPrefs {
                    theme: self.theme,
                    ru: self.ru,
                },
            );
        }
    }

    fn open_subpage(&mut self, target: NavTab) {
        if SECTIONS.contains(&self.tab) {
            self.return_tab = self.tab;
        }
        self.tab = target;
    }

    fn confirmation_warning(&self, cmd: &WorkerCommand) -> &'static str {
        if let WorkerCommand::ApplyOps { ops, .. } = cmd {
            for op in ops {
                match (op.name.as_str(), &op.action) {
                    ("OverlayTestMode",_) => return self.t(
                        "Изменятся два параметра DWM и видеодрайвера. Возможен рост задержки. Перезагрузите ПК для проверки. Для отмены используйте резервную копию.",
                        "Changes two DWM and graphics settings. Latency may increase. Restart to verify. Restore your backup to undo.",
                    ),
                    ("EnableLUA",registry::RegAction::Set{value: RegValue::Dword(0),..}) => return self.t(
                        "Отключение UAC ослабляет защиту Windows. Рекомендуется оставить UAC включённым.",
                        "Disabling UAC weakens Windows security. Keep UAC enabled.",
                    ),
                    ("DisableEnhancedNotifications",registry::RegAction::Set{..}) => return self.t(
                        "Профиль скрывает в том числе предупреждения безопасности Windows.",
                        "This preset also hides Windows Security notifications.",
                    ),
                    ("Start",_) if op.subkey.eq_ignore_ascii_case(tweaks::MMCSS_SERVICE_KEY) => return self.t(
                        "Изменится только тип запуска MMCSS. Отключение может нарушить воспроизведение звука.",
                        "Only the MMCSS startup type will change. Disabling it can interrupt audio playback.",
                    ),
                    ("Start",_) => return self.t(
                        "Изменения могут нарушить работу служб, печати, поиска или устройств. Для возврата исходных значений используйте резервную копию.",
                        "Changing services can affect printing, search or devices. Restore the backup to recover original values.",
                    ),
                    _=>{}
                }
            }
        }
        match cmd {
            WorkerCommand::ApplyGpu { ops,.. } if ops.iter().any(|op| matches!(op.action,registry::RegAction::DeleteValue)) => self.t(
                "Параметры будут удалены, включая ранее заданные драйвером. Для возврата прежних значений используйте копию.",
                "This removes settings including existing driver values. Restore a backup to recover previous values."),
            WorkerCommand::V5(..)=>self.t("Проверьте значения до записи. Настройки действуют на все игры.","Review changes for all games."),
            WorkerCommand::ClearStaleNvidiaBackup => self.t(
                "Удалит устаревший файл отката nvidia-v5-pending.json, чтобы разблокировать применение профиля NVIDIA V5. Настройки драйвера не изменяются.",
                "Removes the stale nvidia-v5-pending.json backup file so NVIDIA V5 can be applied again. Driver settings are unchanged.",
            ),
            WorkerCommand::PowerBack(..)|WorkerCommand::SwitchPowerScheme(_)=>self.t("Windows переключит активную схему.","Windows will switch power plans."),
            WorkerCommand::ActivatePowerProfile(PowerProfileChoice::FileBalanced)=>self.t("Studio экспортирует активную схему и включит Balanced. Ранее импортированная схема сохраняет ваши правки.","The current plan is exported before switching to Balanced."),
            WorkerCommand::ActivatePowerProfile(PowerProfileChoice::FileUltimate)=>self.t("Studio экспортирует активную схему и включит выбранную. Если она уже установлена через Studio, её параметры сохранятся. Ultimate может повысить нагрев и расход батареи.","Studio exports the current plan and activates the selection. Existing Studio imports are reused. Ultimate may increase heat and battery drain."),
            WorkerCommand::ApplyNetwork{mode:NetworkMode::ModerationOff|NetworkMode::ModerationOn,..}=>self.t("Изменится модерация прерываний одного адаптера. Возможен рост нагрузки на ЦП. После перезагрузки нажмите F5.","Changes interrupt moderation on one adapter. CPU usage may increase. Press F5 after restarting."),
            WorkerCommand::ApplyNetwork{mode:NetworkMode::Revert,..}=>self.t("Удаляются все параметры из сетевого набора, включая общие настройки NDIS. Для возврата прежних значений используйте копию.","Deletes the full adapter preset and shared NDIS settings. Use a backup to restore previous values."),
            WorkerCommand::ApplyNetwork{mode:NetworkMode::PowersavingOff,..}=>self.t("Может прерваться подключение. Пробуждение через сеть будет отключено.","Connectivity may be interrupted. Wake-on-LAN will be disabled."),
            WorkerCommand::ApplyNetwork{mode:NetworkMode::OriginalLlc,..}=>self.t("Может прерваться подключение. Параметры NDIS влияют на всю систему.","Connectivity may be interrupted. NDIS settings affect the whole system."),
            WorkerCommand::SetPowerIdleDisable{..}|WorkerCommand::ApplyPowerBaseline(_)=>self.t("Изменения затронут текущую схему питания от сети и батареи. Возможен рост температуры и энергопотребления. Перед изменением Studio экспортирует схему в .pow.","Changes affect the active plan on AC and battery. Heat and power use may increase. Studio exports a .pow backup first."),
            WorkerCommand::ApplyGpu { .. } => self.t(
                "Параметры LLC могут влиять на энергопотребление, нагрев и стабильность драйвера.",
                "LLC settings may affect power, heat and stability.",
            ),
            WorkerCommand::RestoreBackup(snapshot) if snapshot.version == 1 => self.t(
                "Старая копия. Откат может перезаписать более новые значения реестра.",
                "Legacy backup. Restoring may overwrite newer registry values.",
            ),
            WorkerCommand::DeletePowerScheme(_) | WorkerCommand::WritePowerSetting{..} | WorkerCommand::RenamePowerScheme{..}=>self.t("Studio сначала экспортирует схему в файл .pow в папку журнала. Перезагрузка обычно не нужна.","Studio exports a .pow backup first. Normally no restart is required."),
            WorkerCommand::DeleteProfile => self.t(
                "Удаление нельзя отменить.","Deletion cannot be undone.",
            ),
            WorkerCommand::AcceptStartup(_) => self.t("Сохранится только список Run для сравнения. Программы останутся как есть.","This saves the Run inventory for comparison. No programs will be switched on or off."),
            WorkerCommand::SaveProfile => self.t("Сохранятся совпавшие цели и активная схема. Предыдущий профиль будет заменён. Это не резервная копия.","Matched targets and the active plan will replace the previous profile. This is not a backup."),
            WorkerCommand::ResyncProfile(_) => self.t(
                "Проверьте значения реестра и схему питания. Общие параметры NDIS могут прервать связь. Команды netsh не запускаются.",
                "Review registry values and the power plan. Shared NDIS settings can interrupt connectivity. No netsh commands will run.",
            ),
            WorkerCommand::SetNvVibrance(_) => self.t(
                "Изменяет цифровую интенсивность цвета (Digital Vibrance) на активных дисплеях NVIDIA. Стандартное значение — 50%.",
                "Changes Digital Vibrance on active NVIDIA displays. Default is 50%.",
            ),
            WorkerCommand::SetNvScaling(_) => self.t(
                "Изменяет режим масштабирования вывода NVIDIA. Экран может кратковременно мигнуть.",
                "Changes NVIDIA display scaling mode. Screen may briefly flicker.",
            ),
            WorkerCommand::ApplyNvDrs { .. } => self.t(
                "Меняет выбранные публичные параметры глобального профиля NVIDIA DRS и проверяет обратное чтение. Перезапустите открытые игры.",
                "Updates selected public NVIDIA DRS Base Profile settings with readback verification. Restart open games.",
            ),
            WorkerCommand::ExecuteClean(cleaner::CleanKind::ShaderCache, _) => self.t(
                "Удаление необратимо. После очистки игры заново скомпилируют шейдеры при первом запуске (возможны временные фризы). Символические ссылки пропускаются.",
                "Deletion is irreversible. Games will recompile shaders on next launch. Symlinks and reparse points are skipped.",
            ),
            WorkerCommand::ExecuteClean(cleaner::CleanKind::SafeDiskCleanup, _) => self.t(
                "Удаление необратимо. Удаляются только временные файлы старше 7 дней, дампы сбоев и отчёты WER. Занятые файлы и ссылки пропускаются.",
                "Deletion is irreversible. Only temp files older than 7 days, crash dumps and WER reports are removed. Locked files and symlinks are skipped.",
            ),
            WorkerCommand::SetAcPowerOverlay(_) => self.t(
                "Меняет системное наложение режима питания Windows при работе от сети (AC). На батарее изменение заблокировано.",
                "Changes Windows AC power overlay mode. Blocked while on battery.",
            ),
            WorkerCommand::SetMemoryCompression(_) => self.t(
                "Меняет сжатие памяти Windows (MMAgent). Для полного вступления в силу требуется ручная перезагрузка ПК.",
                "Changes Windows Memory Compression (MMAgent). A manual restart is required for full effect.",
            ),
            WorkerCommand::SetTimezone(_) => self.t(
                "Изменяет системный часовой пояс Windows через tzutil и запрашивает синхронизацию времени.",
                "Changes the Windows system timezone via tzutil and requests a time sync.",
            ),
            WorkerCommand::RunWizard { .. } => self.t(
                "Studio применит выбранные шаги по очереди (0% → 100%), создаст резервные копии перед каждым изменением и проверит результат. Автоматическая перезагрузка не выполняется.",
                "Studio will apply the selected steps sequentially (0% → 100%), create backups before each write, and verify readback. No automatic reboot will occur.",
            ),
            _ => self.t(
                "Проверьте выбранное действие. Для вступления изменений в силу может потребоваться перезагрузка.",
                "Review this action. Changes may require a restart.",
            ),
        }
    }

    fn send(&mut self, cmd: WorkerCommand) {
        if self.busy || self.confirmation.is_some() {
            return;
        }
        let title = match &cmd {
            WorkerCommand::ApplyGpu { title, ops, .. } | WorkerCommand::ApplyOps { title, ops } => {
                Some(format!("{title} · {}", ops.len()))
            }
            WorkerCommand::ApplyNetwork {
                expected_adapter,
                mode,
            } => Some(format!(
                "{} · {}",
                expected_adapter.driver_desc,
                mode.title()
            )),
            WorkerCommand::V5(_, undo) => Some(if *undo {
                "Вернуть исходные значения NVIDIA".into()
            } else {
                "Профиль LLC · NVIDIA V5".into()
            }),
            WorkerCommand::ClearStaleNvidiaBackup => Some(
                self.t(
                    "Очистить устаревшую копию NVIDIA V5",
                    "Clear stale NVIDIA V5 backup",
                )
                .into(),
            ),
            WorkerCommand::PowerBack(_, before) => {
                Some(format!("Вернуть схему питания · {before}"))
            }
            WorkerCommand::SwitchPowerScheme(id) => {
                Some(format!("Активировать схему питания {id}"))
            }
            WorkerCommand::DuplicatePowerScheme(id) => Some(format!("Создать копию схемы {id}")),
            WorkerCommand::RenamePowerScheme { scheme, new_name } => {
                Some(format!("Схема {scheme} → {new_name}"))
            }
            WorkerCommand::ImportPowerScheme(path) => {
                Some(format!("Импорт схемы · {}", path.display()))
            }
            WorkerCommand::ExportPowerScheme { scheme, .. } => {
                Some(format!("Экспорт схемы {scheme}"))
            }
            WorkerCommand::WritePowerSetting {
                scheme,
                name,
                previous,
                ac,
                dc,
                ..
            } => Some(format!(
                "{scheme} · {name}\nAC/DC {previous:?} → {ac:?} / {dc:?}"
            )),
            WorkerCommand::SetPowerSettingVisibility {
                scheme,
                setting,
                visible,
                ..
            } => Some(format!("{scheme} · {setting} · видимость {visible}")),
            WorkerCommand::AcceptCurrentFingerprints => {
                Some("Обновить отпечатки оборудования в профиле".into())
            }
            WorkerCommand::SetPowerIdleDisable { value, .. } => {
                Some(format!("IDLEDISABLE = {value}  ·  AC / DC"))
            }
            WorkerCommand::ApplyMaxRefreshRate(d) => Some(format!(
                "{} · {} · {} → {} Гц",
                d.device_name, d.description, d.current_hz, d.best_hz
            )),
            WorkerCommand::ActivatePowerProfile(choice) => Some(format!(
                "{} · {}",
                self.t("Активировать схему", "Activate plan"),
                match choice {
                    PowerProfileChoice::ExovanceV2 => "Exovance v2",
                    PowerProfileChoice::Arsenza => "Exovance v2.3 (Arsenza)",
                    PowerProfileChoice::FileBalanced => "LLC Balanced (.pow)",
                    PowerProfileChoice::FileUltimate => "LLC Ultimate (.pow)",
                    PowerProfileChoice::LlcBalanced => "Balanced (LLC CMD)",
                }
            )),
            WorkerCommand::DeletePowerScheme(id) => {
                Some(format!("{} {id}", self.t("Удалить схему", "Delete scheme")))
            }
            WorkerCommand::RestoreBackup(_) => Some(
                self.t(
                    "Восстановить реестр из выбранной копии",
                    "Restore registry from selected backup",
                )
                .into(),
            ),
            WorkerCommand::SaveProfile => {
                Some(self.t("Сохранить профиль ПК", "Save PC profile").into())
            }
            WorkerCommand::AcceptStartup(_) => Some(
                self.t("Запомнить автозагрузку", "Save startup inventory")
                    .into(),
            ),
            WorkerCommand::ResyncProfile(_) => Some(
                self.t("Применить сохранённый профиль", "Apply saved profile")
                    .into(),
            ),
            WorkerCommand::UnhideAllPowerSettings => Some(
                self.t(
                    "Показать скрытые параметры питания",
                    "Unhide power settings",
                )
                .into(),
            ),
            WorkerCommand::DeleteProfile => {
                Some(self.t("Удалить профиль ПК", "Delete PC profile").into())
            }
            WorkerCommand::ApplyPowerBaseline(_) => Some(
                self.t(
                    "Применить эталон Exovance к текущей схеме",
                    "Apply Exovance baseline to current plan",
                )
                .into(),
            ),
            WorkerCommand::SetNvVibrance(pct) => Some(format!(
                "{} → {pct}%",
                self.t("NVIDIA Digital Vibrance", "NVIDIA Digital Vibrance")
            )),
            WorkerCommand::SetNvScaling(mode) => Some(format!(
                "{} → {}",
                self.t("NVIDIA Масштабирование", "NVIDIA GPU Scaling"),
                mode.label(self.ru)
            )),
            WorkerCommand::ApplyNvDrs { label, updates } => {
                Some(format!("NVIDIA DRS · {label} ({})", updates.len()))
            }
            WorkerCommand::ExecuteClean(kind, plan) => Some(format!(
                "{} · {} ({} {})",
                match kind {
                    cleaner::CleanKind::ShaderCache => {
                        self.t("Очистка кэша шейдеров", "Shader cache cleanup")
                    }
                    cleaner::CleanKind::SafeDiskCleanup => {
                        self.t("Безопасная очистка диска", "Safe disk cleanup")
                    }
                },
                cleaner::format_bytes(plan.total_bytes),
                plan.total_files,
                self.t("файлов", "files")
            )),
            WorkerCommand::SetAcPowerOverlay(best) => Some(
                if *best {
                    self.t(
                        "Режим от сети (AC) → Максимальная производительность",
                        "AC Power Mode → Best Performance",
                    )
                } else {
                    self.t(
                        "Режим от сети (AC) → Сбалансированный",
                        "AC Power Mode → Balanced",
                    )
                }
                .into(),
            ),
            WorkerCommand::SetMemoryCompression(enable) => Some(
                if *enable {
                    self.t(
                        "Включить сжатие памяти Windows",
                        "Enable Memory Compression",
                    )
                } else {
                    self.t(
                        "Отключить сжатие памяти Windows",
                        "Disable Memory Compression",
                    )
                }
                .into(),
            ),
            WorkerCommand::SetTimezone(tz) => Some(format!(
                "{} → {tz}",
                self.t("Часовой пояс Windows", "Windows timezone")
            )),
            WorkerCommand::RunWizard { steps, .. } => Some(format!(
                "{} ({} {})",
                self.t("Мастер настройки Exovance", "Exovance Setup Wizard"),
                steps.len(),
                self.t("шагов", "steps")
            )),
            _ => None,
        };
        if let Some(title) = title {
            self.confirmation = Some((title, cmd));
            return;
        }
        self.dispatch(cmd);
    }

    fn dispatch(&mut self, cmd: WorkerCommand) {
        if self.review.is_some() || (self.demo && !cmd.read_only()) {
            return;
        }
        if cmd.elevated() && !host::is_admin() {
            let screen = SECTIONS
                .iter()
                .position(|t| *t == self.tab)
                .or_else(|| SECTIONS.iter().position(|t| *t == self.return_tab))
                .unwrap_or(0);
            let text = if host::relaunch_as_admin(screen).unwrap_or(false) {
                "Открылось окно администратора. После новой проверки повторно выберите действие и подтвердите план. Здесь ничего не записано."
            } else {
                "Повышение прав отменено или недоступно. Запись не выполнялась."
            };
            self.toast = Some((LogLevel::Warn, text.into()));
            return;
        }
        let cmd = if let WorkerCommand::ActivatePowerProfile(choice) = cmd {
            let Some(before) = self.snapshot.as_ref().and_then(|s| s.power.active_guid) else {
                self.toast = Some((
                    LogLevel::Warn,
                    "Текущая схема неизвестна. Обновите снимок.".into(),
                ));
                return;
            };
            WorkerCommand::ConfirmedPower(choice, before)
        } else {
            cmd
        };
        if let WorkerCommand::LoadPowerTree(id) = &cmd {
            self.power_mgr_requested = Some(*id);
            self.power_mgr_loaded_for = None;
            self.power_mgr_tree.clear();
            self.power_mgr_drafts.clear();
        }
        if let WorkerCommand::RunWizard { .. } = &cmd {
            self.wizard_cancel.store(false, Ordering::Relaxed);
            self.wizard_running = true;
            self.wizard_finished = false;
            for step in &mut self.wizard_steps {
                step.status = wizard::WizardStepStatus::Pending;
            }
        }
        self.busy = self.cmd_tx.send(cmd).is_ok();
        if !self.busy {
            self.wizard_running = false;
            self.toast = Some((
                LogLevel::Error,
                self.t(
                    "Рабочий поток остановлен. Перезапустите Studio.",
                    "Worker stopped. Restart Studio.",
                )
                .into(),
            ));
        }
    }

    fn drain_events(&mut self) {
        while let Ok(evt) = self.evt_rx.try_recv() {
            match evt {
                WorkerEvent::V5Undo(undo) => self.v5_undo = undo,
                WorkerEvent::PowerUndo(undo) => self.power_undo = undo,
                WorkerEvent::Snapshot(snap) => {
                    let snap = *snap;
                    if let Some(old) = self.snapshot.as_ref() {
                        if let Some(nic) = old.network_adapters.get(self.selected_nic_idx) {
                            self.selected_nic_idx = snap
                                .network_adapters
                                .iter()
                                .position(|n| {
                                    n.adapter.net_cfg_instance_id == nic.adapter.net_cfg_instance_id
                                })
                                .unwrap_or(0);
                        }
                        if let Some(device) = old.gpu_adapters.get(self.selected_gpu_idx) {
                            self.selected_gpu_idx = snap
                                .gpu_adapters
                                .iter()
                                .position(|g| g.target.instance_id == device.target.instance_id)
                                .unwrap_or(0);
                        }
                    }
                    if self.selected_gpu_idx >= snap.gpu_adapters.len() {
                        self.selected_gpu_idx = 0;
                    }
                    if let Some(gpu) = snap.gpu_adapters.get(self.selected_gpu_idx) {
                        if self.gpu_selection_initialized_for.as_deref()
                            != Some(gpu.target.instance_id.as_str())
                        {
                            self.gpu_selected_keys.clear();
                            self.gpu_selection_initialized_for =
                                Some(gpu.target.instance_id.clone());
                        }
                    } else {
                        self.gpu_selected_keys.clear();
                        self.gpu_selection_initialized_for = None;
                    }
                    self.drift_report = self
                        .saved_profile
                        .as_ref()
                        .map(|p| profile::evaluate_drift(p, &snap));
                    if let Some(v) = snap.nvidia.display.vibrance {
                        self.nv_vibrance_draft = v;
                    }
                    if let Some(sc) = snap.nvidia.display.scaling {
                        self.nv_scaling_draft = sc;
                    }
                    if self.selected_tz.is_empty() {
                        if let Some(tz) = &snap.health.timezone_id {
                            self.selected_tz = tz.clone();
                        }
                    }
                    if !self.wizard_running && !self.wizard_finished {
                        let prev_choices: HashMap<wizard::WizardStepId, bool> = self
                            .wizard_steps
                            .iter()
                            .map(|st| (st.id, st.enabled))
                            .collect();
                        let mut fresh = wizard::build_wizard_plan(&snap);
                        if !prev_choices.is_empty() {
                            for st in &mut fresh {
                                if st.available {
                                    if let Some(&chosen) = prev_choices.get(&st.id) {
                                        st.enabled = chosen;
                                    }
                                }
                            }
                        }
                        self.wizard_steps = fresh;
                    }
                    self.snapshot = Some(Arc::new(snap));
                }
                WorkerEvent::Startup(report) => self.startup = Some(report),
                WorkerEvent::Profile(prof) => {
                    self.drift_report = match (&prof, &self.snapshot) {
                        (Some(p), Some(s)) => Some(profile::evaluate_drift(p, s)),
                        _ => None,
                    };
                    self.saved_profile = prof;
                }
                WorkerEvent::PowerTree { scheme, subgroups } => {
                    self.power_mgr_drafts.clear();
                    for sg in &subgroups {
                        for st in &sg.settings {
                            self.power_mgr_drafts
                                .insert((sg.id, st.setting), (st.ac, st.dc));
                        }
                    }
                    self.power_mgr_scheme = Some(scheme);
                    self.power_mgr_loaded_for = Some(scheme);
                    self.power_mgr_tree = subgroups;
                    if let Some(sel) = self.power_mgr_subgroup {
                        if !self.power_mgr_tree.iter().any(|s| s.id == sel) {
                            self.power_mgr_subgroup = None;
                        }
                    }
                }
                WorkerEvent::PowerDiff(text) => {
                    self.power_diff_text = Some(text);
                }
                WorkerEvent::Log(entry) => {
                    self.console_logs.push(entry);
                    if self.console_logs.len() > 400 {
                        let drain = self.console_logs.len() - 400;
                        self.console_logs.drain(0..drain);
                    }
                }
                WorkerEvent::Toast { level, text } => {
                    self.toast = Some((level, text));
                }
                WorkerEvent::Busy(b) => {
                    self.busy = b;
                }
                WorkerEvent::CleanPlanReady(kind, plan) => {
                    self.busy = false;
                    if plan.total_files == 0 {
                        self.toast = Some((
                            LogLevel::Info,
                            self.t(
                                "Подходящих файлов для удаления не найдено.",
                                "No eligible files found to remove.",
                            )
                            .into(),
                        ));
                    } else {
                        self.send(WorkerCommand::ExecuteClean(kind, plan));
                    }
                }
                WorkerEvent::WizardUpdate { id, status } => {
                    if let Some(step) = self.wizard_steps.iter_mut().find(|s| s.id == id) {
                        step.status = status;
                    }
                }
                WorkerEvent::WizardFinished => {
                    self.wizard_running = false;
                    self.wizard_finished = true;
                }
                WorkerEvent::WizardAborted => {
                    self.wizard_running = false;
                }
            }
        }
    }
}

fn worker_log(
    tx: &Sender<WorkerEvent>,
    ctx: &egui::Context,
    level: LogLevel,
    msg: impl Into<String>,
) {
    let _ = tx.send(WorkerEvent::Log(ConsoleEntry {
        time: chrono::Local::now().format("%H:%M:%S").to_string(),
        level,
        message: msg.into(),
    }));
    ctx.request_repaint();
}

fn log_failures(
    tx: &Sender<WorkerEvent>,
    ctx: &egui::Context,
    journal: Option<&mut Journal>,
    report: &registry::ApplyReport,
) {
    let mut journal = journal;
    for (kind, items) in [
        ("ERR", &report.errors),
        ("VERIFY", &report.verify_mismatches),
    ] {
        for item in items {
            let msg = format!("{kind}: {item}");
            worker_log(tx, ctx, LogLevel::Error, &msg);
            if let Some(log) = journal.as_deref_mut() {
                let _ = log.event(
                    "error",
                    "registry_detail",
                    &msg,
                    json!({"operation": report.title}),
                );
            }
        }
    }
}

fn worker_toast(
    tx: &Sender<WorkerEvent>,
    ctx: &egui::Context,
    level: LogLevel,
    msg: impl Into<String>,
) {
    let _ = tx.send(WorkerEvent::Toast {
        level,
        text: msg.into(),
    });
    ctx.request_repaint();
}

fn worker_loop(
    ctx: egui::Context,
    cmd_rx: Receiver<WorkerCommand>,
    evt_tx: Sender<WorkerEvent>,
    external_root: Option<PathBuf>,
    data_root: Option<PathBuf>,
    demo: bool,
    wizard_cancel: Arc<AtomicBool>,
) {
    let can_write = !demo;
    let mut bundle = Bundle::new(external_root.as_deref()).unwrap_or_default();
    let mut journal = None;
    let send_snapshot = |tx: &Sender<WorkerEvent>, ctx: &egui::Context, root: Option<&PathBuf>| {
        let snap = inspector::collect_live_snapshot(root.map(PathBuf::as_path));
        if let Some(dir) = root.filter(|_| !demo) {
            let _ = tx.send(WorkerEvent::Startup(Arc::new(startup::scan(dir))));
        }
        let undo = root
            .filter(|dir| !demo && dir.join("nvidia-v5-pending.json").is_file())
            .map(|r| {
                nvidia::restore_plan(r)
                    .map(Box::new)
                    .map_err(|e| format!("{e:#}"))
            });
        let _ = tx.send(WorkerEvent::V5Undo(undo));
        let prof = root.and_then(|r| profile::load_profile(r));
        let _ = tx.send(WorkerEvent::Profile(prof));
        let (applied, total) = snap.total_registry_audited();
        worker_log(
            tx,
            ctx,
            LogLevel::Info,
            format!(
                "Снимок ПК обновлён ({}) · CPU: {} · GPU: {} · Реестр: {}/{} совпало",
                snap.collected_at,
                snap.cpu.name,
                snap.gpu_adapters.len(),
                applied,
                total
            ),
        );
        let _ = tx.send(WorkerEvent::Snapshot(Box::new(snap)));
        ctx.request_repaint();
    };

    while let Ok(cmd) = cmd_rx.recv() {
        let _ = evt_tx.send(WorkerEvent::Busy(true));
        ctx.request_repaint();

        if !cmd.read_only() {
            if !can_write || (cmd.elevated() && !host::is_admin()) {
                worker_toast(&evt_tx, &ctx, LogLevel::Warn, "Нет прав для записи");
                if matches!(cmd, WorkerCommand::RunWizard { .. }) {
                    let _ = evt_tx.send(WorkerEvent::WizardAborted);
                }
                let _ = evt_tx.send(WorkerEvent::Busy(false));
                ctx.request_repaint();
                continue;
            }
            if journal.is_none() {
                journal = data_root.as_deref().and_then(|d| Journal::create(d).ok());
                if journal.is_none() {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Error,
                        "Нельзя создать журнал. Запись отменена.",
                    );
                    if matches!(cmd, WorkerCommand::RunWizard { .. }) {
                        let _ = evt_tx.send(WorkerEvent::WizardAborted);
                    }
                    let _ = evt_tx.send(WorkerEvent::Busy(false));
                    ctx.request_repaint();
                    continue;
                }
            }
        }
        let export_first = match &cmd {
            WorkerCommand::SetPowerIdleDisable { scheme, .. }
            | WorkerCommand::WritePowerSetting { scheme, .. }
            | WorkerCommand::ApplyPowerBaseline(scheme)
            | WorkerCommand::DeletePowerScheme(scheme)
            | WorkerCommand::RenamePowerScheme { scheme, .. } => Some(*scheme),
            _ => None,
        };
        if let Some(scheme) = export_first {
            let path = journal
                .as_ref()
                .expect("journal required for writes")
                .directory
                .join(format!("before-{scheme}-{}.pow", Uuid::new_v4()));
            if let Err(e) = power_manager::export_scheme_pow(scheme, &path) {
                worker_toast(
                    &evt_tx,
                    &ctx,
                    LogLevel::Error,
                    format!("Экспорт .pow не подтверждён. Изменения отменены. {e:#}"),
                );
                let _ = evt_tx.send(WorkerEvent::Busy(false));
                ctx.request_repaint();
                continue;
            }
            worker_log(
                &evt_tx,
                &ctx,
                LogLevel::Info,
                format!("Копия схемы · {}", path.display()),
            );
        }
        let cmd = if let WorkerCommand::ApplyGpu {
            expected,
            title,
            ops,
        } = cmd
        {
            let present =
                gpu::discover_gpu_targets(&WindowsRegistry::new(), None, Some(expected.vendor))
                    .is_ok_and(|targets| targets.contains(&expected));
            if !present || ops.iter().any(|op| op.subkey != expected.class_subkey) {
                worker_toast(
                    &evt_tx,
                    &ctx,
                    LogLevel::Warn,
                    "Видеокарта или ветка драйвера изменилась. Обновите список (F5).",
                );
                let _ = evt_tx.send(WorkerEvent::Busy(false));
                ctx.request_repaint();
                continue;
            }
            WorkerCommand::ApplyOps { title, ops }
        } else {
            cmd
        };
        match cmd {
            WorkerCommand::ApplyGpu { .. } => unreachable!("GPU target validated above"),
            WorkerCommand::AcceptStartup(shown) => {
                if let Some(root) = data_root.as_ref().filter(|_| !demo) {
                    match startup::accept(root, &shown) {
                        Ok(()) => worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Success,
                            "Список автозагрузки сохранён. Параметры Windows не изменены.",
                        ),
                        Err(e) => worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Warn,
                            format!("Список не сохранён. Обновите данные (F5). {e:#}"),
                        ),
                    }
                    let _ = evt_tx.send(WorkerEvent::Startup(Arc::new(startup::scan(root))));
                }
            }
            WorkerCommand::Refresh => {
                send_snapshot(&evt_tx, &ctx, data_root.as_ref());
            }
            WorkerCommand::ApplyOps { title, ops } => {
                if !can_write {
                    let msg = "Режим только чтение: запустите Exovance от имени Администратора для записи в реестр.";
                    worker_log(&evt_tx, &ctx, LogLevel::Warn, msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Warn, msg);
                } else {
                    let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                    let mut store = WindowsRegistry::new();
                    let is_bt_batch = !ops.is_empty()
                        && ops.iter().all(|op| {
                            tweaks::BLUETOOTH_SERVICES.iter().any(|svc| {
                                op.subkey.eq_ignore_ascii_case(&format!(
                                    r"SYSTEM\CurrentControlSet\Services\{svc}"
                                ))
                            })
                        });
                    let effective_ops = if is_bt_batch {
                        tweaks::filter_existing_ops(&store, ops)
                    } else {
                        ops
                    };
                    match registry::apply_with_backup(
                        &mut store,
                        &title,
                        &effective_ops,
                        backup_dir,
                    ) {
                        Ok(report) => {
                            if let Some(log) = journal.as_mut() {
                                let _ = log.event(
                                    if report.failed > 0 { "warning" } else { "info" },
                                    "gui_registry_applied",
                                    &title,
                                    json!({
                                        "total": report.total,
                                        "created": report.created,
                                        "updated": report.updated,
                                        "deleted": report.deleted,
                                        "unchanged": report.unchanged,
                                        "verified": report.verified,
                                        "failed": report.failed,
                                        "backup": report.backup_path.as_ref().map(|p| p.display().to_string()),
                                    }),
                                );
                            }
                            let mut summary = format!(
                                "{title}: создано {}, обновлено {}, удалено {}, без изм. {}, подтверждено {}/{}, ошибок {}",
                                report.created,
                                report.updated,
                                report.deleted,
                                report.unchanged,
                                report.verified,
                                report.total,
                                report.failed
                            );
                            if let Some(ref undo) = report.recovery {
                                summary.push_str(&format!(" · {undo}"));
                            } else if report.created + report.updated + report.deleted > 0 {
                                summary.push_str(" · Для проверки перезагрузите ПК вручную.");
                            }
                            let level = if report.failed > 0 || !report.verify_mismatches.is_empty()
                            {
                                LogLevel::Warn
                            } else {
                                LogLevel::Success
                            };
                            worker_log(&evt_tx, &ctx, level, &summary);
                            log_failures(&evt_tx, &ctx, journal.as_mut(), &report);
                            worker_toast(&evt_tx, &ctx, level, summary);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка применения ({title}): {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::ApplyNetwork {
                expected_adapter,
                mode,
            } => {
                if !can_write {
                    let msg = "Запустите от имени Администратора для изменения сетевых ключей.";
                    worker_toast(&evt_tx, &ctx, LogLevel::Warn, msg);
                } else {
                    let mut store = WindowsRegistry::new();
                    let all = network::discover_wired_adapters(&store).unwrap_or_default();
                    let selected: Vec<_> = all
                        .into_iter()
                        .filter(|a| a == &expected_adapter && !a.is_usb_or_rndis)
                        .collect();
                    if selected.len() != 1 {
                        worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Warn,
                            "Сетевой адаптер изменился или недоступен. Обновите список (F5).",
                        );
                        let _ = evt_tx.send(WorkerEvent::Busy(false));
                        ctx.request_repaint();
                        continue;
                    }
                    let ops = network::build_network_ops(&selected, mode);
                    if ops.is_empty()
                        || !network::moderation_change_is_valid(&store, &selected, mode)
                    {
                        worker_toast(&evt_tx,&ctx,LogLevel::Warn,"Драйвер не подтвердил параметр или значение уже изменено. Проверьте снимок.");
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        let _ = evt_tx.send(WorkerEvent::Busy(false));
                        ctx.request_repaint();
                        continue;
                    }
                    let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                    match registry::apply_with_backup(&mut store, mode.title(), &ops, backup_dir) {
                        Ok(report) => {
                            log_failures(&evt_tx, &ctx, journal.as_mut(), &report);
                            let msg = format!(
                                "{}: создано {}, обновлено {}, удалено {}, подтверждено {}/{}, ошибок {}",
                                mode.title(),
                                report.created,
                                report.updated,
                                report.deleted,
                                report.verified,
                                report.total,
                                report.failed
                            );
                            let msg = if let Some(ref r) = report.recovery {
                                format!("{msg} · {r}")
                            } else {
                                format!("{msg} · Перезагрузите ПК вручную и нажмите F5.")
                            };
                            let lvl = if report.failed > 0 {
                                LogLevel::Warn
                            } else {
                                LogLevel::Success
                            };
                            worker_log(&evt_tx, &ctx, lvl, &msg);
                            if let Some(log) = journal.as_mut() {
                                let _=log.event(if report.failed>0 {"warning"}else{"info"},"gui_network_applied",&msg,json!({"mode":mode.title(),"total":report.total,"verified":report.verified,"failed":report.failed}));
                            }
                            worker_toast(&evt_tx, &ctx, lvl, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка сетевых настроек: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::ActivatePowerProfile(_) => unreachable!("confirmation required"),
            WorkerCommand::ConfirmedPower(choice, expected) => {
                if power::active(&mut power::WindowsPower).ok() != Some(expected) {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Активная схема изменилась. План отменён, выберите заново.",
                    );
                    send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                } else if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Запустите от имени Администратора для активации схемы питания.",
                    );
                } else if let Some(log) = journal.as_mut() {
                    let mut runner = power::WindowsPower;
                    let res: Result<String> = match choice {
                        PowerProfileChoice::ExovanceV2 => (|| {
                            let root = bundle.prepare(&log.directory)?.to_path_buf();
                            let src = power::source_file(&root, power::EXOVANCE.filename)?;
                            power::activate(&mut runner, &src, power::EXOVANCE, log)?;
                            Ok(format!(
                                "Схема {} активирована и подтверждена Windows.",
                                power::EXOVANCE.name
                            ))
                        })(),
                        PowerProfileChoice::Arsenza => (|| {
                            let root = bundle.prepare(&log.directory)?.to_path_buf();
                            let src = power::source_file(&root, power::ARSENZA.filename)?;
                            power::activate(&mut runner, &src, power::ARSENZA, log)?;
                            Ok(format!(
                                "Схема {} активирована и подтверждена Windows.",
                                power::ARSENZA.name
                            ))
                        })(),
                        PowerProfileChoice::FileBalanced | PowerProfileChoice::FileUltimate => {
                            (|| {
                                let profile = if matches!(choice, PowerProfileChoice::FileBalanced)
                                {
                                    power::IMPORT_BALANCED
                                } else {
                                    power::IMPORT_ULTIMATE
                                };
                                let root = bundle.prepare(&log.directory)?.to_path_buf();
                                let src = power::source_file(&root, profile.filename)?;
                                let before = power::active(&mut runner)?;
                                power::activate(&mut runner, &src, profile, log)?;
                                if before != profile.id {
                                    let _ = evt_tx
                                        .send(WorkerEvent::PowerUndo(Some((profile.id, before))));
                                }
                                Ok(format!(
                                    "Windows подтвердила активную схему {}",
                                    profile.name
                                ))
                            })()
                        }
                        PowerProfileChoice::LlcBalanced => (|| {
                            power::activate_llc_balanced(&mut runner, log)?;
                            Ok("Схема Balanced (LLC) активирована.".into())
                        })(),
                    };
                    match res {
                        Ok(msg) => {
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка активации схемы питания: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::SwitchPowerScheme(guid) => {
                if let Some(log) = journal.as_mut() {
                    let mut runner = power::WindowsPower;
                    let result = power::active(&mut runner).and_then(|before| {
                        power::switch_back(&mut runner, before, guid, log)?;
                        if before != guid {
                            let _ = evt_tx.send(WorkerEvent::PowerUndo(Some((guid, before))));
                        }
                        Ok(())
                    });
                    match result {
                        Ok(()) => worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Success,
                            format!("Подтверждена активная схема {guid}"),
                        ),
                        Err(e) => worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Error,
                            format!("Переключение схемы · {e:#}"),
                        ),
                    }
                    send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                }
            }
            WorkerCommand::ApplyPowerBaseline(guid) => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для исправления параметров схемы.",
                    );
                } else if let Some(log) = journal.as_mut() {
                    let mut pb = WinPowerBackend;
                    match power_manager::apply_esports_baseline(&mut pb, guid, log) {
                        Ok(updated) => {
                            let msg = format!(
                                "Эталон Exovance v2 применён: исправлено параметров {updated} (IDLEDISABLE=0 сохранён)."
                            );
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка применения эталона питания: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                    }
                }
            }
            WorkerCommand::SetPowerIdleDisable { scheme, value } => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для изменения IDLEDISABLE.",
                    );
                } else {
                    let mut pb = WinPowerBackend;
                    let res = power_manager::set_idle_policy(&mut pb, scheme, value);
                    match res {
                        Ok(()) => {
                            let msg =
                                format!("IDLEDISABLE установлен в {value} (AC/DC) и применён.");
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка IDLEDISABLE: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                    }
                }
            }
            WorkerCommand::ComparePowerSchemes {
                id_a,
                name_a,
                id_b,
                name_b,
            } => {
                let pb = WinPowerBackend;
                match power_manager::compare_schemes_diff(&pb, id_a, &name_a, id_b, &name_b) {
                    Ok(diff) => {
                        let _ = evt_tx.send(WorkerEvent::PowerDiff(diff));
                        worker_log(
                            &evt_tx,
                            &ctx,
                            LogLevel::Info,
                            format!("Сравнение схем питания готово: {name_a} vs {name_b}"),
                        );
                    }
                    Err(err) => {
                        let msg = format!("Ошибка сравнения схем: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::LoadPowerTree(scheme) => {
                let pb = WinPowerBackend;
                match power_manager::load_full_scheme_tree(&pb, scheme) {
                    Ok(subgroups) => {
                        let total_st: usize = subgroups.iter().map(|s| s.settings.len()).sum();
                        let _ = evt_tx.send(WorkerEvent::PowerTree { scheme, subgroups });
                        worker_log(
                            &evt_tx,
                            &ctx,
                            LogLevel::Info,
                            format!("Power Scheme Manager: загружено {total_st} параметров схемы {scheme}"),
                        );
                    }
                    Err(err) => {
                        let msg = format!("Ошибка чтения параметров схемы питания: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::WritePowerSetting {
                previous,
                scheme,
                subgroup,
                setting,
                name,
                ac,
                dc,
            } => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для изменения параметров схемы питания.",
                    );
                } else {
                    let mut pb = WinPowerBackend;
                    let is_active = pb.active_scheme().ok() == Some(scheme);
                    let mut res = (|| -> Result<()> {
                        if pb.read_value(scheme, subgroup, setting)? != previous {
                            bail!("Значение изменено извне. Перечитайте схему перед записью.");
                        }
                        pb.write_value(scheme, subgroup, setting, ac, dc)?;
                        let actual = pb.read_value(scheme, subgroup, setting)?;
                        if actual != (ac.or(previous.0), dc.or(previous.1)) {
                            bail!("Проверка записанного параметра не пройдена.");
                        }
                        Ok(())
                    })();
                    if res.is_ok() && is_active {
                        res = pb.set_active_scheme(scheme);
                    }
                    match res {
                        Ok(()) => {
                            let msg =
                                format!("Параметр «{name}» обновлён (AC={:?} · DC={:?}).", ac, dc);
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            if let Ok(subgroups) = power_manager::load_full_scheme_tree(&pb, scheme)
                            {
                                let _ = evt_tx.send(WorkerEvent::PowerTree { scheme, subgroups });
                            }
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка записи «{name}»: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::DuplicatePowerScheme(source) => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для клонирования схемы питания.",
                    );
                } else {
                    match power_manager::duplicate_scheme(source) {
                        Ok(new_id) => {
                            let msg = format!("Создана копия схемы питания: {new_id}");
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            let pb = WinPowerBackend;
                            if let Ok(subgroups) = power_manager::load_full_scheme_tree(&pb, new_id)
                            {
                                let _ = evt_tx.send(WorkerEvent::PowerTree {
                                    scheme: new_id,
                                    subgroups,
                                });
                            }
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка клонирования схемы: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::RenamePowerScheme { scheme, new_name } => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для переименования схемы.",
                    );
                } else {
                    match power_manager::rename_scheme(scheme, &new_name) {
                        Ok(()) => {
                            let msg = format!("Схема переименована в «{new_name}».");
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка переименования: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::DeletePowerScheme(scheme) => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для удаления схемы.",
                    );
                } else {
                    let pb = WinPowerBackend;
                    match power_manager::delete_scheme(&pb, scheme) {
                        Ok(()) => {
                            let msg = format!("Схема питания {scheme} удалена.");
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            if let Ok(active) = pb.active_scheme() {
                                if let Ok(subgroups) =
                                    power_manager::load_full_scheme_tree(&pb, active)
                                {
                                    let _ = evt_tx.send(WorkerEvent::PowerTree {
                                        scheme: active,
                                        subgroups,
                                    });
                                }
                            }
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка удаления схемы: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::ExportPowerScheme { scheme, name } => {
                let safe_name: String = name
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .take(40)
                    .collect();
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let dir = data_root
                    .clone()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("power-exports");
                let out_path = dir.join(format!("{safe_name}-{stamp}.pow"));
                match power_manager::export_scheme_pow(scheme, &out_path) {
                    Ok(saved) => {
                        let msg = format!("Схема экспортирована: {}", saved.display());
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                        let _ = host::open_folder(&dir);
                    }
                    Err(err) => {
                        let msg = format!("Ошибка экспорта .pow: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::ImportPowerScheme(path) => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для импорта .pow схемы.",
                    );
                } else {
                    match power_manager::import_scheme_pow(&path) {
                        Ok(new_id) => {
                            let msg = format!(
                                "Схема из {} импортирована (GUID: {new_id}).",
                                path.display()
                            );
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            let pb = WinPowerBackend;
                            if let Ok(subgroups) = power_manager::load_full_scheme_tree(&pb, new_id)
                            {
                                let _ = evt_tx.send(WorkerEvent::PowerTree {
                                    scheme: new_id,
                                    subgroups,
                                });
                            }
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка импорта .pow: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::UnhideAllPowerSettings => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для раскрытия скрытых параметров питания.",
                    );
                } else if let Some(log) = journal.as_mut() {
                    let mut store = WindowsRegistry::new();
                    let backup_dir = log.directory.clone();
                    match power_manager::unhide_all_power_settings(&mut store, &backup_dir, log) {
                        Ok(report) if report.failed > 0 => worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Warn,
                            registry::format_apply_summary(&report),
                        ),
                        Ok(report) => {
                            let msg = format!(
                                "Раскрыты скрытые параметры питания Windows: обновлено {}, без изменений {}, ошибок {} (JSON-бэкап создан).",
                                report.updated, report.unchanged, report.failed
                            );
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            let pb = WinPowerBackend;
                            if let Ok(active) = pb.active_scheme() {
                                if let Ok(subgroups) =
                                    power_manager::load_full_scheme_tree(&pb, active)
                                {
                                    let _ = evt_tx.send(WorkerEvent::PowerTree {
                                        scheme: active,
                                        subgroups,
                                    });
                                }
                            }
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка раскрытия скрытых параметров: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::SetPowerSettingVisibility {
                scheme,
                subgroup,
                setting,
                visible,
            } => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для изменения видимости параметра.",
                    );
                } else if let Some(log) = journal.as_mut() {
                    let mut store = WindowsRegistry::new();
                    match power_manager::set_setting_visibility(
                        &mut store,
                        subgroup,
                        setting,
                        visible,
                        Some(&log.directory),
                    ) {
                        Ok(report) if report.failed > 0 => worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Warn,
                            registry::format_apply_summary(&report),
                        ),
                        Ok(_) => {
                            let msg = if visible {
                                format!(
                                    "Параметр {setting} раскрыт в панели Windows (Attributes=2)."
                                )
                            } else {
                                format!("Параметр {setting} скрыт в панели Windows (Attributes=1).")
                            };
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            let pb = WinPowerBackend;
                            if let Ok(subgroups) = power_manager::load_full_scheme_tree(&pb, scheme)
                            {
                                let _ = evt_tx.send(WorkerEvent::PowerTree { scheme, subgroups });
                            }
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка изменения видимости: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::RestoreBackup(snapshot) => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для отката резервной копии.",
                    );
                } else {
                    let mut store = WindowsRegistry::new();
                    match registry::restore_snapshot(&mut store, snapshot) {
                        Ok(report) => {
                            let msg = format!(
                                "Откат '{}': восстановлено {}, удалено {}, пропущено {}, ошибок {}",
                                report.title,
                                report.restored,
                                report.deleted,
                                report.skipped,
                                report.failed
                            );
                            let lvl = if report.failed > 0 {
                                LogLevel::Warn
                            } else {
                                LogLevel::Success
                            };
                            worker_log(&evt_tx, &ctx, lvl, &msg);
                            for err in &report.errors {
                                worker_log(&evt_tx, &ctx, LogLevel::Error, format!("  ERR: {err}"));
                            }
                            worker_toast(&evt_tx, &ctx, lvl, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка отката: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::ApplyMaxRefreshRate(d) => {
                let res = match journal.as_mut() {
                    Some(log) => launchers::apply_highest_refresh_rate(log, &d),
                    None => bail_read_only(),
                };
                match res {
                    Ok(summary) => {
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &summary);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, summary);
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                    }
                    Err(err) => {
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        let msg = format!("Ошибка частоты экрана: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::LaunchTool(id) => match launchers::launch_tool_by_id(&id) {
                Ok(msg) => {
                    worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                }
                Err(err) => {
                    let msg = format!("Ошибка запуска утилиты: {err:#}");
                    worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                }
            },
            WorkerCommand::ClearStaleNvidiaBackup => {
                let res = data_root
                    .as_deref()
                    .ok_or_else(|| anyhow::anyhow!("Папка копий недоступна"))
                    .and_then(nvidia::clear_stale_backup);
                let (level, text) = match res {
                    Ok(()) => (
                        LogLevel::Success,
                        "Устаревшая копия NVIDIA V5 очищена. Профиль V5 снова доступен.".to_owned(),
                    ),
                    Err(e) => (LogLevel::Error, format!("NVIDIA · {e:#}")),
                };
                worker_log(&evt_tx, &ctx, level, &text);
                worker_toast(&evt_tx, &ctx, level, text);
                send_snapshot(&evt_tx, &ctx, data_root.as_ref());
            }
            WorkerCommand::V5(expected, undo) => {
                let result = data_root
                    .as_deref()
                    .ok_or_else(|| anyhow::anyhow!("Папка копий недоступна"))
                    .and_then(|d| {
                        if undo {
                            nvidia::restore_v5(&expected, d)
                        } else {
                            nvidia::apply_v5(&expected, d)
                        }
                    });
                let (level, text) = match result {
                    Ok(m) => (LogLevel::Success, m),
                    Err(e) => (LogLevel::Error, format!("NVIDIA · {e:#}")),
                };
                worker_log(&evt_tx, &ctx, level, &text);
                worker_toast(&evt_tx, &ctx, level, text);
                send_snapshot(&evt_tx, &ctx, data_root.as_ref());
            }
            WorkerCommand::PowerBack(id, before) => {
                if let Some(log) = journal.as_mut() {
                    match power::switch_back(&mut power::WindowsPower, id, before, log) {
                        Ok(()) => {
                            let _ = evt_tx.send(WorkerEvent::PowerUndo(None));
                            worker_toast(
                                &evt_tx,
                                &ctx,
                                LogLevel::Success,
                                "Предыдущая схема питания восстановлена",
                            );
                        }
                        Err(e) => worker_toast(&evt_tx, &ctx, LogLevel::Error, format!("{e:#}")),
                    }
                    send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                }
            }
            WorkerCommand::ExportDiagnostics => {
                let mut runner = power::WindowsPower;
                let report = diagnostics::collect(&bundle, &mut runner);
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let base_dir = data_root
                    .clone()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("diagnostics");
                let _ = std::fs::create_dir_all(&base_dir);
                let out_path = base_dir.join(format!("exovance-diagnostics-{stamp}.json"));
                match serde_json::to_string_pretty(&report)
                    .map_err(Into::into)
                    .and_then(|txt| diagnostics::save_new(&out_path, &txt))
                {
                    Ok(()) => {
                        let msg = format!("Отчёт сохранён: {}", out_path.display());
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                        let _ = host::open_folder(&base_dir);
                    }
                    Err(err) => {
                        let msg = format!("Ошибка экспорта отчёта: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::SaveProfile => {
                let Some(root) = data_root.as_ref() else {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Error,
                        "Не удалось определить папку данных Exovance для сохранения профиля.",
                    );
                    let _ = evt_tx.send(WorkerEvent::Busy(false));
                    ctx.request_repaint();
                    continue;
                };
                let snap = inspector::collect_live_snapshot(Some(root.as_path()));
                let prof = profile::capture_profile_from_snapshot(&snap);
                match profile::save_profile(root, &prof) {
                    Ok(path) => {
                        let msg = format!(
                            "Профиль ПК сохранён ({}): GPU {}, NIC {}, модулей {}. Повторная проверка при запуске и по F5.",
                            path.display(),
                            prof.gpus.len(),
                            prof.nics.len(),
                            prof.categories.len()
                        );
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                        let _ = evt_tx.send(WorkerEvent::Profile(Some(prof)));
                        let _ = evt_tx.send(WorkerEvent::Snapshot(Box::new(snap)));
                    }
                    Err(err) => {
                        let msg = format!("Ошибка сохранения профиля: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::DeleteProfile => {
                if let Some(root) = data_root.as_ref() {
                    match profile::delete_profile(root) {
                        Ok(()) => {
                            let msg = "Сохранённый профиль ПК удалён.".to_string();
                            worker_log(&evt_tx, &ctx, LogLevel::Info, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Info, msg);
                            let _ = evt_tx.send(WorkerEvent::Profile(None));
                        }
                        Err(err) => {
                            let msg = format!("Ошибка удаления профиля: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                }
            }
            WorkerCommand::AcceptCurrentFingerprints => {
                if let Some(root) = data_root.as_ref() {
                    if let Some(mut prof) = profile::load_profile(root) {
                        let snap = inspector::collect_live_snapshot(Some(root.as_path()));
                        profile::refresh_profile_fingerprints(&mut prof, &snap);
                        match profile::save_profile(root, &prof) {
                            Ok(_) => {
                                let msg =
                                    "Слепки версий драйверов и Windows обновлены без записи в реестр.".to_string();
                                worker_log(&evt_tx, &ctx, LogLevel::Info, &msg);
                                worker_toast(&evt_tx, &ctx, LogLevel::Info, msg);
                                let _ = evt_tx.send(WorkerEvent::Profile(Some(prof)));
                                let _ = evt_tx.send(WorkerEvent::Snapshot(Box::new(snap)));
                            }
                            Err(err) => {
                                let msg = format!("Ошибка обновления слепка: {err:#}");
                                worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                                worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                            }
                        }
                    }
                }
            }
            WorkerCommand::ResyncProfile(expected) => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Запустите от имени Администратора для восстановления профиля в реестр.",
                    );
                } else if let (Some(root), Some(log)) = (data_root.as_ref(), journal.as_mut()) {
                    let Some(mut prof) = profile::load_profile(root) else {
                        worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Warn,
                            "Сохранённый профиль не найден.",
                        );
                        let _ = evt_tx.send(WorkerEvent::Busy(false));
                        ctx.request_repaint();
                        continue;
                    };
                    let snap = inspector::collect_live_snapshot(Some(root.as_path()));
                    let plan = profile::build_resync_plan(&prof, &snap);
                    if prof != expected.0 || plan != expected.1 {
                        worker_toast(
                            &evt_tx,
                            &ctx,
                            LogLevel::Warn,
                            "План изменился после предпросмотра. Проверьте обновлённый список.",
                        );
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        let _ = evt_tx.send(WorkerEvent::Busy(false));
                        ctx.request_repaint();
                        continue;
                    }
                    let mut notes: Vec<String> = Vec::new();
                    let mut had_error = false;

                    if !plan.ops.is_empty() {
                        let mut store = WindowsRegistry::new();
                        match registry::apply_with_backup(
                            &mut store,
                            "Exovance Profile Watchdog Resync",
                            &plan.ops,
                            Some(&log.directory),
                        ) {
                            Ok(report) => {
                                if report.failed > 0 || !report.verify_mismatches.is_empty() {
                                    had_error = true;
                                }
                                notes.push(format!(
                                    "реестр: +{} / ~{} / проверено {}/{} (ошибок {})",
                                    report.created,
                                    report.updated,
                                    report.verified,
                                    report.total,
                                    report.failed
                                ));
                                log_failures(&evt_tx, &ctx, Some(log), &report);
                            }
                            Err(err) => {
                                had_error = true;
                                worker_log(
                                    &evt_tx,
                                    &ctx,
                                    LogLevel::Error,
                                    format!("Ошибка восстановления реестра: {err:#}"),
                                );
                            }
                        }
                    }
                    if let Some(guid) = plan.restore_power_scheme.filter(|_| !had_error) {
                        let mut pb = WinPowerBackend;
                        match pb.set_active_scheme(guid) {
                            Ok(()) => notes.push(format!("схема питания {guid}")),
                            Err(err) => {
                                had_error = true;
                                worker_log(
                                    &evt_tx,
                                    &ctx,
                                    LogLevel::Error,
                                    format!("Не удалось вернуть схему питания: {err:#}"),
                                );
                            }
                        }
                    }

                    let snap_after = inspector::collect_live_snapshot(Some(root.as_path()));
                    let remaining = profile::evaluate_drift(&prof, &snap_after);
                    if remaining.needs_reapply() {
                        had_error = true;
                        notes.push("после повторной проверки остались отличия".into());
                    }
                    if !remaining.unresolved_devices.is_empty() {
                        had_error = true;
                        notes.push("не удалось однозначно определить устройство".into());
                    }
                    if !had_error {
                        let mut updated = prof.clone();
                        profile::refresh_profile_fingerprints(&mut updated, &snap_after);
                        match profile::save_profile(root, &updated) {
                            Ok(_) => prof = updated,
                            Err(err) => {
                                had_error = true;
                                notes.push(err.to_string());
                            }
                        }
                    }
                    let msg = if had_error {
                        format!(
                            "Профиль восстановлен не полностью. Проверьте журнал. {}",
                            notes.join(" · ")
                        )
                    } else if notes.is_empty() {
                        "Профиль уже синхронизирован — слепки версий драйверов обновлены.".into()
                    } else {
                        format!(
                            "Профиль восстановлен в актуальные ветки ({}).",
                            notes.join(" · ")
                        )
                    };
                    let lvl = if had_error {
                        LogLevel::Warn
                    } else {
                        LogLevel::Success
                    };
                    worker_log(&evt_tx, &ctx, lvl, &msg);
                    worker_toast(&evt_tx, &ctx, lvl, msg);
                    let _ = evt_tx.send(WorkerEvent::Profile(Some(prof)));
                    let _ = evt_tx.send(WorkerEvent::Snapshot(Box::new(snap_after)));
                }
            }
            WorkerCommand::SetNvVibrance(pct) => match nvidia::set_vibrance(pct) {
                Ok(msg) => {
                    worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                    send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                }
                Err(err) => {
                    let msg = format!("NVIDIA Vibrance: {err:#}");
                    worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                }
            },
            WorkerCommand::SetNvScaling(mode) => match nvidia::set_scaling(mode) {
                Ok(msg) => {
                    worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                    send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                }
                Err(err) => {
                    let msg = format!("NVIDIA Масштабирование: {err:#}");
                    worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                }
            },
            WorkerCommand::ApplyNvDrs { label, updates } => {
                match nvidia::apply_drs_updates(&label, &updates) {
                    Ok(msg) => {
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                    }
                    Err(err) => {
                        let msg = format!("NVIDIA DRS ({label}): {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::ScanClean(kind) => {
                let plan = match kind {
                    cleaner::CleanKind::ShaderCache => cleaner::scan_shader_caches(),
                    cleaner::CleanKind::SafeDiskCleanup => cleaner::scan_disk_cleanup(),
                };
                worker_log(
                    &evt_tx,
                    &ctx,
                    LogLevel::Info,
                    format!(
                        "Сканирование очистки: {} файлов ({})",
                        plan.total_files,
                        cleaner::format_bytes(plan.total_bytes)
                    ),
                );
                let _ = evt_tx.send(WorkerEvent::CleanPlanReady(kind, plan));
            }
            WorkerCommand::ExecuteClean(_, plan) => {
                let out = cleaner::execute_plan(&plan);
                let msg = out.summary(true);
                let lvl = if !out.errors.is_empty()
                    || out.access_denied > 0
                    || (out.deleted_files == 0 && out.locked_files > 0)
                {
                    LogLevel::Warn
                } else {
                    LogLevel::Success
                };
                worker_log(&evt_tx, &ctx, lvl, &msg);
                for err in &out.errors {
                    worker_log(&evt_tx, &ctx, LogLevel::Error, format!("  ERR: {err}"));
                }
                worker_toast(&evt_tx, &ctx, lvl, msg);
                send_snapshot(&evt_tx, &ctx, data_root.as_ref());
            }
            WorkerCommand::SetAcPowerOverlay(best_perf) => {
                match crate::health::set_ac_power_overlay(best_perf) {
                    Ok(msg) => {
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                    }
                    Err(err) => {
                        let msg = format!("AC Overlay: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::SetMemoryCompression(enable) => {
                match crate::health::set_memory_compression(enable) {
                    Ok(msg) => {
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                    }
                    Err(err) => {
                        let msg = format!("Сжатие памяти: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::SetTimezone(tz) => match crate::health::set_timezone(&tz) {
                Ok(msg) => {
                    worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                    send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                }
                Err(err) => {
                    let msg = format!("Часовой пояс: {err:#}");
                    worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                    worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                }
            },
            WorkerCommand::RunWizard {
                steps,
                is_laptop,
                expected_nvidia,
                expected_power_guid,
                ..
            } => {
                use wizard::{WizardStepId, WizardStepStatus};
                let mut done_cnt = 0usize;
                let mut skip_cnt = 0usize;
                let mut fail_cnt = 0usize;

                for step_id in steps {
                    if wizard_cancel.load(Ordering::Relaxed) {
                        let _ = evt_tx.send(WorkerEvent::WizardUpdate {
                            id: step_id,
                            status: WizardStepStatus::Skipped {
                                reason: "Остановлено пользователем".into(),
                            },
                        });
                        skip_cnt += 1;
                        ctx.request_repaint();
                        continue;
                    }
                    let _ = evt_tx.send(WorkerEvent::WizardUpdate {
                        id: step_id,
                        status: WizardStepStatus::Running,
                    });
                    ctx.request_repaint();

                    let status = match step_id {
                        WizardStepId::PowerPlan => {
                            if let Some(log) = journal.as_mut() {
                                let mut runner = power::WindowsPower;
                                let profile = if is_laptop {
                                    power::IMPORT_BALANCED
                                } else {
                                    power::EXOVANCE
                                };
                                let cur = match power::active(&mut runner) {
                                    Ok(id) => id,
                                    Err(err) => {
                                        let status = WizardStepStatus::Failed {
                                            error: format!("Не удалось определить активную схему питания: {err:#}"),
                                        };
                                        fail_cnt += 1;
                                        worker_log(
                                            &evt_tx,
                                            &ctx,
                                            LogLevel::Error,
                                            format!("Мастер (ошибка): {err:#}"),
                                        );
                                        let _ = evt_tx.send(WorkerEvent::WizardUpdate {
                                            id: step_id,
                                            status,
                                        });
                                        ctx.request_repaint();
                                        continue;
                                    }
                                };
                                if cur == profile.id {
                                    WizardStepStatus::Skipped {
                                        reason: format!("Схема {} уже активна", profile.name),
                                    }
                                } else if expected_power_guid.is_some()
                                    && Some(cur) != expected_power_guid
                                {
                                    WizardStepStatus::Skipped {
                                        reason: "Схема изменилась до запуска шага — пропущено для безопасности".into(),
                                    }
                                } else {
                                    let res = (|| -> Result<String> {
                                        let root = bundle.prepare(&log.directory)?.to_path_buf();
                                        let src = power::source_file(&root, profile.filename)?;
                                        let before = cur;
                                        power::activate(&mut runner, &src, profile, log)?;
                                        if before != profile.id {
                                            let _ = evt_tx.send(WorkerEvent::PowerUndo(Some((
                                                profile.id, before,
                                            ))));
                                        }
                                        Ok(format!(
                                            "Активирована схема {} (создана .pow-копия прежней схемы)",
                                            profile.name
                                        ))
                                    })();
                                    match res {
                                        Ok(detail) => WizardStepStatus::Done { detail },
                                        Err(err) => WizardStepStatus::Failed {
                                            error: format!("{err:#}"),
                                        },
                                    }
                                }
                            } else {
                                WizardStepStatus::Failed {
                                    error: "Журнал недоступен".into(),
                                }
                            }
                        }
                        WizardStepId::GamingScheduler => {
                            let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                            let mut store = WindowsRegistry::new();
                            let ops = wizard::gaming_scheduler_ops();
                            match registry::apply_with_backup(
                                &mut store,
                                "Wizard · Gaming Scheduler & Mouse",
                                &ops,
                                backup_dir,
                            ) {
                                Ok(rep) if rep.failed == 0 && rep.verify_mismatches.is_empty() => {
                                    if rep.created + rep.updated + rep.deleted == 0 {
                                        WizardStepStatus::Skipped {
                                            reason: "Все 7 параметров уже соответствуют".into(),
                                        }
                                    } else {
                                        WizardStepStatus::Done {
                                            detail: format!(
                                                "Подтверждено {}/{} (JSON-бэкап сохранён)",
                                                rep.verified, rep.total
                                            ),
                                        }
                                    }
                                }
                                Ok(rep) => WizardStepStatus::Failed {
                                    error: format!(
                                        "Ошибок: {}, не подтверждено: {}",
                                        rep.failed,
                                        rep.verify_mismatches.len()
                                    ),
                                },
                                Err(err) => WizardStepStatus::Failed {
                                    error: format!("{err:#}"),
                                },
                            }
                        }
                        WizardStepId::GameBarOff => {
                            let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                            let mut store = WindowsRegistry::new();
                            let ops = tweaks::game_bar_disable_ops();
                            match registry::apply_with_backup(
                                &mut store,
                                "Wizard · Disable Game Bar",
                                &ops,
                                backup_dir,
                            ) {
                                Ok(rep) if rep.failed == 0 && rep.verify_mismatches.is_empty() => {
                                    if rep.created + rep.updated + rep.deleted == 0 {
                                        WizardStepStatus::Skipped {
                                            reason: "Game Bar / DVR уже отключён".into(),
                                        }
                                    } else {
                                        WizardStepStatus::Done {
                                            detail: format!(
                                                "Отключено и подтверждено {}/{}",
                                                rep.verified, rep.total
                                            ),
                                        }
                                    }
                                }
                                Ok(rep) => WizardStepStatus::Failed {
                                    error: format!("Ошибок: {}", rep.failed),
                                },
                                Err(err) => WizardStepStatus::Failed {
                                    error: format!("{err:#}"),
                                },
                            }
                        }
                        WizardStepId::NvidiaV5 => {
                            match (expected_nvidia.as_deref(), data_root.as_deref()) {
                                (Some(plan), Some(dir)) => match nvidia::apply_v5(plan, dir) {
                                    Ok(detail) => WizardStepStatus::Done { detail },
                                    Err(err) => WizardStepStatus::Failed {
                                        error: format!("{err:#}"),
                                    },
                                },
                                _ => WizardStepStatus::Skipped {
                                    reason: "План NVIDIA V5 недоступен на этом ПК".into(),
                                },
                            }
                        }
                        WizardStepId::NetworkPowerSaving => {
                            let mut store = WindowsRegistry::new();
                            let wired: Vec<_> = network::discover_wired_adapters(&store)
                                .unwrap_or_default()
                                .into_iter()
                                .filter(|a| !a.is_usb_or_rndis)
                                .collect();
                            if wired.is_empty() {
                                WizardStepStatus::Skipped {
                                    reason: "Проводные Ethernet-адаптеры не найдены".into(),
                                }
                            } else {
                                let ops =
                                    network::build_network_ops(&wired, NetworkMode::PowersavingOff);
                                let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                                match registry::apply_with_backup(
                                    &mut store,
                                    "Wizard · Ethernet Power Saving Off",
                                    &ops,
                                    backup_dir,
                                ) {
                                    Ok(rep)
                                        if rep.failed == 0 && rep.verify_mismatches.is_empty() =>
                                    {
                                        if rep.created + rep.updated + rep.deleted == 0 {
                                            WizardStepStatus::Skipped {
                                                reason: "Энергосбережение сети уже отключено"
                                                    .into(),
                                            }
                                        } else {
                                            WizardStepStatus::Done {
                                                detail: format!(
                                                    "Обновлено {}, подтверждено {}/{} (JSON-бэкап сохранён)",
                                                    rep.created + rep.updated,
                                                    rep.verified,
                                                    rep.total
                                                ),
                                            }
                                        }
                                    }
                                    Ok(rep) => {
                                        log_failures(&evt_tx, &ctx, journal.as_mut(), &rep);
                                        WizardStepStatus::Failed {
                                            error: format!(
                                                "Ошибок сети: {}, не подтверждено: {}",
                                                rep.failed,
                                                rep.verify_mismatches.len()
                                            ),
                                        }
                                    }
                                    Err(err) => WizardStepStatus::Failed {
                                        error: format!("{err:#}"),
                                    },
                                }
                            }
                        }
                        WizardStepId::MmcssTuned => {
                            let mut ops = tweaks::mmcss_enable_ops();
                            ops.extend(tweaks::mmcss_optimize_ops());
                            let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                            let mut store = WindowsRegistry::new();
                            match registry::apply_with_backup(
                                &mut store,
                                "Wizard · MMCSS Tuned",
                                &ops,
                                backup_dir,
                            ) {
                                Ok(rep) if rep.failed == 0 && rep.verify_mismatches.is_empty() => {
                                    if rep.created + rep.updated + rep.deleted == 0 {
                                        WizardStepStatus::Skipped {
                                            reason: "Профиль MMCSS Tuned уже применён".into(),
                                        }
                                    } else {
                                        WizardStepStatus::Done {
                                            detail: format!(
                                                "MMCSS подтверждён {}/{} (JSON-бэкап сохранён)",
                                                rep.verified, rep.total
                                            ),
                                        }
                                    }
                                }
                                Ok(rep) => {
                                    log_failures(&evt_tx, &ctx, journal.as_mut(), &rep);
                                    WizardStepStatus::Failed {
                                        error: format!(
                                            "Ошибок MMCSS: {}, не подтверждено: {}",
                                            rep.failed,
                                            rep.verify_mismatches.len()
                                        ),
                                    }
                                }
                                Err(err) => WizardStepStatus::Failed {
                                    error: format!("{err:#}"),
                                },
                            }
                        }
                        WizardStepId::WuExcludeDrivers => {
                            let ops = tweaks::wu_drivers_exclude_ops();
                            let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                            let mut store = WindowsRegistry::new();
                            match registry::apply_with_backup(
                                &mut store,
                                "Wizard · Exclude WU Drivers",
                                &ops,
                                backup_dir,
                            ) {
                                Ok(rep) if rep.failed == 0 && rep.verify_mismatches.is_empty() => {
                                    if rep.created + rep.updated + rep.deleted == 0 {
                                        WizardStepStatus::Skipped {
                                            reason: "Защита драйверов от WU уже активна".into(),
                                        }
                                    } else {
                                        WizardStepStatus::Done {
                                            detail: format!(
                                                "Подтверждено {}/{} (защита драйверов активна)",
                                                rep.verified, rep.total
                                            ),
                                        }
                                    }
                                }
                                Ok(rep) => {
                                    log_failures(&evt_tx, &ctx, journal.as_mut(), &rep);
                                    WizardStepStatus::Failed {
                                        error: format!(
                                            "Ошибок: {}, не подтверждено: {}",
                                            rep.failed,
                                            rep.verify_mismatches.len()
                                        ),
                                    }
                                }
                                Err(err) => WizardStepStatus::Failed {
                                    error: format!("{err:#}"),
                                },
                            }
                        }
                        WizardStepId::SaveProfile => match data_root.as_ref() {
                            Some(root) => {
                                let snap = inspector::collect_live_snapshot(Some(root.as_path()));
                                let prof = profile::capture_profile_from_snapshot(&snap);
                                match profile::save_profile(root, &prof) {
                                    Ok(_) => {
                                        let _ = evt_tx.send(WorkerEvent::Profile(Some(prof)));
                                        WizardStepStatus::Done {
                                            detail: "Профиль ПК (Watchdog) сохранён".into(),
                                        }
                                    }
                                    Err(err) => WizardStepStatus::Failed {
                                        error: format!("{err:#}"),
                                    },
                                }
                            }
                            None => WizardStepStatus::Skipped {
                                reason: "Папка профиля недоступна".into(),
                            },
                        },
                    };

                    match &status {
                        WizardStepStatus::Done { detail } => {
                            done_cnt += 1;
                            worker_log(
                                &evt_tx,
                                &ctx,
                                LogLevel::Success,
                                format!("Мастер: {detail}"),
                            );
                        }
                        WizardStepStatus::Skipped { reason } => {
                            skip_cnt += 1;
                            worker_log(
                                &evt_tx,
                                &ctx,
                                LogLevel::Info,
                                format!("Мастер (пропуск): {reason}"),
                            );
                        }
                        WizardStepStatus::Failed { error } => {
                            fail_cnt += 1;
                            worker_log(
                                &evt_tx,
                                &ctx,
                                LogLevel::Error,
                                format!("Мастер (ошибка): {error}"),
                            );
                        }
                        _ => {}
                    }
                    let _ = evt_tx.send(WorkerEvent::WizardUpdate {
                        id: step_id,
                        status,
                    });
                    ctx.request_repaint();
                }

                let summary = format!(
                    "Мастер настройки завершён (100%): выполнено {done_cnt}, пропущено {skip_cnt}, ошибок {fail_cnt}."
                );
                worker_toast(
                    &evt_tx,
                    &ctx,
                    if fail_cnt > 0 {
                        LogLevel::Warn
                    } else {
                        LogLevel::Success
                    },
                    summary,
                );
                let _ = evt_tx.send(WorkerEvent::WizardFinished);
                send_snapshot(&evt_tx, &ctx, data_root.as_ref());
            }
        }

        let _ = evt_tx.send(WorkerEvent::Busy(false));
        ctx.request_repaint();
    }
}

fn bail_read_only() -> Result<String> {
    bail!("Доступно только с правами Администратора (запустите Exovance от имени Администратора).")
}

impl eframe::App for ExovanceGuiApp {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        self.review_input(raw);
    }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events();
        self.review_frame(ctx);
        if self.confirmation.is_none() {
            for (key, tab) in [
                egui::Key::Num1,
                egui::Key::Num2,
                egui::Key::Num3,
                egui::Key::Num4,
                egui::Key::Num5,
                egui::Key::Num6,
                egui::Key::Num7,
            ]
            .into_iter()
            .zip(SECTIONS)
            {
                if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, key)) {
                    self.tab = tab;
                }
            }
            if self.tab == NavTab::Hardware
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::P))
            {
                self.send(WorkerCommand::ActivatePowerProfile(
                    PowerProfileChoice::FileBalanced,
                ));
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::F5)) && !self.busy {
            self.send(WorkerCommand::Refresh);
        }

        if let Some((title, cmd)) = &self.confirmation {
            let mut accept = false;
            let mut cancel = false;
            let dialog = egui::Modal::new("confirm_change".into()).show(ctx, |ui| {
                ui.set_width(440.);
                ui.heading(self.t("Подтвердите изменения", "Confirm changes"));
                ui.label(RichText::new(title).color(ACCENT_LAVENDER));
                let warning = self.confirmation_warning(cmd);
                ui.label(warning);
                self.plan_details(ui, cmd);
                if let WorkerCommand::ResyncProfile(expected) = cmd {
                    let plan = &expected.1;
                    ScrollArea::vertical()
                        .max_height((ctx.screen_rect().height() * 0.43).min(335.))
                        .show(ui, |ui| {
                            for note in &plan.summary_items {
                                ui.label(note);
                            }
                            if let Some(id) = plan.restore_power_scheme {
                                ui.monospace(id.to_string());
                            }
                            for op in &plan.ops {
                                let target = match &op.action {
                                    registry::RegAction::Set { value, .. } => value.display_short(),
                                    registry::RegAction::DeleteValue => {
                                        self.t("удалить", "delete").into()
                                    }
                                };
                                ui.label(
                                    RichText::new(format!("{}  →  {}", op.name, target))
                                        .color(ACCENT_LAVENDER),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        r"{}\{}",
                                        op.hive.as_prefix(),
                                        op.subkey
                                    ))
                                    .size(11.5)
                                    .color(TEXT_SECONDARY),
                                );
                            }
                        });
                }
                ui.horizontal(|ui| {
                    cancel = ui.button(self.t("Отмена", "Cancel")).clicked();
                    accept = ui
                        .add_enabled(
                            !self.demo,
                            egui::Button::new(
                                RichText::new(self.t("Подтвердить", "Confirm"))
                                    .color(ACCENT_LAVENDER),
                            ),
                        )
                        .clicked();
                });
            });
            if cancel || dialog.should_close() || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.confirmation = None;
            } else if accept {
                if let Some((_, cmd)) = self.confirmation.take() {
                    self.dispatch(cmd);
                }
            }
        }

        if self.console_open {
            egui::TopBottomPanel::bottom("exovance_console_bar")
                .frame(
                    Frame::new()
                        .fill(BG_SIDEBAR)
                        .inner_margin(Margin::symmetric(16, 7))
                        .stroke(Stroke::new(1.0_f32, BORDER)),
                )
                .show(ctx, |ui| {
                    self.render_bottom_console(ui);
                });
        }
        // Left Vertical Navigation Sidebar
        egui::SidePanel::left("exovance_sidebar")
            .resizable(false)
            .exact_width(if ctx.screen_rect().width() < 920. {
                176.
            } else {
                220.
            })
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .inner_margin(Margin::symmetric(10, 11)),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt("navigation")
                    .show(ui, |ui| self.render_sidebar(ui));
            });

        // Main Content Canvas
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin {
                left: 10,
                right: 24,
                top: 8,
                bottom: 13,
            }))
            .show(ctx, |ui| {
                ambience(ui, ui.max_rect(), false);
                ui.ctx().data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("studio_tint"),
                        [
                            Color32::from_rgb(0, 83, 255),
                            Color32::GRAY,
                            Color32::LIGHT_BLUE,
                        ][self.theme],
                    )
                });
                self.title_bar(ui);
                ui.spacing_mut().item_spacing.y = 6.;
                ui.add_space(6.);
                if let Some((lvl, ref msg)) = self.toast.clone() {
                    ScrollArea::vertical()
                        .id_salt("studio_status")
                        .max_height(105.)
                        .show(ui, |ui| self.render_toast(ui, lvl, msg));
                }
                if !SECTIONS.contains(&self.tab) {
                    ui.horizontal(|ui| {
                        if ui.button(self.t("← Назад", "← Back")).clicked() {
                            self.tab = self.return_tab;
                        }
                    });
                    ui.add_space(4.);
                }
                ScrollArea::vertical()
                    .id_salt(("main_scroll", self.tab as usize))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.snapshot.is_none() {
                            card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        RichText::new(self.t(
                                            "Сканирование железа и живого реестра Windows...",
                                            "Scanning PC hardware and live Windows Registry...",
                                        ))
                                        .size(15.0)
                                        .color(ACCENT_LAVENDER),
                                    );
                                });
                            });
                            return;
                        }

                        match self.tab {
                            NavTab::Hardware => self.hardware(ui),
                            NavTab::Games => self.games(ui),
                            NavTab::Look => self.look(ui),
                            NavTab::Dashboard => self.home(ui),
                            NavTab::Details => self.render_dashboard(ui),
                            NavTab::GpuStudio => self.render_gpu_studio(ui),
                            NavTab::WindowsKernel => self.render_windows_kernel(ui),
                            NavTab::Power => self.render_power(ui),
                            NavTab::Network => self.render_network(ui),
                            NavTab::Services => self.render_services(ui),
                            NavTab::System => self.system_page(ui),
                            NavTab::Maintenance => self.maintenance(ui),
                            NavTab::Experiments => self.experiments(ui),
                            NavTab::Recovery => self.render_recovery(ui),
                            NavTab::Wizard => self.wizard_page(ui),
                        }
                    });
            });
        self.review_end(ctx);
    }
}
impl ExovanceGuiApp {
    fn title_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (r, drag) = ui.allocate_exact_size(
                egui::vec2(ui.available_width() - 96., 31.),
                Sense::click_and_drag(),
            );
            if drag.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                let max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
            }
            if self.busy {
                ui.painter().text(
                    r.left_center(),
                    egui::Align2::LEFT_CENTER,
                    "Идёт проверка…",
                    FontId::proportional(13.),
                    TEXT_SECONDARY,
                );
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(150));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (txt, cmd) in [
                    ("×", egui::ViewportCommand::Close),
                    ("−", egui::ViewportCommand::Minimized(true)),
                ] {
                    if ui
                        .add_sized(
                            [32., 31.],
                            egui::Button::new(RichText::new(txt).size(18.))
                                .corner_radius(16.)
                                .fill(Color32::from_black_alpha(95))
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        ui.ctx().send_viewport_cmd(cmd);
                    }
                }
            });
        });
    }
    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        let height = ui.available_height();
        let top = ui.cursor().top();
        ui.spacing_mut().item_spacing.y = 2.;
        ambience(ui, ui.max_rect(), true);
        ui.add_space(9.);
        ui.horizontal(|ui| {
            ui.add_space(8.);
            ui.label(
                RichText::new("Exovance Studio")
                    .size(12.)
                    .color(TEXT_SECONDARY),
            );
        });
        ui.add_space(9.);
        ui.horizontal(|ui| {
            ui.add_space(7.);
            draw_exovance_emblem(ui, 42.);
        });
        ui.add_space(12.);
        for (tab, ru, en) in [
            (NavTab::Dashboard, "Главная", "Home"),
            (NavTab::Hardware, "Железо", "Hardware"),
            (NavTab::Games, "Игры", "Games"),
            (NavTab::System, "Windows", "Windows"),
            (NavTab::Maintenance, "Обслуживание", "Maintenance"),
            (NavTab::Look, "Вид и время", "Look & time"),
            (NavTab::Experiments, "Эксперименты", "Experiments"),
        ] {
            let color = TEXT_PRIMARY;
            let active =
                self.tab == tab || (!SECTIONS.contains(&self.tab) && self.return_tab == tab);
            let label = self.t(ru, en);
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, active, label)
            });
            let fade = ui
                .ctx()
                .animate_bool_with_time(response.id.with("active"), active, 0.14);
            if fade > 0. || response.hovered() || response.has_focus() {
                ui.painter().rect_filled(
                    rect,
                    8.0,
                    if fade > 0. {
                        Color32::from_rgb(31, 32, 42)
                            .lerp_to_gamma(Color32::from_rgb(39, 40, 52), fade)
                    } else {
                        BG_CARD_ALT
                    },
                );
            }
            let start = rect.left_center() + egui::vec2(11., -8.);
            let mut icon = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(egui::Rect::from_min_size(start, Vec2::splat(16.0)))
                    .layout(Layout::top_down(Align::Min)),
            );
            draw_nav_icon(&mut icon, tab, 16.0, color);
            ui.painter().text(
                rect.left_center() + egui::vec2(36., 0.),
                egui::Align2::LEFT_CENTER,
                label,
                FontId::new(
                    14.,
                    if active {
                        semibold()
                    } else {
                        FontFamily::Proportional
                    },
                ),
                if active {
                    TEXT_PRIMARY
                } else {
                    Color32::from_rgb(201, 200, 222)
                },
            );
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                if tab == NavTab::Network && self.tab != tab {
                    self.net_mode = NetworkMode::OriginalLlc;
                }
                self.tab = tab;
            }
        }
        ui.add_space((height - (ui.cursor().top() - top) - 73.).max(10.));
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding.x = 4.;
            ui.spacing_mut().item_spacing.x = 5.;
            if ui.small_button(self.t("Ещё", "More")).clicked() {
                self.open_subpage(NavTab::Details);
            }
            if ui.small_button(self.t("Лог", "Log")).clicked() {
                self.console_open = !self.console_open;
            }
            if ui.small_button(self.t("EN", "RU")).clicked() {
                self.ru = !self.ru;
                self.persist_ui_prefs();
            }
        });
        ui.add_space(6.);
        let footer = if self.review.is_some() {
            self.t("Демо · тестовые данные", "Demo · fixture data")
                .to_owned()
        } else if self.demo {
            self.t("Демо · только чтение", "Demo · read-only")
                .to_owned()
        } else if host::is_admin() {
            format!(
                "Exovance Studio {} · {}",
                env!("CARGO_PKG_VERSION"),
                self.t("Админ", "Admin")
            )
        } else {
            format!("Exovance Studio · {}", env!("CARGO_PKG_VERSION"))
        };
        ui.label(RichText::new(footer).size(12.).color(TEXT_MUTED));
    }

    fn render_bottom_console(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let title = format!(
                "{}  {}  {}",
                if self.console_open { "−" } else { "+" },
                self.t("Журнал", "Log"),
                self.console_logs.len()
            );
            if ui.button(title).clicked() {
                self.console_open = !self.console_open;
            }
            if self.console_open && ui.button(self.t("Очистить", "Clear")).clicked() {
                self.console_logs.clear();
            }
            if let Some(last) = self.console_logs.last() {
                short_line(
                    ui,
                    &format!("{}   {}", last.time, last.message),
                    12.5,
                    log_color(last.level),
                );
            }
        });
        if self.console_open {
            ui.add_space(6.0);
            Frame::new()
                .fill(BG_INPUT)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt("console_scroll")
                        .max_height(145.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in &self.console_logs {
                                ui.label(
                                    RichText::new(format!("[{}] {}", line.time, line.message))
                                        .monospace()
                                        .size(11.5)
                                        .color(log_color(line.level)),
                                );
                            }
                        });
                });
        }
    }

    fn render_toast(&mut self, ui: &mut egui::Ui, level: LogLevel, msg: &str) {
        let accent = log_color(level);
        Frame::new()
            .fill(BG_CARD_ALT)
            .stroke(Stroke::new(1.0_f32, accent))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(14, 9))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.small_button("×").clicked() {
                        self.toast = None;
                    }
                    ui.add(
                        egui::Label::new(RichText::new(msg).size(13.0).color(TEXT_PRIMARY)).wrap(),
                    );
                });
            });
    }

    fn startup_card(&mut self, ui: &mut egui::Ui) {
        let Some(r) = self.startup.clone() else {
            return;
        };
        let changes = r.added.len() + r.changed.len() + r.removed.len();
        let failed = !r.errors.is_empty();
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                draw_nav_icon(ui, NavTab::Services, 18., ACCENT_PINK);
                ui.label(
                    RichText::new(self.t("Автозагрузка", "Startup"))
                        .family(semibold())
                        .size(16.),
                );
                let status = if failed {
                    self.t("Данные неполные", "Incomplete scan").into()
                } else if !r.baseline_exists {
                    self.t("Нет снимка", "No baseline").into()
                } else if changes == 0 {
                    self.t("Без изменений", "No changes").into()
                } else {
                    format!("{}  {changes}", self.t("Изменений", "Changes"))
                };
                pill_badge(
                    ui,
                    &status,
                    if changes > 0 || failed {
                        ACCENT_AMBER
                    } else {
                        ACCENT_LAVENDER
                    },
                );
                let action = if self.show_startup {
                    self.t("Скрыть", "Hide").to_string()
                } else {
                    format!("{} ({})", self.t("Показать", "Show"), r.total)
                };
                if ui.link(action).clicked() {
                    self.show_startup = !self.show_startup;
                }
            });
            if failed {
                for err in &r.errors {
                    ui.colored_label(ACCENT_AMBER, err);
                }
            }
            if self.show_startup || (!r.baseline_exists && !failed) {
                let note = if self.ru {
                    format!(
                        "Записи Run (HKCU/HKLM), папки автозагрузки и статус StartupApproved · включено: {} · отключено в Windows: {}.",
                        r.enabled_count, r.disabled_count
                    )
                } else {
                    format!(
                        "Run entries (HKCU/HKLM), Startup folders and StartupApproved status · enabled: {} · disabled in Windows: {}.",
                        r.enabled_count, r.disabled_count
                    )
                };
                ui.label(RichText::new(note).size(13.).color(TEXT_SECONDARY));
            }
            if self.show_startup {
                for (items, ru, en, c) in [
                    (&r.added, "Добавлены", "Added", ACCENT_CYAN),
                    (&r.changed, "Изменены", "Changed", ACCENT_AMBER),
                    (&r.removed, "Удалены", "Removed", ACCENT_PINK),
                ] {
                    if items.is_empty() {
                        continue;
                    }
                    ui.colored_label(c, format!("{}  ·  {}", self.t(ru, en), items.len()));
                    for item in items {
                        ui.label(egui::RichText::new(item).size(13.).color(TEXT_SECONDARY));
                    }
                }
                if !r.items.is_empty() {
                    ui.colored_label(
                        TEXT_PRIMARY,
                        format!("{}  ·  {}", self.t("Сейчас", "Current"), r.items.len()),
                    );
                    for item in &r.items {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(&item.label)
                                    .size(13.)
                                    .color(TEXT_SECONDARY),
                            );
                            let state_col = match item.state {
                                startup::StartupState::Enabled => ACCENT_CYAN,
                                startup::StartupState::Disabled => TEXT_MUTED,
                                startup::StartupState::Unknown => ACCENT_AMBER,
                            };
                            pill_badge(ui, item.state.label(self.ru), state_col);
                            if let Some(lock) = item.safety_lock {
                                pill_badge(ui, lock, ACCENT_LAVENDER);
                            }
                        });
                    }
                }
                let remember =
                    egui::Button::new(self.t("Запомнить этот список", "Remember this list"));
                if !failed
                    && (!r.baseline_exists || changes > 0)
                    && ui.add_enabled(!self.busy && !self.demo, remember).clicked()
                {
                    self.send(WorkerCommand::AcceptStartup(Box::new((*r).clone())));
                }
            }
        });
    }

    fn render_dashboard(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };
        let width = ui.available_width();
        let prominent = self.drift_report.as_ref().is_some_and(|r| r.has_drift());
        let inventory = self.startup.clone();
        let startup_delta = inventory
            .as_ref()
            .map_or(0, |r| r.added.len() + r.removed.len() + r.changed.len());
        let startup_error = inventory.as_ref().is_some_and(|r| !r.errors.is_empty());
        let counts = snap.registry_overview();
        let title = if prominent {
            self.t("Изменения профиля", "Profile changes")
        } else if startup_error || counts.access_denied > 0 || snap.power.error.is_some() {
            self.t("Неполная проверка", "Partial scan")
        } else if startup_delta > 0 {
            self.t("Изменения автозагрузки", "Startup changes")
        } else if self.saved_profile.is_some() {
            self.t("Профиль без изменений", "Profile unchanged")
        } else {
            self.t("Обзор системы", "System overview")
        };
        let shape = ui.painter().add(egui::Shape::Noop);
        let banner = Frame::new()
            .inner_margin(Margin::symmetric(20, 18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    draw_progress_ring(
                        ui,
                        if width < 700. { 84. } else { 112. },
                        counts.applied as f32 / counts.total.max(1) as f32,
                        ACCENT_LAVENDER,
                        &counts.applied.to_string(),
                    );
                    ui.add_space(6.);
                    ui.vertical(|ui| {
                        ui.set_max_width((width - 175.).clamp(280., 490.));
                        ui.spacing_mut().item_spacing.y = 6.;
                        ui.label(
                            RichText::new(format!(
                                "{}    /    {}",
                                self.t("СНИМОК ПК", "PC SNAPSHOT"),
                                snap.collected_at
                            ))
                            .size(11.5)
                            .color(ACCENT_LAVENDER),
                        );
                        ui.label(
                            RichText::new(title)
                                .size(if width < 710. { 22. } else { 27. })
                                .family(semibold())
                                .strong(),
                        );
                        ui.label(
                            RichText::new(if self.ru {
                                format!(
                                    "Параметры реестра  ·  совпало {} из {}",
                                    counts.applied, counts.total
                                )
                            } else {
                                format!(
                                    "Registry preset matches   {} of {}",
                                    counts.applied, counts.total
                                )
                            })
                            .size(14.)
                            .color(Color32::from_rgb(213, 211, 235)),
                        );
                        ui.add_space(4.);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy,
                                    egui::Button::new(
                                        RichText::new(self.t("Проверить сейчас", "Check now"))
                                            .family(semibold())
                                            .strong()
                                            .color(Color32::from_rgb(23, 16, 45)),
                                    )
                                    .fill(Color32::from_rgb(232, 224, 255))
                                    .corner_radius(16.),
                                )
                                .clicked()
                            {
                                self.send(WorkerCommand::Refresh);
                            }
                            if ui
                                .link(self.t("Что проверено", "What is checked"))
                                .clicked()
                            {
                                self.audit_details = !self.audit_details;
                            }
                        });
                    });
                });
            });
        draw_ribbon(ui, shape, banner.response.rect, ACCENT_LAVENDER);
        if self.audit_details || counts.access_denied > 0 {
            card_alt_frame().show(ui,|ui|{
                ui.set_width(ui.available_width());
                ui.label(self.t("Круг показывает совпадения с наборами реестра, включая LLC CMD для сети. Это не оценка скорости. Не нужно стремиться к 100%. Питание и профиль ПК проверяются отдельно.","The ring compares registry settings against presets, including LLC CMD for Ethernet. It does not measure speed. 100% is not a goal. Power and your PC profile are checked separately."));
                ui.horizontal_wrapped(|ui|{
                    for (n,ru,en,color) in [
                        (counts.applied,"Совпало","Matched",ACCENT_CYAN),
                        (counts.drift,"Отличия","Different",ACCENT_LAVENDER),
                        (counts.not_applied,"Не задано","Not set",TEXT_SECONDARY),
                        (counts.access_denied,"Не прочитано","Unreadable",ACCENT_AMBER),
                    ] { pill_badge(ui,&format!("{}  {n}", self.t(ru,en)),color); }
                });
            });
        }
        if prominent {
            self.render_profile_watchdog_banner(ui, &snap);
        }
        if startup_delta > 0 || startup_error {
            self.startup_card(ui);
        }
        ui.add_space(3.);
        ui.label(
            RichText::new(self.t("Оборудование", "Hardware"))
                .size(18.)
                .family(semibold())
                .strong(),
        );
        let gpu = snap.gpu_adapters.first();
        let display = snap.all_display_adapters.first();
        let nic = snap
            .network_adapters
            .iter()
            .find(|n| !n.adapter.is_usb_or_rndis)
            .or_else(|| snap.network_adapters.first());
        let driver = self.t("Драйвер", "Driver");
        let blank = self.t("Нет данных", "Unavailable");
        let ram = snap
            .ram
            .map(|r| {
                format!(
                    "{:.1} GB RAM  ·  {}% {}",
                    r.total_mb as f64 / 1024.,
                    r.memory_load_pct,
                    self.t("занято", "used")
                )
            })
            .unwrap_or_else(|| "RAM  —".into());
        let gpu_name = gpu
            .map(|g| g.target.name.as_str())
            .or_else(|| display.map(|d| d.name.as_str()))
            .unwrap_or(blank);
        let (version, date, vram) = if let Some(g) = gpu {
            (
                g.driver_version.as_deref(),
                g.driver_date.as_deref(),
                g.vram_bytes,
            )
        } else if let Some(d) = display {
            (
                d.driver_version.as_deref(),
                d.driver_date.as_deref(),
                d.vram_bytes,
            )
        } else {
            (None, None, None)
        };
        let hags = match snap.hags_mode {
            Some(2) => self.t("вкл.", "on"),
            Some(1) => self.t("выкл.", "off"),
            _ => self.t("системный", "system"),
        };
        let tiles = [
            OverviewTile {
                icon: HwIcon::Cpu,
                color: ACCENT_LAVENDER,
                title: self.t("Процессор и память", "Processor & memory"),
                name: &snap.cpu.name,
                meta: format!("{}   ·   {ram}", snap.cpu.topology_label()),
                detail: format!(
                    "{} {}   ·   {} {}",
                    snap.os.product_name,
                    snap.os.display_version,
                    self.t("сборка", "build"),
                    snap.os.full_build_string()
                ),
                tab: NavTab::WindowsKernel,
            },
            OverviewTile {
                icon: HwIcon::Gpu,
                color: ACCENT_GPU,
                title: self.t("Видеокарта", "Graphics"),
                name: gpu_name,
                meta: format!(
                    "{driver}  {}   ·   {}",
                    version.unwrap_or("—"),
                    date.unwrap_or("—")
                ),
                detail: format!(
                    "{}   ·   HAGS  {hags}",
                    vram.map(|b| format!("{:.1} GB VRAM", b as f64 / 1073741824.))
                        .unwrap_or_else(|| "VRAM  —".into())
                ),
                tab: NavTab::GpuStudio,
            },
            OverviewTile {
                icon: HwIcon::Network,
                color: ACCENT_CYAN,
                title: self.t("Проводная сеть", "Ethernet"),
                name: nic.map(|n| n.adapter.driver_desc.as_str()).unwrap_or(blank),
                meta: nic
                    .map(|n| {
                        format!(
                            "{driver}  {}   ·   {}",
                            n.adapter.driver_version.as_deref().unwrap_or("—"),
                            n.adapter.driver_date.as_deref().unwrap_or("—")
                        )
                    })
                    .unwrap_or_else(|| "—".into()),
                detail: nic
                    .map(|n| {
                        format!(
                            "{}   ·   {}",
                            stack_hint(n.adapter.driver_stack, self.ru),
                            n.adapter.service
                        )
                    })
                    .unwrap_or_else(|| {
                        self.t("Адаптер Ethernet не найден", "No Ethernet adapter detected")
                            .into()
                    }),
                tab: NavTab::Network,
            },
            OverviewTile {
                icon: HwIcon::Power,
                color: ACCENT_AMBER,
                title: self.t("Электропитание", "Power plan"),
                name: if snap.power.active_name.is_empty() {
                    blank
                } else {
                    &snap.power.active_name
                },
                meta: format!(
                    "{}   {} / {}",
                    self.t("По эталону Exovance", "Exovance targets met"),
                    snap.power.audit_passed,
                    snap.power.audit_total
                ),
                detail: format!(
                    "IDLEDISABLE   {}    ·    INTSTEER   {}",
                    snap.power
                        .idledisable_ac
                        .map_or("—".into(), |x| x.to_string()),
                    snap.power.intsteer_ac.map_or("—".into(), |x| x.to_string())
                ),
                tab: NavTab::Power,
            },
        ];
        for row in tiles.chunks(if width >= 710. { 2 } else { 1 }) {
            ui.columns(row.len(), |cols| {
                for (col, tile) in cols.iter_mut().zip(row) {
                    if overview_tile(col, tile) {
                        match tile.tab {
                            NavTab::WindowsKernel => self.windows_page = WindowsPage::Scheduler,
                            NavTab::GpuStudio => self.select_gpu(&snap, 0),
                            NavTab::Network => {
                                self.net_mode = NetworkMode::OriginalLlc;
                                self.selected_nic_idx = snap
                                    .network_adapters
                                    .iter()
                                    .position(|n| !n.adapter.is_usb_or_rndis)
                                    .unwrap_or(0);
                                self.net_search.clear();
                            }
                            NavTab::Power => self.power_subtab = PowerSubTab::ProfilesAndAudit,
                            _ => {}
                        }
                        self.tab = tile.tab;
                    }
                }
            });
        }
        if !prominent {
            self.render_profile_watchdog_banner(ui, &snap);
        }
        if startup_delta == 0 && !startup_error {
            self.startup_card(ui);
        }
        self.render_subsystems_card(ui, &snap);
        ui.add_space(6.);
        ui.label(
            RichText::new(self.t("Проверка по модулям", "Module audit"))
                .size(19.)
                .family(semibold())
                .strong(),
        );
        ui.horizontal_wrapped(|ui| {
            for (f, ru_lbl, en_lbl) in [
                (DashboardFilter::All, "Все модули", "All Modules"),
                (DashboardFilter::Changed, "С совпадениями", "With matches"),
                (DashboardFilter::Unchanged, "Без совпадений", "No matches"),
                (DashboardFilter::OnlyExovance, "Exovance", "Exovance"),
                (DashboardFilter::OnlyLlc, "LLC", "LLC"),
            ] {
                let selected = self.dash_filter == f;
                let mut btn = egui::Button::new(
                    RichText::new(self.t(ru_lbl, en_lbl))
                        .size(12.5)
                        .family(semibold())
                        .strong()
                        .color(if selected {
                            Color32::WHITE
                        } else {
                            TEXT_SECONDARY
                        }),
                )
                .corner_radius(CornerRadius::same(16));
                if selected {
                    btn = btn.fill(ACCENT_VIOLET);
                } else {
                    btn = btn.fill(BG_CARD_ALT);
                }
                if ui.add(btn).clicked() {
                    self.dash_filter = f;
                }
            }
        });
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut shown = 0usize;

            for (i, g) in snap.gpu_adapters.iter().enumerate() {
                let origin = TweakOrigin::ExovanceAndLlc;
                if !self.matches_dash_filter(origin, g.summary.applied) {
                    continue;
                }
                shown += 1;
                if self.render_matrix_row(
                    ui,
                    origin,
                    &format!("GPU · {} ({})", g.target.name, g.target.vendor.label()),
                    self.t(
                        "69 ключей NVIDIA / 120 AMD из LLC + выборочный редактор и проверка чтения Exovance",
                        "69 NVIDIA / 120 AMD LLC keys + Exovance selective studio & readback verification",
                    ),
                    g.summary.applied,
                    g.summary.total,
                    g.summary.drift,
                ) {
                    self.select_gpu(&snap, i);
                    self.tab = NavTab::GpuStudio;
                }
            }

            for cat in &snap.categories {
                if cat.id == "services_full" {
                    continue;
                }
                if !self.matches_dash_filter(cat.origin, cat.summary.applied) {
                    continue;
                }
                shown += 1;
                let title = if self.ru { cat.title_ru } else { cat.title_en };
                let desc = if self.ru { cat.what_ru } else { cat.what_en };
                let target_tab = match cat.id {
                    "hags" => NavTab::GpuStudio,
                    "services_safe" => NavTab::Services,
                    _ => NavTab::WindowsKernel,
                };
                if self.render_matrix_row(
                    ui,
                    cat.origin,
                    title,
                    desc,
                    cat.summary.applied,
                    cat.summary.total,
                    cat.summary.drift,
                ) {
                    if target_tab == NavTab::WindowsKernel {
                        self.windows_page = match cat.id {
                            "notifications" | "uac" => WindowsPage::Security,
                            "mmcss" | "kernel" => WindowsPage::Scheduler,
                            _ => WindowsPage::Gaming,
                        };
                    }
                    self.tab = target_tab;
                }
            }

            for (i, nic) in snap
                .network_adapters
                .iter()
                .enumerate()
                .filter(|(_, n)| !n.adapter.is_usb_or_rndis)
            {
                let origin = TweakOrigin::ExovanceAndLlc;
                if !self.matches_dash_filter(origin, nic.original_llc_summary.applied) {
                    continue;
                }
                shown += 1;
                if self.render_matrix_row(
                    ui,
                    origin,
                    &format!("{} · LLC CMD", nic.adapter.driver_desc),
                    self.t(
                        "Сравнение с LLC CMD. Энергосбережение проверяется отдельно.",
                        "Compared with LLC CMD. Power saving is checked separately.",
                    ),
                    nic.original_llc_summary.applied,
                    nic.original_llc_summary.total,
                    nic.original_llc_summary.drift,
                ) {
                    self.selected_nic_idx = i;
                    self.net_mode = NetworkMode::OriginalLlc;
                    self.net_search.clear();
                    self.tab = NavTab::Network;
                }
            }

            if shown == 0 {
                ui.label(
                    RichText::new(self.t(
                        "По выбранному фильтру модулей не найдено.",
                        "No modules match the selected filter.",
                    ))
                    .color(TEXT_MUTED),
                );
            }
        });
    }

    fn render_profile_watchdog_banner(&mut self, ui: &mut egui::Ui, snap: &FullPcSnapshot) {
        let drift = self.drift_report.clone();
        let saved = self.saved_profile.clone();

        if let (Some(prof), Some(report)) = (saved, drift) {
            if report.has_drift() {
                accent_card(ui, ACCENT_AMBER, 52.0, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(
                            ui,
                            self.t("Изменения профиля", "DRIVER WATCHDOG · DRIFT"),
                            ACCENT_AMBER,
                        );
                        if prof.schema_version==1 && (!prof.gpus.is_empty() || !prof.nics.is_empty()) {
                            ui.label(self.t("У старого профиля нет привязки к устройствам. Проверьте GPU и сеть, затем сохраните профиль заново.","Legacy profile lacks device IDs. Check GPU and network settings before saving again."));
                        }
                        if ui.add_enabled(!self.busy && !self.demo,egui::Button::new(self.t("Пересохранить профиль","Replace profile"))).clicked() {
                            self.send(WorkerCommand::SaveProfile);
                        }
                        for name in &report.unresolved_devices {
                            ui.colored_label(
                                ACCENT_AMBER,
                                format!(
                                    "{} · {name}",
                                    self.t("Не подтверждено", "Unverified")
                                ),
                            );
                        }
                        if report.os_updated {
                            pill_badge(
                                ui,
                                &format!(
                                    "Windows: {} -> {}",
                                    report.old_os_build, report.new_os_build
                                ),
                                ACCENT_VIOLET,
                            );
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy,
                                    egui::Button::new(self.t("Запомнить версии", "Remember versions"))
                                        .small(),
                                )
                                .clicked()
                            {
                                self.send(WorkerCommand::AcceptCurrentFingerprints);
                            }
                            if report.needs_reapply() {
                                let btn_txt = format!(
                                    "{} ({})",
                                    self.t("Проверить план", "Review changes"),
                                    report.total_drifted_keys
                                );
                                if ui
                                    .add_enabled(
                                        !self.busy,
                                        egui::Button::new(
                                            RichText::new(btn_txt).family(semibold()).strong().color(Color32::WHITE),
                                        )
                                        .fill(ACCENT_VIOLET),
                                    )
                                    .clicked()
                                {
                                    self.send(WorkerCommand::ResyncProfile(Box::new((prof.clone(), profile::build_resync_plan(&prof,snap)))));
                                }
                            }
                        });
                    });
                    ui.add_space(4.0);
                    for g in &report.gpu_alerts {
                        let mut parts = vec![format!("GPU {}", g.name)];
                        if g.driver_changed {
                            parts.push(format!("драйвер {} -> {}", g.old_version, g.new_version));
                        }
                        if g.branch_shifted {
                            parts.push(format!("ветка {} -> {}", g.old_branch, g.new_branch));
                        }
                        if g.drifted_keys > 0 {
                            parts.push(format!(
                                "слетело {}/{} кл.",
                                g.drifted_keys, g.total_saved_keys
                            ));
                        }
                        ui.label(
                            RichText::new(format!("• {}", parts.join(" · ")))
                                .size(12.5)
                                .color(ACCENT_AMBER),
                        );
                    }
                    for n in &report.nic_alerts {
                        let mut parts = vec![format!("NIC {} ({})", n.name, n.mode_label)];
                        if n.driver_changed {
                            parts.push(format!("драйвер {} -> {}", n.old_version, n.new_version));
                        }
                        if n.branch_shifted {
                            parts.push(format!("ветка {} -> {}", n.old_branch, n.new_branch));
                        }
                        if n.drifted_keys > 0 {
                            parts.push(format!(
                                "слетело {}/{} кл.",
                                n.drifted_keys, n.total_saved_keys
                            ));
                        }
                        ui.label(
                            RichText::new(format!("• {}", parts.join(" · ")))
                                .size(12.5)
                                .color(ACCENT_AMBER),
                        );
                    }
                    if report.win32_priority_drifted {
                        ui.label(
                            RichText::new(self.t(
                                "• Win32PrioritySeparation сброшен относительно сохранённого профиля.",
                                "• Win32PrioritySeparation drifted from saved profile.",
                            ))
                            .size(12.5)
                            .color(ACCENT_AMBER),
                        );
                    }
                    if !report.drifted_categories.is_empty() {
                        ui.label(
                            RichText::new(format!(
                                "• {}: {}",
                                self.t("Слетели разделы Windows", "Drifted Windows modules"),
                                report.drifted_categories.join(", ")
                            ))
                            .size(12.5)
                            .color(ACCENT_AMBER),
                        );
                    }
                    if report.power_scheme_drifted {
                        ui.label(
                            RichText::new(format!(
                                "• {}: {}",
                                self.t(
                                    "Сменилась схема питания (ожидалась)",
                                    "Power plan changed (expected)"
                                ),
                                prof.power_scheme_name.as_deref().unwrap_or("Exovance")
                            ))
                            .size(12.5)
                            .color(ACCENT_AMBER),
                        );
                    }
                });
            } else {
                card_alt_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, self.t("Профиль ПК", "PC PROFILE"), ACCENT_CYAN);
                        ui.label(
                            RichText::new(format!(
                                "{} {} · GPU: {} · NIC: {} · Win {}",
                                self.t("Профиль сохранён", "Profile saved"),
                                prof.saved_at,
                                prof.gpus.len(),
                                prof.nics.len(),
                                snap.os.full_build_string()
                            ))
                            .size(12.5)
                            .color(TEXT_SECONDARY),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy,
                                    egui::Button::new(self.t("Удалить", "Delete")).small(),
                                )
                                .clicked()
                            {
                                self.send(WorkerCommand::DeleteProfile);
                            }
                            if ui
                                .add_enabled(
                                    !self.busy,
                                    egui::Button::new(
                                        self.t("Пересохранить профиль", "Update Profile"),
                                    )
                                    .small(),
                                )
                                .clicked()
                            {
                                self.send(WorkerCommand::SaveProfile);
                            }
                        });
                    });
                });
            }
        } else {
            card_frame()
                .inner_margin(Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        draw_nav_icon(ui, NavTab::Recovery, 20.0, ACCENT_LAVENDER);
                        if ui
                            .add_enabled(
                                !self.busy && !self.demo,
                                egui::Button::new(self.t("Сохранить профиль", "Save profile")),
                            )
                            .clicked()
                        {
                            self.send(WorkerCommand::SaveProfile);
                        }
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.t(
                                    "Сравните настройки до и после обновления драйверов.",
                                    "Compare settings before and after a driver update.",
                                ))
                                .color(TEXT_SECONDARY)
                                .size(13.0),
                            )
                            .wrap(),
                        );
                    });
                });
        }
    }

    fn render_subsystems_card(&mut self, ui: &mut egui::Ui, snap: &FullPcSnapshot) {
        let usb_n = snap.subsystems.usb_xhci.len();
        let sto_n = snap.subsystems.storage.len();
        let aud_n = snap.subsystems.audio.len();
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t("Драйверы", "Drivers"))
                        .size(14.5)
                        .family(semibold())
                        .strong()
                        .color(ACCENT_LAVENDER),
                );
                pill_badge(ui, &format!("USB xHCI: {usb_n}"), ACCENT_CYAN);
                pill_badge(ui, &format!("Storage: {sto_n}"), ACCENT_GPU);
                pill_badge(ui, &format!("Audio: {aud_n}"), ACCENT_PINK);
                ui.horizontal_wrapped(|ui| {
                    let lbl = if self.show_subsystems {
                        self.t("Свернуть", "Collapse")
                    } else {
                        self.t("BIOS и устройства", "BIOS & devices")
                    };
                    if ui.small_button(lbl).clicked() {
                        self.show_subsystems = !self.show_subsystems;
                    }
                });
            });

            if self.show_subsystems {
                ui.separator();
                ui.label(format!(
                    "{}    ·    BIOS {}   {}",
                    snap.firmware.motherboard_label(),
                    snap.firmware.bios_version.as_deref().unwrap_or("—"),
                    snap.firmware.bios_date.as_deref().unwrap_or("—")
                ));
                let flag = |x: Option<u32>| match x {
                    Some(1) => self.t("вкл.", "on"),
                    Some(0) => self.t("выкл.", "off"),
                    _ => "—",
                };
                ui.label(format!(
                    "Secure Boot  {}    ·    VBS  {}    ·    HVCI  {}",
                    flag(snap.firmware.secure_boot_enabled),
                    flag(snap.cpu.vbs_enabled),
                    flag(snap.cpu.hvci_enabled)
                ));
                for d in &snap.displays {
                    ui.label(format!(
                        "{}  ·  {} × {}   ·   {} Hz   (max {} Hz)",
                        d.description, d.current_width, d.current_height, d.current_hz, d.best_hz
                    ));
                }
                for d in &snap.all_display_adapters {
                    ui.label(format!(
                        "{}  ·  {}   ·   {}   ·   {}",
                        d.name,
                        d.driver_version.as_deref().unwrap_or("—"),
                        d.driver_date.as_deref().unwrap_or("—"),
                        d.inf_path.as_deref().unwrap_or("—")
                    ));
                }
                for nic in &snap.network_adapters {
                    ui.label(format!(
                        "{}  ·  {}   ·   {}   ·   {}",
                        nic.adapter.driver_desc,
                        nic.adapter.driver_version.as_deref().unwrap_or("—"),
                        nic.adapter.driver_date.as_deref().unwrap_or("—"),
                        nic.adapter.inf_path.as_deref().unwrap_or("—")
                    ));
                }
                ui.add_space(8.0);
                responsive_columns(ui, 3, |index, cell| {
                    if index == 0 {
                        render_driver_column(
                            cell,
                            self.t("USB xHCI КОНТРОЛЛЕРЫ", "USB xHCI CONTROLLERS"),
                            ACCENT_CYAN,
                            &snap.subsystems.usb_xhci,
                        );
                    }
                    if index == 1 {
                        render_driver_column(
                            cell,
                            self.t("НАКОПИТЕЛИ (NVMe / AHCI)", "STORAGE (NVMe / AHCI)"),
                            ACCENT_GPU,
                            &snap.subsystems.storage,
                        );
                    }
                    if index == 2 {
                        render_driver_column(
                            cell,
                            self.t("АУДИОДРАЙВЕРЫ (MEDIA)", "AUDIO DRIVERS (MEDIA)"),
                            ACCENT_PINK,
                            &snap.subsystems.audio,
                        );
                    }
                });
            }
        });
    }

    fn matches_dash_filter(&self, origin: TweakOrigin, applied: usize) -> bool {
        let changed = applied > 0;
        match self.dash_filter {
            DashboardFilter::All => true,
            DashboardFilter::Changed => changed,
            DashboardFilter::Unchanged => !changed,
            DashboardFilter::OnlyExovance => {
                matches!(origin, TweakOrigin::Exovance | TweakOrigin::ExovanceAndLlc)
            }
            DashboardFilter::OnlyLlc => {
                matches!(origin, TweakOrigin::Llc | TweakOrigin::ExovanceAndLlc)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_matrix_row(
        &self,
        ui: &mut egui::Ui,
        origin: TweakOrigin,
        title: &str,
        desc: &str,
        applied: usize,
        total: usize,
        drift: usize,
    ) -> bool {
        let color = if applied == total && total > 0 {
            ACCENT_CYAN
        } else if drift > 0 {
            ACCENT_AMBER
        } else {
            TEXT_SECONDARY
        };
        let row = Frame::new()
            .inner_margin(Margin::symmetric(4, 5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    pill_badge(ui, &format!("{applied} / {total}"), color);
                    short_line(ui, title, 14.5, TEXT_PRIMARY);
                });
                ui.label(RichText::new(desc).size(12.5).color(TEXT_SECONDARY));
                ui.horizontal_wrapped(|ui| {
                    origin_badge(ui, origin, self.ru);
                    ui.small_button(self.t("Открыть", "Open")).clicked()
                })
                .inner
            });
        ui.separator();
        row.inner
    }

    fn select_gpu(&mut self, snap: &FullPcSnapshot, index: usize) {
        let Some(gpu) = snap.gpu_adapters.get(index) else {
            return;
        };
        if self.gpu_selection_initialized_for.as_deref() != Some(&gpu.target.instance_id) {
            self.gpu_selected_keys.clear();
            self.gpu_search.clear();
            self.gpu_group_filter = None;
            self.gpu_status_filter = StatusFilter::All;
            self.gpu_selection_initialized_for = Some(gpu.target.instance_id.clone());
        }
        self.selected_gpu_idx = index;
    }

    fn render_gpu_studio(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,self.tab,
            self.t("Видеокарта", "Graphics"),
            self.t(
                "Выберите параметры драйвера. Совпадение в реестре не гарантирует поддержку драйвером.",
                "Select driver settings. Matching registry values do not guarantee driver support.",
            ),
        );
        ui.add_space(10.0);

        if snap.gpu_adapters.is_empty() {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(self.t(
                        "Нет подтверждённой ветки NVIDIA или AMD для редактирования. Сведения о графике доступны в разделе «Железо».",
                        "No verified NVIDIA or AMD registry target for editing. See Hardware for detected graphics.",
                    ))
                    .color(ACCENT_AMBER),
                );
            });
            return;
        }

        // Adapter selector if multiple discrete GPUs
        if snap.gpu_adapters.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                for (i, g) in snap.gpu_adapters.iter().enumerate() {
                    if ui
                        .selectable_label(
                            self.selected_gpu_idx == i,
                            format!("{} [{}]", g.target.name, g.target.vendor.label()),
                        )
                        .clicked()
                    {
                        self.select_gpu(&snap, i);
                    }
                }
            });
            ui.add_space(6.0);
        }

        let gpu = &snap.gpu_adapters[self.selected_gpu_idx.min(snap.gpu_adapters.len() - 1)];

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                draw_hw_icon(ui, HwIcon::Gpu, 23., ACCENT_GPU);
                ui.label(
                    RichText::new(&gpu.target.name)
                        .size(18.)
                        .family(semibold())
                        .strong(),
                );
                if let Some(v) = gpu.vram_bytes {
                    pill_badge(
                        ui,
                        &format!("{:.1} GB VRAM", v as f64 / 1073741824.),
                        ACCENT_GPU,
                    );
                }
            });
            ui.label(
                RichText::new(format!(
                    "{}  {}    ·    {}",
                    self.t("Драйвер", "Driver"),
                    gpu.driver_version.as_deref().unwrap_or("—"),
                    gpu.driver_date.as_deref().unwrap_or("—")
                ))
                .color(TEXT_SECONDARY),
            )
            .on_hover_text(format!("HKLM\\{}", gpu.target.class_subkey));
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("HAGS").family(semibold()).strong());
                let state = match snap.hags_mode {
                    Some(2) => self.t("Включено", "On"),
                    Some(1) => self.t("Отключено", "Off"),
                    Some(_) => self.t("Другое", "Other"),
                    None => self.t("Нет данных", "No data"),
                };
                pill_badge(ui, state, ACCENT_LAVENDER);
                for (value, label) in [
                    (2, self.t("Включить", "Enable")),
                    (1, self.t("Отключить", "Disable")),
                ] {
                    if ui
                        .add_enabled(
                            !self.busy && !self.demo && snap.hags_mode != Some(value),
                            egui::Button::new(label),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!("HAGS · {label}"),
                            ops: if value == 2 {
                                tweaks::hags_enable_ops()
                            } else {
                                tweaks::hags_disable_ops()
                            },
                        });
                    }
                }
            });
            ui.collapsing(
                self.t("Путь драйвера, TDR и утилиты", "Driver path, TDR and tools"),
                |ui| {
                    ui.monospace(format!("HKLM\\{}", gpu.target.class_subkey));
                    ui.monospace(format!(
                        "TdrDelay  {}   ·   TdrLevel  {}",
                        snap.tdr_delay.map_or("—".into(), |v| format!("{v} s")),
                        snap.tdr_level.map_or("—".into(), |v| v.to_string())
                    ));
                },
            );
        });
        ui.add_space(12.);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t("Параметры драйвера", "Driver settings"))
                        .size(17.)
                        .family(semibold())
                        .strong(),
                );
                pill_badge(
                    ui,
                    &format!(
                        "{}  {} / {}",
                        self.t("Совпало", "Matched"),
                        gpu.summary.applied,
                        gpu.summary.total
                    ),
                    ACCENT_GPU,
                );
            });
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                let hint = self.t("Поиск по имени", "Search by name");
                ui.add(
                    egui::TextEdit::singleline(&mut self.gpu_search)
                        .desired_width(200.)
                        .hint_text(hint),
                );
                let all = self.t("Все группы", "All groups");
                egui::ComboBox::from_id_salt("gpu_group")
                    .width(185.)
                    .selected_text(self.gpu_group_filter.map_or(all, |g| g.label(self.ru)))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.gpu_group_filter, None, all);
                        for g in GpuKeyGroup::ALL {
                            ui.selectable_value(
                                &mut self.gpu_group_filter,
                                Some(g),
                                g.label(self.ru),
                            );
                        }
                    });
                let states = [
                    (StatusFilter::All, self.t("Все статусы", "All statuses")),
                    (StatusFilter::Applied, self.t("Совпадает", "Matched")),
                    (StatusFilter::NotApplied, self.t("Не задано", "Not set")),
                    (StatusFilter::Drift, self.t("Отличается", "Different")),
                    (
                        StatusFilter::Unavailable,
                        self.t("Нет доступа", "Unreadable"),
                    ),
                ];
                egui::ComboBox::from_id_salt("gpu_status")
                    .width(145.)
                    .selected_text(
                        states
                            .iter()
                            .find(|(k, _)| *k == self.gpu_status_filter)
                            .map_or("", |(_, v)| *v),
                    )
                    .show_ui(ui, |ui| {
                        for (filter, label) in states {
                            ui.selectable_value(&mut self.gpu_status_filter, filter, label);
                        }
                    });
            });
            let search = self.gpu_search.trim().to_lowercase();
            let filtered: Vec<_> = gpu
                .key_audits
                .iter()
                .filter(|row| {
                    let matches = match self.gpu_status_filter {
                        StatusFilter::All => true,
                        StatusFilter::Applied => row.status == RegDiffStatus::Applied,
                        StatusFilter::NotApplied => row.status == RegDiffStatus::NotApplied,
                        StatusFilter::Drift => row.status == RegDiffStatus::Drift,
                        StatusFilter::Unavailable => row.status == RegDiffStatus::AccessDenied,
                    };
                    matches
                        && self.gpu_group_filter.is_none_or(|g| {
                            gpu::classify_gpu_key(gpu.target.vendor, &row.name) == g
                        })
                        && (search.is_empty() || row.name.to_lowercase().contains(&search))
                })
                .collect();
            ui.horizontal_wrapped(|ui| {
                if ui
                    .link(format!(
                        "{} ({})",
                        self.t("Выбрать видимые", "Select visible"),
                        filtered.len()
                    ))
                    .clicked()
                {
                    self.gpu_selected_keys.extend(
                        filtered
                            .iter()
                            .filter(|r| r.status != RegDiffStatus::AccessDenied)
                            .map(|r| r.name.clone()),
                    );
                }
                if ui.link(self.t("Снять видимые", "Clear visible")).clicked() {
                    for row in &filtered {
                        self.gpu_selected_keys.remove(&row.name);
                    }
                }
                if ui.link(self.t("Снять все", "Clear all")).clicked() {
                    self.gpu_selected_keys.clear();
                }
                ui.menu_button(self.t("Ещё", "More"), |ui| {
                    for (choice, label) in [
                        (0, self.t("Все доступные", "All readable")),
                        (
                            1,
                            self.t("Все отличия и незаданные", "All differing and unset"),
                        ),
                        (
                            2,
                            self.t(
                                "PowerMizer, Flip и телеметрия",
                                "PowerMizer, Flip and telemetry",
                            ),
                        ),
                    ] {
                        if ui.button(label).clicked() {
                            self.gpu_selected_keys = gpu
                                .key_audits
                                .iter()
                                .filter(|r| {
                                    r.status != RegDiffStatus::AccessDenied
                                        && match choice {
                                            1 => r.status != RegDiffStatus::Applied,
                                            2 => matches!(
                                                gpu::classify_gpu_key(gpu.target.vendor, &r.name),
                                                GpuKeyGroup::PowerMizerAndPStates
                                                    | GpuKeyGroup::FlipAndDisplay
                                                    | GpuKeyGroup::TelemetryAndLogs
                                            ),
                                            _ => true,
                                        }
                                })
                                .map(|r| r.name.clone())
                                .collect();
                            ui.close_menu();
                        }
                    }
                });
            });
            let selected = self.gpu_selected_keys.len();
            let visible = filtered
                .iter()
                .filter(|r| self.gpu_selected_keys.contains(&r.name))
                .count();
            let pending = filtered
                .iter()
                .filter(|r| {
                    self.gpu_selected_keys.contains(&r.name) && r.status != RegDiffStatus::Applied
                })
                .count();
            let readable = filtered.iter().all(|r| {
                !self.gpu_selected_keys.contains(&r.name) || r.status != RegDiffStatus::AccessDenied
            });
            let enabled =
                !self.busy && !self.demo && readable && selected > 0 && visible == selected;
            if selected > visible {
                ui.colored_label(
                    ACCENT_AMBER,
                    format!(
                        "{} {}. {}",
                        self.t("Скрыто выбранных", "Hidden selections"),
                        selected - visible,
                        self.t(
                            "Сбросьте фильтры или снимите выбор.",
                            "Clear filters or deselect all."
                        )
                    ),
                );
            }
            ui.horizontal_wrapped(|ui| {
                for (set, label) in [
                    (true, self.t("Применить", "Apply")),
                    (false, self.t("Удалить", "Delete")),
                ] {
                    let button = if set {
                        egui::Button::new(label).fill(ACCENT_VIOLET)
                    } else {
                        egui::Button::new(RichText::new(label).color(ACCENT_CRIMSON))
                    };
                    if ui
                        .add_enabled(enabled && (!set || pending > 0), button)
                        .clicked()
                    {
                        if let Ok(ops) = gpu::build_gpu_ops_selected(
                            gpu.target.vendor,
                            set,
                            &gpu.target.class_subkey,
                            &self.gpu_selected_keys,
                        ) {
                            self.send(WorkerCommand::ApplyGpu {
                                expected: gpu.target.clone(),
                                title: format!("{} · {label}", gpu.target.name),
                                ops,
                            });
                        }
                    }
                }
                ui.label(
                    RichText::new(format!(
                        "{}  {selected}    ·    {}  {pending}",
                        self.t("Выбрано", "Selected"),
                        self.t("К записи", "Pending")
                    ))
                    .color(TEXT_SECONDARY),
                );
            });
            ui.add_space(6.);
            if filtered.is_empty() {
                ui.label(self.t("Нет совпадений", "No matches"));
            } else {
                self.render_gpu_table(ui, gpu.target.vendor, &filtered);
            }
        });
    }

    fn render_gpu_table(&mut self, ui: &mut egui::Ui, vendor: GpuVendor, rows: &[&RegEntryAudit]) {
        let avail = ui.available_width();
        let col_key = (avail * 0.24).clamp(175.0, 235.0);
        let col_val = (avail * 0.135).clamp(105.0, 130.0);
        let col_status = 96.0;

        if avail < 780.0 {
            ScrollArea::vertical()
                .id_salt("gpu_compact")
                .max_height(380.)
                .show(ui, |ui| {
                    for row in rows {
                        card_alt_frame().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let mut checked = self.gpu_selected_keys.contains(&row.name);
                            if ui
                                .add_enabled(
                                    row.status != RegDiffStatus::AccessDenied,
                                    egui::Checkbox::new(&mut checked, &row.name),
                                )
                                .changed()
                            {
                                if checked {
                                    self.gpu_selected_keys.insert(row.name.clone());
                                } else {
                                    self.gpu_selected_keys.remove(&row.name);
                                }
                            }
                            ui.horizontal_wrapped(|ui| {
                                render_diff_badge(ui, row.status, self.ru);
                                let val = |v: &Option<RegValue>| {
                                    v.as_ref()
                                        .map_or_else(|| "—".into(), RegValue::display_short)
                                };
                                ui.monospace(format!(
                                    "{}   /   {} {}",
                                    val(&row.current),
                                    self.t("цель", "target"),
                                    val(&row.target)
                                ));
                            });
                            ui.label(
                                RichText::new(gpu::gpu_key_description(vendor, &row.name, self.ru))
                                    .size(12.)
                                    .color(TEXT_SECONDARY),
                            );
                        });
                    }
                });
            return;
        }
        // Table Header
        Frame::new()
            .fill(BG_INPUT)
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [24.0, 16.0],
                        egui::Label::new(
                            RichText::new("#")
                                .family(semibold())
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.add_sized(
                        [col_key, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Ключ реестра", "Registry Key"))
                                .family(semibold())
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.add_sized(
                        [col_val, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Сейчас", "Current"))
                                .family(semibold())
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.add_sized(
                        [col_val, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Цель", "Target"))
                                .family(semibold())
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.add_sized(
                        [col_status, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Статус", "Status"))
                                .family(semibold())
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.label(
                        RichText::new(self.t("Группа / Описание", "Group / Description"))
                            .family(semibold())
                            .strong()
                            .color(TEXT_MUTED),
                    );
                });
            });

        ui.add_space(4.0);
        let row_height = 32.0;
        ScrollArea::vertical()
            .id_salt("gpu_keys_table")
            .max_height(380.0)
            .auto_shrink([false, false])
            .show_rows(ui, row_height, rows.len(), |ui, range| {
                for idx in range {
                    let row = rows[idx];
                    let bg = if idx % 2 == 0 { BG_CARD } else { BG_CARD_ALT };
                    Frame::new()
                        .fill(bg)
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let mut checked = self.gpu_selected_keys.contains(&row.name);
                                if ui
                                    .add_enabled(
                                        row.status != RegDiffStatus::AccessDenied,
                                        egui::Checkbox::new(&mut checked, ""),
                                    )
                                    .changed()
                                {
                                    if checked {
                                        self.gpu_selected_keys.insert(row.name.clone());
                                    } else {
                                        self.gpu_selected_keys.remove(&row.name);
                                    }
                                }
                                ui.add_sized(
                                    [col_key, 18.0],
                                    egui::Label::new(
                                        RichText::new(&row.name).monospace().size(12.0),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(format!(
                                    "{}\\{}\\{}",
                                    row.hive.as_prefix(),
                                    row.subkey,
                                    row.name
                                ));

                                let cur_text = row
                                    .current
                                    .as_ref()
                                    .map_or_else(|| "—".into(), RegValue::display_short);
                                ui.add_sized(
                                    [col_val, 18.0],
                                    egui::Label::new(
                                        RichText::new(cur_text).monospace().size(11.5).color(
                                            if row.current.is_some() {
                                                TEXT_PRIMARY
                                            } else {
                                                TEXT_MUTED
                                            },
                                        ),
                                    )
                                    .truncate(),
                                );

                                let tgt_text = row
                                    .target
                                    .as_ref()
                                    .map_or_else(|| "DELETE".into(), RegValue::display_short);
                                ui.add_sized(
                                    [col_val, 18.0],
                                    egui::Label::new(
                                        RichText::new(tgt_text)
                                            .monospace()
                                            .size(11.5)
                                            .color(ACCENT_LAVENDER),
                                    )
                                    .truncate(),
                                );

                                ui.allocate_ui(Vec2::new(col_status, 20.0), |ui| {
                                    render_diff_badge(ui, row.status, self.ru);
                                });

                                let grp = gpu::classify_gpu_key(vendor, &row.name);
                                let desc = gpu::gpu_key_description(vendor, &row.name, self.ru);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!("[{}] {}", grp.label(self.ru), desc))
                                            .size(11.5)
                                            .color(TEXT_SECONDARY),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(desc);
                            });
                        });
                }
            });
    }

    fn render_windows_kernel(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };
        section_header(
            ui,self.tab,
            self.t("Настройки Windows", "Windows settings"),
            self.t(
                "Счётчики показывают совпадения с LLC CMD. Перед записью Studio сохранит исходные значения.",
                "Counts show matches with LLC CMD presets. Studio backs up the original values before writing.",
            ),
        );
        ui.add_space(12.);
        ui.horizontal_wrapped(|ui| {
            for (page, ru, en) in [
                (WindowsPage::Scheduler, "Ядро и звук", "Kernel & audio"),
                (WindowsPage::Gaming, "Игры и мышь", "Games & mouse"),
                (
                    WindowsPage::Security,
                    "Защита и уведомления",
                    "Security & notifications",
                ),
            ] {
                if ui
                    .selectable_label(self.windows_page == page, self.t(ru, en))
                    .clicked()
                {
                    self.windows_page = page;
                }
            }
        });
        ui.add_space(14.);
        match self.windows_page {
            WindowsPage::Scheduler => {
                self.render_clock_and_audio(ui, &snap);
                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(self.t("Квант процессорного времени", "CPU time quantum"))
                            .size(17.)
                            .family(semibold())
                            .strong(),
                    );
                    let value = snap
                        .win32_priority_separation
                        .map(|v| inspector::decode_win32_priority_separation(v, self.ru))
                        .unwrap_or_else(|| self.t("Значение не прочитано", "No value read").into());
                    ui.label(
                        RichText::new(format!("Win32PrioritySeparation   ·   {value}"))
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(6.);
                    self.registry_action(
                        ui,
                        "Win32PrioritySeparation",
                        self.t("Применить 0x18", "Apply 0x18"),
                        tweaks::win32_priority_separation_ops(0x18),
                        false,
                    );
                });
            }
            WindowsPage::Gaming => {
                self.render_tweak_card(
                    ui,
                    &snap,
                    "fso",
                    self.t("Полноэкранная оптимизация", "Fullscreen optimizations"),
                    tweaks::fso_disable_ops(),
                    Some(tweaks::fso_enable_ops()),
                );
                self.render_tweak_card(
                    ui,
                    &snap,
                    "game_bar",
                    "Game Bar / DVR",
                    tweaks::game_bar_disable_ops(),
                    Some(tweaks::game_bar_enable_ops()),
                );
                self.render_tweak_card(
                    ui,
                    &snap,
                    "game_mode",
                    self.t("Игровой режим", "Game Mode"),
                    tweaks::game_mode_disable_ops(),
                    Some(tweaks::game_mode_enable_ops()),
                );
                self.render_tweak_card(
                    ui,
                    &snap,
                    "mouse_accel",
                    self.t("Ускорение указателя мыши", "Mouse acceleration"),
                    tweaks::mouse_acceleration_disable_ops(),
                    None,
                );
            }
            WindowsPage::Security => {
                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(self.t(
                            "Аудит безопасности Windows (только чтение)",
                            "Windows Security Audit (read-only)",
                        ))
                        .size(16.)
                        .family(semibold()),
                    );
                    ui.label(
                        RichText::new(self.t(
                            "Параметры защиты Windows (UAC, Defender, VBS/HVCI, уведомления безопасности) исключены из записи в Exovance Studio.",
                            "Windows security settings (UAC, Defender, VBS/HVCI, security notifications) are excluded from writes in Exovance Studio.",
                        ))
                        .size(13.)
                        .color(TEXT_SECONDARY),
                    );
                    ui.add_space(6.);
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(
                            ui,
                            &format!(
                                "Secure Boot: {}",
                                match snap.health.secure_boot {
                                    Some(true) => self.t("Включён", "Enabled"),
                                    Some(false) => self.t("Выключен", "Disabled"),
                                    None => "—",
                                }
                            ),
                            ACCENT_CYAN,
                        );
                        pill_badge(
                            ui,
                            &format!(
                                "VBS: {}",
                                match snap.cpu.vbs_enabled {
                                    Some(1) => self.t("Включён", "Enabled"),
                                    Some(0) => self.t("Выключен", "Disabled"),
                                    _ => "—",
                                }
                            ),
                            ACCENT_LAVENDER,
                        );
                        pill_badge(
                            ui,
                            &format!(
                                "HVCI: {}",
                                match snap.cpu.hvci_enabled {
                                    Some(1) => self.t("Включён", "Enabled"),
                                    Some(0) => self.t("Выключен", "Disabled"),
                                    _ => "—",
                                }
                            ),
                            ACCENT_LAVENDER,
                        );
                    });
                    ui.add_space(6.);
                    if ui
                        .add_enabled(
                            !self.busy && !self.demo,
                            egui::Button::new(self.t(
                                "Открыть Безопасность Windows",
                                "Open Windows Security",
                            )),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::LaunchTool("security".into()));
                    }
                });
            }
        }
    }

    fn registry_action(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        label: &str,
        ops: Vec<RegEntrySpec>,
        primary: bool,
    ) {
        let mut button = egui::Button::new(label);
        if primary {
            button = button.fill(ACCENT_VIOLET);
        }
        if ui.add_enabled(!self.busy && !self.demo, button).clicked() {
            self.send(WorkerCommand::ApplyOps {
                title: format!("{name} · {label}"),
                ops,
            });
        }
    }

    fn registry_details(&mut self, ui: &mut egui::Ui, id: &str) {
        let open = self.expanded_categories.contains(id);
        if ui
            .link(if open {
                self.t("Скрыть", "Hide")
            } else {
                self.t("Значения", "Values")
            })
            .clicked()
        {
            if open {
                self.expanded_categories.remove(id);
            } else {
                self.expanded_categories.insert(id.to_owned());
            }
        }
    }

    fn registry_rows(&self, ui: &mut egui::Ui, id: &str, rows: &[RegEntryAudit]) {
        if self.expanded_categories.contains(id) {
            ui.add_space(8.);
            ui.push_id(id, |ui| render_audit_mini_table(ui, rows, self.ru));
        }
    }

    fn render_clock_and_audio(&mut self, ui: &mut egui::Ui, snap: &FullPcSnapshot) {
        if let Some(clock) = snap.category("kernel") {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(self.t("Прерывания таймера", "Clock interrupts"))
                            .size(17.)
                            .family(semibold())
                            .strong(),
                    );
                    pill_badge(ui, "Core 0", ACCENT_LAVENDER);
                });
                let current = clock
                    .rows
                    .first()
                    .and_then(|row| row.current.as_ref())
                    .map_or_else(|| "—".into(), RegValue::display_short);
                ui.label(
                    RichText::new(format!(
                        "SerializeTimerExpiration   ·   {} {current}   ·   LLC  1",
                        self.t("Сейчас", "Current")
                    ))
                    .color(TEXT_SECONDARY),
                );
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    self.registry_action(
                        ui,
                        "Clock Interrupts",
                        self.t("Применить Core 0", "Apply Core 0"),
                        tweaks::clock_interrupts_core0_ops(),
                        false,
                    );
                    self.registry_details(ui, clock.id);
                });
                self.registry_rows(ui, clock.id, &clock.rows);
            });
            ui.add_space(12.);
        }

        let Some(base) = snap.category("mmcss") else {
            return;
        };
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.t("Планировщик мультимедиа", "Multimedia scheduler"))
                    .size(17.)
                    .family(semibold())
                    .strong(),
            );
            ui.add_space(4.);
            let state = match snap.mmcss_start {
                Some(2) => self.t("автоматически", "automatic"),
                Some(3) => self.t("вручную", "manual"),
                Some(4) => self.t("отключён", "disabled"),
                _ => self.t("неизвестно", "unknown"),
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}   ·   {state}",
                        self.t("Запуск MMCSS", "MMCSS startup")
                    ))
                    .color(TEXT_SECONDARY),
                );
                ui.add_space(6.);
                self.registry_action(
                    ui,
                    "MMCSS",
                    self.t("Включить", "Enable"),
                    tweaks::mmcss_enable_ops(),
                    false,
                );
                self.registry_action(
                    ui,
                    "MMCSS",
                    self.t("Отключить", "Disable"),
                    tweaks::mmcss_disable_ops(),
                    false,
                );
            });
            ui.add_space(10.);
            ui.separator();
            ui.add_space(6.);
            ui.label(
                RichText::new(self.t(
                    "Выбери один профиль. Оба меняют семь общих параметров звука.",
                    "Choose one preset. Both change seven shared audio settings.",
                ))
                .color(TEXT_SECONDARY),
            );
            ui.add_space(6.);
            let presets = [
                (
                    base.id,
                    self.t("Оптимизация MMCSS", "Optimize MMCSS"),
                    base.rows.as_slice(),
                    tweaks::mmcss_optimize_ops(),
                ),
                (
                    "audio",
                    self.t("Устранение заиканий", "Fix Audio Stutters"),
                    snap.mmcss_audio_rows.as_slice(),
                    tweaks::mmcss_fix_audio_stutters_ops(),
                ),
            ];
            let n = if ui.available_width() >= 670. { 2 } else { 1 };
            ui.columns(n, |cols| {
                for (idx, (id, name, rows, ops)) in presets.into_iter().enumerate() {
                    let ui = &mut cols[idx % n];
                    if n == 1 && idx == 1 {
                        ui.add_space(8.);
                    }
                    card_alt_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(name).family(semibold()).strong().size(14.5));
                            let count = registry::summarize_audit(rows);
                            pill_badge(
                                ui,
                                &format!("{} / {}", count.applied, count.total),
                                ACCENT_LAVENDER,
                            );
                        });
                        ui.add_space(4.);
                        ui.horizontal_wrapped(|ui| {
                            self.registry_action(ui, name, self.t("Применить", "Apply"), ops, true);
                            self.registry_details(ui, id);
                        });
                    });
                }
            });
            for (id, name, rows) in [
                (base.id, "MMCSS", base.rows.as_slice()),
                (
                    "audio",
                    "Fix Audio Stutters",
                    snap.mmcss_audio_rows.as_slice(),
                ),
            ] {
                if self.expanded_categories.contains(id) {
                    ui.add_space(8.);
                    ui.label(RichText::new(name).color(ACCENT_LAVENDER));
                    self.registry_rows(ui, id, rows);
                }
            }
        });
        ui.add_space(12.);
    }

    fn render_tweak_card(
        &mut self,
        ui: &mut egui::Ui,
        snap: &FullPcSnapshot,
        id: &str,
        name: &str,
        disable: Vec<RegEntrySpec>,
        enable: Option<Vec<RegEntrySpec>>,
    ) {
        let Some(cat) = snap.category(id) else {
            return;
        };
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(name).size(16.).family(semibold()).strong());
                pill_badge(
                    ui,
                    &format!("{} / {}", cat.summary.applied, cat.summary.total),
                    ACCENT_LAVENDER,
                );
            });
            let note = match id {
                "uac" => self.t(
                    "Отключение UAC снижает защиту Windows.",
                    "Disabling UAC reduces Windows security.",
                ),
                "notifications" => self.t(
                    "Будут скрыты и предупреждения службы безопасности Windows.",
                    "This also hides Windows Security alerts.",
                ),
                "game_bar" => self.t(
                    "Оверлей Xbox и фоновая запись игр.",
                    "Xbox overlay and background recording.",
                ),
                "game_mode" => self.t(
                    "Автоматический игровой режим Windows.",
                    "Automatic Windows Game Mode.",
                ),
                "mouse_accel" => self.t(
                    "Скорость и два порога ускорения указателя.",
                    "Pointer speed and both acceleration thresholds.",
                ),
                _ => self.t(
                    "Оптимизация полноэкранных игр в Windows.",
                    "Windows fullscreen game optimizations.",
                ),
            };
            ui.label(RichText::new(note).size(13.).color(
                if id == "uac" || id == "notifications" {
                    ACCENT_AMBER
                } else {
                    TEXT_SECONDARY
                },
            ));
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                self.registry_action(ui, name, self.t("Отключить", "Disable"), disable, false);
                if let Some(enable) = enable {
                    self.registry_action(ui, name, self.t("Включить", "Enable"), enable, false);
                } else if ui
                    .link(self.t("К резервным копиям", "View backups"))
                    .clicked()
                {
                    self.tab = NavTab::Recovery;
                }
                self.registry_details(ui, id);
            });
            self.registry_rows(ui, id, &cat.rows);
        });
        ui.add_space(12.);
    }

    fn render_power(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.tab,
            self.t("Электропитание", "Power"),
            self.t(
                "Переключайте схемы, редактируйте параметры или сравните два плана.",
                "Switch plans, edit settings or compare two schemes.",
            ),
        );
        ui.add_space(10.0);

        // 3-tab sub-navigation bar inside Power
        ui.horizontal_wrapped(|ui| {
            for (st, ru_lbl, en_lbl) in [
                (PowerSubTab::ProfilesAndAudit, "Профили", "Profiles"),
                (
                    PowerSubTab::FullSchemeManager,
                    "Параметры схемы",
                    "Plan settings",
                ),
                (PowerSubTab::SchemeDiff, "Сравнение", "Compare"),
            ] {
                if ui
                    .selectable_label(self.power_subtab == st, self.t(ru_lbl, en_lbl))
                    .clicked()
                {
                    self.power_subtab = st;
                    if st == PowerSubTab::FullSchemeManager {
                        let target = self
                            .power_mgr_scheme
                            .or(snap.power.active_guid)
                            .or_else(|| snap.power.schemes.first().map(|s| s.id));
                        if let Some(id) = target {
                            if self.power_mgr_loaded_for != Some(id) {
                                self.send(WorkerCommand::LoadPowerTree(id));
                            }
                        }
                    }
                }
            }
        });
        ui.add_space(12.0);

        if self.power_subtab == PowerSubTab::FullSchemeManager {
            self.render_rust_power_scheme_manager(ui, &snap);
            return;
        }
        if self.power_subtab == PowerSubTab::SchemeDiff {
            self.render_power_diff_tab(ui, &snap);
            return;
        }

        // Active Scheme + One-Click Exovance v2 / Arsenza / LLC Balanced
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        self.t("Активная схема", "Active Scheme"),
                        snap.power.active_name
                    ))
                    .size(16.0)
                    .family(semibold())
                    .strong()
                    .color(ACCENT_LAVENDER),
                );
                if let Some(guid) = snap.power.active_guid {
                    pill_badge(ui, &guid.to_string(), TEXT_MUTED);
                }
                if snap.power.hiberboot_enabled == Some(1) {
                    pill_badge(
                        ui,
                        self.t("Fast Startup (Hiberboot) ВКЛ", "Fast Startup ON"),
                        ACCENT_AMBER,
                    );
                }
            });

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !self.busy && !self.demo,
                        egui::Button::new(
                            RichText::new(self.t("Exovance v2", "Exovance v2"))
                                .family(semibold())
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(ACCENT_VIOLET),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ActivatePowerProfile(
                        PowerProfileChoice::ExovanceV2,
                    ));
                }
                if ui
                    .add_enabled(
                        !self.busy && !self.demo,
                        egui::Button::new("Exovance v2.3 (Arsenza)"),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ActivatePowerProfile(
                        PowerProfileChoice::Arsenza,
                    ));
                }
                if ui
                    .add_enabled(
                        !self.busy && !self.demo,
                        egui::Button::new("Balanced · CMD"),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ActivatePowerProfile(
                        PowerProfileChoice::LlcBalanced,
                    ));
                }
                if ui
                    .add_enabled(
                        !self.busy && !self.demo,
                        egui::Button::new(self.t("Панель Windows", "Windows Power CPL")),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::LaunchTool("power_cpl".into()));
                }
            });

            ui.add_space(8.);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t("Схемы из файлов", "Power plan files"))
                        .color(TEXT_SECONDARY),
                );
                for (title, choice) in [
                    ("LLC Balanced", PowerProfileChoice::FileBalanced),
                    ("LLC Ultimate", PowerProfileChoice::FileUltimate),
                ] {
                    if ui
                        .add_enabled(!self.busy && !self.demo, egui::Button::new(title))
                        .clicked()
                    {
                        self.send(WorkerCommand::ActivatePowerProfile(choice));
                    }
                }
            });
            if !snap.power.schemes.is_empty() {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(self.t(
                        "Установленные схемы в Windows:",
                        "Installed Windows Schemes:",
                    ))
                    .size(12.0)
                    .color(TEXT_SECONDARY),
                );
                ui.horizontal_wrapped(|ui| {
                    for s in &snap.power.schemes {
                        let btn = egui::Button::new(
                            RichText::new(if s.active {
                                format!("{}  ({})", s.name, self.t("активна", "active"))
                            } else {
                                s.name.clone()
                            })
                            .color(if s.active {
                                ACCENT_CYAN
                            } else {
                                TEXT_PRIMARY
                            }),
                        );
                        if ui
                            .add_enabled(!self.busy && !self.demo && !s.active, btn)
                            .clicked()
                        {
                            self.send(WorkerCommand::SwitchPowerScheme(s.id));
                        }
                    }
                });
            }
        });

        ui.add_space(12.0);

        // Live Exovance v2 Desktop Baseline Audit
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t("Сравнение с Exovance v2", "Comparison with Exovance v2"))
                        .size(16.)
                        .family(semibold()).strong(),
                );
                pill_badge(
                    ui,
                    &format!("{} / {}", snap.power.audit_passed, snap.power.audit_total),
                    ACCENT_LAVENDER,
                );
            });
            if let Some(error) = &snap.power.error {
                ui.colored_label(ACCENT_AMBER, error);
                return;
            }
            if let Some(guid) = snap.power.active_guid {
                ui.label(
                    RichText::new(self.t(
                        "Другие схемы могут отличаться. Применение заменит значения в активной схеме.",
                        "Other plans may differ. Applying overwrites settings in the active plan.",
                    ))
                    .color(TEXT_SECONDARY),
                );
                ui.add_space(4.);
                if ui
                    .add_enabled(
                        !self.busy && !self.demo && snap.power.audit_passed < snap.power.audit_total,
                        egui::Button::new(self.t("Применить параметры v2", "Apply v2 settings")),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyPowerBaseline(guid));
                }
                ui.add_space(8.);
                ui.separator();
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(self.t("Простой процессора", "Processor idle"))
                            .size(15.)
                            .family(semibold()).strong(),
                    );
                    let value = snap.power.idledisable_ac.map_or_else(|| "—".into(), |v| v.to_string());
                    pill_badge(ui, &format!("IDLEDISABLE  ·  AC {value}"), ACCENT_LAVENDER);
                });
                ui.label(
                    RichText::new(self.t(
                        "Запрет простоя может повысить нагрев и расход энергии. Обе кнопки меняют AC и DC.",
                        "Disabling idle may increase heat and power use. Both buttons affect AC and DC.",
                    ))
                    .color(TEXT_SECONDARY),
                );
                ui.add_space(4.);
                ui.horizontal_wrapped(|ui| {
                    for (value, label) in [
                        (0, self.t("Разрешить простой", "Allow idle")),
                        (1, self.t("Запретить простой", "Disable idle")),
                    ] {
                        if ui
                            .add_enabled(!self.busy && !self.demo, egui::Button::new(label))
                            .clicked()
                        {
                            self.send(WorkerCommand::SetPowerIdleDisable { scheme: guid, value });
                        }
                    }
                });
            }
            ui.add_space(8.0);
            for (idx, item) in snap.power.audit_items.iter().enumerate() {
                let bg = if idx % 2 == 0 { BG_CARD } else { BG_CARD_ALT };
                Frame::new()
                    .fill(bg)
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(
                                ui,
                                if item.ok {
                                    "OK"
                                } else if item.ac.is_none() || item.check_dc && item.dc.is_none() {
                                    self.t("Нет данных", "No data")
                                } else {
                                    self.t("Отличие", "Diff")
                                },
                                if item.ok { ACCENT_CYAN } else { ACCENT_AMBER },
                            );
                            ui.label(RichText::new(item.expectation).size(12.5));
                            ui.label(
                                RichText::new(format!("{}  {}", self.t("Цель", "Target"), item.expected_label))
                                    .monospace()
                                    .size(11.5)
                                    .color(ACCENT_LAVENDER),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "AC={} | DC={}",
                                    item.ac.map_or("—".into(), |v| v.to_string()),
                                    item.dc.map_or("—".into(), |v| v.to_string())
                                ))
                                .monospace()
                                .size(11.5)
                                .color(TEXT_SECONDARY),
                            );
                        });
                    });
            }
        });
    }

    fn render_power_diff_tab(&mut self, ui: &mut egui::Ui, snap: &FullPcSnapshot) {
        if snap.power.schemes.len() < 2 {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(self.t(
                        "В Windows найдена только одна схема питания — клонируйте или импортируйте схему в Rust Power Scheme Manager для сравнения.",
                        "Only one power scheme found in Windows — duplicate or import a scheme to compare.",
                    ))
                    .color(TEXT_SECONDARY),
                );
            });
            return;
        }
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t(
                        "Сравнить активную схему с другой (Diff AC/DC):",
                        "Compare Active Scheme Against Another (AC/DC Diff):",
                    ))
                    .size(14.5)
                    .family(semibold())
                    .strong()
                    .color(ACCENT_LAVENDER),
                );
                for s in &snap.power.schemes {
                    if Some(s.id) == snap.power.active_guid {
                        continue;
                    }
                    let selected = self.power_diff_target == Some(s.id);
                    if ui.selectable_label(selected, &s.name).clicked() {
                        self.power_diff_target = Some(s.id);
                        if let Some(active_id) = snap.power.active_guid {
                            self.send(WorkerCommand::ComparePowerSchemes {
                                id_a: active_id,
                                name_a: snap.power.active_name.clone(),
                                id_b: s.id,
                                name_b: s.name.clone(),
                            });
                        }
                    }
                }
            });
            if let Some(ref diff) = self.power_diff_text {
                ui.add_space(8.0);
                Frame::new()
                    .fill(BG_INPUT)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ScrollArea::vertical()
                            .id_salt("power_diff_scroll")
                            .max_height(460.0)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(diff)
                                        .monospace()
                                        .size(12.0)
                                        .color(TEXT_SECONDARY),
                                );
                            });
                    });
            }
        });
    }

    fn render_rust_power_scheme_manager(&mut self, ui: &mut egui::Ui, snap: &FullPcSnapshot) {
        let selected_scheme = self
            .power_mgr_scheme
            .filter(|id| snap.power.schemes.iter().any(|s| s.id == *id))
            .or(snap.power.active_guid)
            .or_else(|| snap.power.schemes.first().map(|s| s.id));

        let Some(scheme_id) = selected_scheme else {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(self.t(
                        "Схемы питания Windows не найдены.",
                        "No Windows power schemes found.",
                    ))
                    .color(ACCENT_AMBER),
                );
            });
            return;
        };

        if self.power_mgr_requested != Some(scheme_id)
            && self.power_mgr_loaded_for != Some(scheme_id)
            && !self.busy
        {
            self.send(WorkerCommand::LoadPowerTree(scheme_id));
        }

        let scheme_info = snap.power.schemes.iter().find(|s| s.id == scheme_id);
        let scheme_name = scheme_info
            .map(|s| s.name.clone())
            .unwrap_or_else(|| scheme_id.to_string());
        let is_active = scheme_info.is_some_and(|s| s.active);

        // Top Scheme Selector + Lifecycle Actions Card
        accent_card(ui, ACCENT_VIOLET, 108.0, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t("СХЕМА ДЛЯ РЕДАКТИРОВАНИЯ:", "TARGET SCHEME:"))
                        .size(11.5)
                        .family(semibold())
                        .strong()
                        .color(ACCENT_LAVENDER),
                );
                for s in &snap.power.schemes {
                    let is_sel = s.id == scheme_id;
                    let lbl = if s.active {
                        format!("{}  ({})", s.name, self.t("активна", "active"))
                    } else {
                        s.name.clone()
                    };
                    let mut btn = egui::Button::new(RichText::new(lbl).color(if is_sel {
                        Color32::WHITE
                    } else if s.active {
                        ACCENT_CYAN
                    } else {
                        TEXT_PRIMARY
                    }));
                    if is_sel {
                        btn = btn.fill(ACCENT_VIOLET);
                    }
                    if ui.add_enabled(!self.busy, btn).clicked() {
                        self.power_mgr_scheme = Some(s.id);
                        self.power_mgr_rename_buf = s.name.clone();
                        self.send(WorkerCommand::LoadPowerTree(s.id));
                    }
                }
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                pill_badge(ui, &scheme_id.to_string(), TEXT_MUTED);
                if is_active {
                    pill_badge(ui, self.t("АКТИВНАЯ", "ACTIVE"), ACCENT_CYAN);
                }
                if !is_active
                    && ui
                        .add_enabled(
                            !self.busy,
                            egui::Button::new(
                                RichText::new(self.t("Сделать активной", "Activate"))
                                    .family(semibold())
                                    .strong()
                                    .color(Color32::BLACK),
                            )
                            .fill(ACCENT_CYAN),
                        )
                        .clicked()
                {
                    self.send(WorkerCommand::SwitchPowerScheme(scheme_id));
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(self.t("Клонировать", "Duplicate")),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::DuplicatePowerScheme(scheme_id));
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(self.t("Экспорт .pow", "Export .pow")),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ExportPowerScheme {
                        scheme: scheme_id,
                        name: scheme_name.clone(),
                    });
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(
                            RichText::new(self.t(
                                "Раскрыть ВСЕ скрытые параметры (с бэкапом)",
                                "Unhide ALL Hidden Settings (with Backup)",
                            ))
                            .color(ACCENT_LAVENDER),
                        ),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::UnhideAllPowerSettings);
                }
                if !is_active {
                    let del_btn = egui::Button::new(
                        RichText::new(self.t("Удалить схему", "Delete Scheme"))
                            .color(ACCENT_CRIMSON),
                    )
                    .stroke(Stroke::new(1.0_f32, ACCENT_CRIMSON));
                    if ui.add_enabled(!self.busy, del_btn).clicked() {
                        self.send(WorkerCommand::DeletePowerScheme(scheme_id));
                    }
                }
            });

            ui.add_space(6.0);
            let rename_hint = self
                .t("Новое имя схемы...", "New scheme name...")
                .to_string();
            let import_hint = self
                .t("Путь к файлу .pow для импорта...", "Path to .pow file...")
                .to_string();
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.power_mgr_rename_buf)
                        .desired_width(210.0)
                        .hint_text(rename_hint),
                );
                if ui
                    .add_enabled(
                        !self.busy && !self.power_mgr_rename_buf.trim().is_empty(),
                        egui::Button::new(self.t("Переименовать", "Rename")),
                    )
                    .clicked()
                {
                    let new_name = self.power_mgr_rename_buf.trim().to_string();
                    self.send(WorkerCommand::RenamePowerScheme {
                        scheme: scheme_id,
                        new_name,
                    });
                }
                ui.separator();
                ui.add(
                    egui::TextEdit::singleline(&mut self.power_mgr_import_buf)
                        .desired_width(290.0)
                        .hint_text(import_hint),
                );
                if ui
                    .add_enabled(
                        !self.busy && !self.power_mgr_import_buf.trim().is_empty(),
                        egui::Button::new(self.t("Импорт .pow", "Import .pow")),
                    )
                    .clicked()
                {
                    let cleaned = self
                        .power_mgr_import_buf
                        .trim()
                        .trim_matches('"')
                        .to_string();
                    self.send(WorkerCommand::ImportPowerScheme(PathBuf::from(cleaned)));
                }
            });
        });

        ui.add_space(10.0);

        if self.power_mgr_loaded_for != Some(scheme_id) || self.power_mgr_tree.is_empty() {
            if !self.busy {
                ui.label(self.t(
                    "Параметры схемы недоступны.",
                    "Scheme settings unavailable.",
                ));
                if ui.button(self.t("Повторить", "Retry")).clicked() {
                    self.send(WorkerCommand::LoadPowerTree(scheme_id));
                }
                return;
            }
            card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spinner();
                    ui.label(
                        RichText::new(self.t(
                            "Загрузка всех подгрупп и скрытых параметров из powrprof.dll...",
                            "Loading all subgroups & hidden power settings from powrprof.dll...",
                        ))
                        .color(ACCENT_LAVENDER),
                    );
                });
            });
            return;
        }

        // Search + Visibility Filter + Subgroup Chips
        let total_all: usize = self.power_mgr_tree.iter().map(|s| s.settings.len()).sum();
        let hidden_all: usize = self
            .power_mgr_tree
            .iter()
            .flat_map(|s| s.settings.iter())
            .filter(|st| st.hidden == Some(true))
            .count();

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let search_hint = self
                .t(
                    "Поиск (IDLEDISABLE, USB, NVMe, Boost, Parking, GUID...)",
                    "Search (IDLEDISABLE, USB, NVMe, Boost, GUID...)",
                )
                .to_string();
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.power_mgr_search)
                        .desired_width(300.0)
                        .hint_text(search_hint),
                );
                ui.separator();
                for (vf, ru_l, en_l) in [
                    (
                        PowerVisFilter::All,
                        format!("Все ({total_all})"),
                        format!("All ({total_all})"),
                    ),
                    (
                        PowerVisFilter::HiddenOnly,
                        format!("Скрытые ({hidden_all})"),
                        format!("Hidden ({hidden_all})"),
                    ),
                    (
                        PowerVisFilter::VisibleOnly,
                        format!("Видимые ({})", total_all.saturating_sub(hidden_all)),
                        format!("Visible ({})", total_all.saturating_sub(hidden_all)),
                    ),
                ] {
                    let lbl = if self.ru { ru_l } else { en_l };
                    if ui
                        .selectable_label(self.power_mgr_vis_filter == vf, lbl)
                        .clicked()
                    {
                        self.power_mgr_vis_filter = vf;
                    }
                }
            });

            ui.add_space(6.0);
            let cur_sg_label = self
                .power_mgr_subgroup
                .and_then(|id| {
                    self.power_mgr_tree
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| format!("{} ({})", s.name, s.settings.len()))
                })
                .unwrap_or_else(|| {
                    format!("{} ({total_all})", self.t("Все подгруппы", "All Subgroups"))
                });
            let sg_chips: Vec<(Uuid, String, usize)> = self
                .power_mgr_tree
                .iter()
                .map(|sg| (sg.id, sg.name.clone(), sg.settings.len()))
                .collect();
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t("Подгруппа:", "Subgroup:"))
                        .size(12.5)
                        .family(semibold())
                        .strong()
                        .color(ACCENT_LAVENDER),
                );
                egui::ComboBox::from_id_salt("rust_psm_subgroup_combo")
                    .width(330.0)
                    .selected_text(cur_sg_label)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(
                                self.power_mgr_subgroup.is_none(),
                                format!(
                                    "{} ({total_all})",
                                    self.t("Все подгруппы", "All Subgroups")
                                ),
                            )
                            .clicked()
                        {
                            self.power_mgr_subgroup = None;
                        }
                        for (sg_id, sg_name, cnt) in &sg_chips {
                            if ui
                                .selectable_label(
                                    self.power_mgr_subgroup == Some(*sg_id),
                                    format!("{sg_name} ({cnt})"),
                                )
                                .clicked()
                            {
                                self.power_mgr_subgroup = Some(*sg_id);
                            }
                        }
                    });
                for &(quick_id, quick_ru) in &[
                    (power_manager::SUB_PROCESSOR, "Процессор"),
                    (power_manager::SUB_USB, "USB"),
                    (power_manager::SUB_DISK, "NVMe / Диск"),
                    (power_manager::SUB_INTSTEER, "Прерывания"),
                    (power_manager::SUB_VIDEO, "Экран"),
                ] {
                    if let Some((_, _, cnt)) = sg_chips.iter().find(|(id, _, _)| *id == quick_id) {
                        if ui
                            .selectable_label(
                                self.power_mgr_subgroup == Some(quick_id),
                                format!("{quick_ru} ({cnt})"),
                            )
                            .clicked()
                        {
                            self.power_mgr_subgroup = if self.power_mgr_subgroup == Some(quick_id) {
                                None
                            } else {
                                Some(quick_id)
                            };
                        }
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            let q = self.power_mgr_search.trim().to_lowercase();

            let mut matched_rows = Vec::new();
            for sg in &self.power_mgr_tree {
                if let Some(sel_sg) = self.power_mgr_subgroup {
                    if sg.id != sel_sg {
                        continue;
                    }
                }
                for st in &sg.settings {
                    match self.power_mgr_vis_filter {
                        PowerVisFilter::All => {}
                        PowerVisFilter::HiddenOnly => {
                            if st.hidden != Some(true) {
                                continue;
                            }
                        }
                        PowerVisFilter::VisibleOnly => {
                            if st.hidden == Some(true) {
                                continue;
                            }
                        }
                    }
                    if !q.is_empty() {
                        let hit = st.name.to_lowercase().contains(&q)
                            || st.description.to_lowercase().contains(&q)
                            || sg.name.to_lowercase().contains(&q)
                            || st.setting.to_string().contains(&q);
                        if !hit {
                            continue;
                        }
                    }
                    matched_rows.push((sg.id, &sg.name, st));
                }
            }

            ui.label(
                RichText::new(format!(
                    "{}: {} / {}",
                    self.t("Показано параметров", "Showing settings"),
                    matched_rows.len(),
                    total_all
                ))
                .size(12.0)
                .color(TEXT_MUTED),
            );
            ui.add_space(4.0);

            let mut pending_write: Option<WorkerCommand> = None;
            let mut pending_vis: Option<WorkerCommand> = None;
            let ru = self.ru;
            let busy = self.busy;

            ScrollArea::vertical()
                .id_salt("rust_power_mgr_settings_scroll")
                .max_height(430.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (idx, (sg_id, sg_name, st)) in matched_rows.iter().enumerate() {
                        let bg = if idx % 2 == 0 { BG_CARD } else { BG_CARD_ALT };
                        let key = (*sg_id, st.setting);
                        let draft = self.power_mgr_drafts.entry(key).or_insert((st.ac, st.dc));
                        let dirty = draft.0 != st.ac || draft.1 != st.dc;

                        Frame::new()
                            .fill(bg)
                            .stroke(if dirty {
                                Stroke::new(1.0_f32, ACCENT_VIOLET)
                            } else {
                                Stroke::NONE
                            })
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(&st.name)
                                            .size(13.0)
                                            .family(semibold())
                                            .strong(),
                                    )
                                    .on_hover_text(format!(
                                        "{}\nПодгруппа: {sg_name}\nGUID: {}",
                                        if st.description.is_empty() {
                                            "Нет описания"
                                        } else {
                                            &st.description
                                        },
                                        st.setting
                                    ));
                                    pill_badge(ui, sg_name, TEXT_MUTED);
                                    if let Some(is_hidden) = st.hidden {
                                        let vis_lbl = if is_hidden {
                                            if ru {
                                                "СКРЫТЫЙ (показать)"
                                            } else {
                                                "HIDDEN (unhide)"
                                            }
                                        } else if ru {
                                            "ВИДИМЫЙ (скрыть)"
                                        } else {
                                            "VISIBLE (hide)"
                                        };
                                        let vis_col =
                                            if is_hidden { ACCENT_AMBER } else { ACCENT_CYAN };
                                        if ui
                                            .add_enabled(
                                                !busy,
                                                egui::Button::new(
                                                    RichText::new(vis_lbl)
                                                        .size(10.5)
                                                        .color(vis_col),
                                                )
                                                .small(),
                                            )
                                            .clicked()
                                        {
                                            pending_vis =
                                                Some(WorkerCommand::SetPowerSettingVisibility {
                                                    scheme: scheme_id,
                                                    subgroup: *sg_id,
                                                    setting: st.setting,
                                                    visible: is_hidden,
                                                });
                                        }
                                    }
                                });

                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    // AC Editor
                                    ui.label(
                                        RichText::new("AC (Сеть):")
                                            .size(12.0)
                                            .color(ACCENT_LAVENDER),
                                    );
                                    render_power_value_editor(
                                        ui,
                                        ("ac", *sg_id, st.setting),
                                        &st.kind,
                                        &mut draft.0,
                                    );

                                    ui.add_space(8.0);
                                    // DC Editor
                                    ui.label(
                                        RichText::new("DC (Батарея):")
                                            .size(12.0)
                                            .color(TEXT_SECONDARY),
                                    );
                                    render_power_value_editor(
                                        ui,
                                        ("dc", *sg_id, st.setting),
                                        &st.kind,
                                        &mut draft.1,
                                    );

                                    ui.horizontal_wrapped(|ui| {
                                        let apply_lbl =
                                            if ru { "Применить" } else { "Apply" };
                                        let mut apply_btn = egui::Button::new(
                                            RichText::new(apply_lbl)
                                                .size(12.0)
                                                .family(semibold())
                                                .strong()
                                                .color(if dirty {
                                                    Color32::WHITE
                                                } else {
                                                    TEXT_PRIMARY
                                                }),
                                        );
                                        if dirty {
                                            apply_btn = apply_btn.fill(ACCENT_VIOLET);
                                        }
                                        if ui.add_enabled(!busy && dirty, apply_btn).clicked() {
                                            pending_write =
                                                Some(WorkerCommand::WritePowerSetting {
                                                    previous: (st.ac, st.dc),
                                                    scheme: scheme_id,
                                                    subgroup: *sg_id,
                                                    setting: st.setting,
                                                    name: st.name.clone(),
                                                    ac: draft.0.filter(|v| Some(*v) != st.ac),
                                                    dc: draft.1.filter(|v| Some(*v) != st.dc),
                                                });
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                });

            if let Some(cmd) = pending_write {
                self.send(cmd);
            } else if let Some(cmd) = pending_vis {
                self.send(cmd);
            }
        });
    }

    fn render_network(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,self.tab,
            self.t("Проводная сеть", "Ethernet"),
            self.t(
                "Проверьте адаптер, версию драйвера и параметры сети. Параметры NDIS влияют на все подключения.",
                "Review the adapter, driver and settings. NDIS settings apply system-wide.",
            ),
        );
        ui.add_space(10.0);

        if snap.network_adapters.is_empty() {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(self.t(
                        "Физические проводные Ethernet-адаптеры не обнаружены (возможно, ПК работает по Wi-Fi).",
                        "No physical wired Ethernet adapters found.",
                    ))
                    .color(ACCENT_AMBER),
                );
            });
            return;
        }

        if snap.network_adapters.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                for (i, n) in snap.network_adapters.iter().enumerate() {
                    let kind = if n.adapter.is_usb_or_rndis {
                        "USB/RNDIS"
                    } else {
                        "Ethernet"
                    };
                    if ui
                        .selectable_label(
                            self.selected_nic_idx == i,
                            format!(
                                "{} [{} · {}]",
                                n.adapter.driver_desc, kind, n.adapter.subkey_index
                            ),
                        )
                        .clicked()
                    {
                        self.net_mode = NetworkMode::OriginalLlc;
                        self.selected_nic_idx = i;
                        self.net_search.clear();
                    }
                }
            });
            ui.add_space(6.0);
        }

        let nic =
            &snap.network_adapters[self.selected_nic_idx.min(snap.network_adapters.len() - 1)];

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                draw_hw_icon(ui, HwIcon::Network, 22., ACCENT_CYAN);
                ui.label(
                    RichText::new(&nic.adapter.driver_desc)
                        .family(semibold())
                        .strong()
                        .size(17.),
                );
                pill_badge(
                    ui,
                    stack_hint(nic.adapter.driver_stack, self.ru),
                    ACCENT_CYAN,
                );
            });
            ui.label(
                RichText::new(format!(
                    "{}  {}    ·    {}    ·    {}",
                    self.t("Драйвер", "Driver"),
                    nic.adapter.driver_version.as_deref().unwrap_or("—"),
                    nic.adapter.driver_date.as_deref().unwrap_or("—"),
                    nic.adapter.provider_name.as_deref().unwrap_or("—")
                ))
                .color(TEXT_SECONDARY),
            );
            ui.collapsing(
                self.t("Сведения о драйвере", "Driver details"),
                |ui| {
                    ui.monospace(format!(
                        "{}    ·    {}    ·    {}",
                        nic.adapter.service,
                        nic.adapter.sys_file.as_deref().unwrap_or("—"),
                        nic.adapter.inf_path.as_deref().unwrap_or("—")
                    ));
                    ui.monospace(format!("HKLM\\{}", nic.adapter.class_subkey));
                },
            );
        });
        if nic.adapter.is_usb_or_rndis {
            ui.colored_label(
                ACCENT_AMBER,
                self.t(
                    "USB и RNDIS доступны только для просмотра.",
                    "USB and RNDIS adapters are read-only.",
                ),
            );
            return;
        }
        ui.add_space(12.);
        ui.label(
            RichText::new(self.t("Совпадения с профилями", "Preset matches"))
                .size(15.)
                .family(semibold())
                .strong(),
        );
        let metrics = [
            (self.t("EEE отключено", "EEE off"), nic.green_eee_summary),
            (
                self.t("Экономия выкл.", "Power saving off"),
                nic.powersaving_summary,
            ),
            ("LLC CMD", nic.original_llc_summary),
            (
                self.t("RSC / USO вкл.", "RSC / USO on"),
                nic.rsc_uso_on_summary,
            ),
        ];
        responsive_columns(ui, 4, |index, cell| {
            let (title, summary) = metrics[index];
            net_metric_card(cell, title, summary.applied, summary.total);
        });
        ui.add_space(12.);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.t("Профиль адаптера", "Adapter preset"))
                    .size(17.)
                    .family(semibold())
                    .strong(),
            );
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                for (mode, label) in [
                    (NetworkMode::OriginalLlc, "LLC CMD"),
                    (
                        NetworkMode::PowersavingOff,
                        self.t("Энергосбережение", "Power saving"),
                    ),
                ] {
                    if ui.selectable_label(self.net_mode == mode, label).clicked() {
                        self.net_mode = mode;
                        self.net_search.clear();
                    }
                }
            });
            let (label,desc,rows,summary)=match self.net_mode {
                        NetworkMode::OriginalLlc=>(
                            "LLC CMD",
                            self.t(
                                "Задаёт буферы 4096, включает RSS, RSC и USO. Меняет общие параметры NDIS и сохраняет настройки питания.",
                                "Sets buffers to 4096 and enables RSS, RSC and USO. Includes shared NDIS settings. Keeps existing power options.",
                            ),
                            &nic.original_llc_rows,nic.original_llc_summary,
                        ),
                        NetworkMode::PowersavingOff=>(
                            self.t("без энергосбережения","power saving off"),
                            self.t(
                                "Отключает энергосбережение и Wake-on-LAN. Сохраняет текущие параметры буферов и разгрузки процессора.",
                                "Disables power saving and Wake-on-LAN. Keeps current buffer and offload settings.",
                            ),
                            &nic.powersaving_rows,nic.powersaving_summary,
                        ),
                        NetworkMode::ModerationOff | NetworkMode::ModerationOn | NetworkMode::Revert=>return,
                    };
            ui.add_space(6.);
            ui.label(RichText::new(desc).size(13.5).color(TEXT_SECONDARY));
            ui.add_space(8.);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !self.busy && !self.demo && summary.total > 0 && summary.access_denied == 0,
                        egui::Button::new(format!("{} · {label}", self.t("Применить", "Apply")))
                            .fill(ACCENT_VIOLET),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyNetwork {
                        expected_adapter: nic.adapter.clone(),
                        mode: self.net_mode,
                    });
                }
                ui.label(
                    RichText::new(format!(
                        "{}  {} / {}",
                        self.t("Совпало", "Matched"),
                        summary.applied,
                        summary.total
                    ))
                    .color(ACCENT_LAVENDER),
                );
                if ui
                    .link(if self.net_show_keys {
                        self.t("Скрыть значения", "Hide values")
                    } else {
                        self.t("Значения", "Values")
                    })
                    .clicked()
                {
                    self.net_show_keys = !self.net_show_keys;
                }
            });
            if summary.access_denied > 0 {
                ui.colored_label(
                    ACCENT_AMBER,
                    format!(
                        "{}  {}",
                        self.t("Не удалось прочитать", "Unreadable"),
                        summary.access_denied
                    ),
                );
            }
            if self.net_show_keys {
                ui.add_space(6.);
                let hint = self.t("Поиск по имени параметра", "Search settings");
                ui.add(
                    egui::TextEdit::singleline(&mut self.net_search)
                        .hint_text(hint)
                        .desired_width(310.),
                );
                let q = self.net_search.trim().to_lowercase();
                let filtered: Vec<_> = rows
                    .iter()
                    .filter(|row| row.name.to_lowercase().contains(&q))
                    .cloned()
                    .collect();
                if filtered.is_empty() {
                    ui.label(self.t("Ничего не найдено", "No matches"));
                } else {
                    ui.push_id((label, &nic.adapter.class_subkey, &q), |ui| {
                        render_audit_mini_table(ui, &filtered, self.ru)
                    });
                }
            }
        });
        ui.add_space(12.);
        ui.vertical(|ui| {
            if ui.button(self.t("Открыть резервные копии", "View backups")).clicked() {
                self.tab = NavTab::Recovery;
            }
            ui.collapsing(
                self.t("Удаление параметров", "Delete settings"),
                |ui| {
                    ui.label(self.t(
                        "Удаляет параметры адаптера и NDIS, в том числе заданные драйвером до запуска Studio.",
                        "Deletes adapter and NDIS settings, including values created by the driver before Studio ran.",
                    ));
                    if ui
                        .add_enabled(
                            !self.busy && !self.demo,
                            egui::Button::new(
                                RichText::new(self.t("Удалить параметры", "Delete settings")).color(ACCENT_CRIMSON),
                            ),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::ApplyNetwork {
                            expected_adapter: nic.adapter.clone(),
                            mode: NetworkMode::Revert,
                        });
                    }
                },
            );
        });
    }

    fn render_services(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.tab,
            self.t("Службы Windows", "Windows services"),
            self.t(
                "Здесь показан тип запуска службы. Текущее состояние процесса может отличаться.",
                "Startup type may differ from the current running state.",
            ),
        );
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.t("Наборы служб", "Service presets"))
                    .size(16.)
                    .family(semibold())
                    .strong(),
            );
            ui.label(
                RichText::new(self.t(
                    "Изменятся только доступные службы. Могут перестать работать печать и поиск.",
                    "Only detected services are included. Printing and search may stop working.",
                ))
                .size(13.)
                .color(ACCENT_AMBER),
            );
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                for (name, mut ops) in [
                    (
                        self.t("Отключить · Exovance", "Disable · Exovance"),
                        tweaks::services_safe_disable_ops(),
                    ),
                    (
                        self.t("Отключить · LLC", "Disable · LLC"),
                        tweaks::services_full_disable_ops(),
                    ),
                    (
                        self.t("Типы запуска LLC", "LLC startup types"),
                        tweaks::services_restore_defaults_ops(),
                    ),
                ] {
                    ops.retain(|op| {
                        let svc_name = op.subkey.rsplit('\\').next().unwrap_or("");
                        !svc_name.eq_ignore_ascii_case("luafv")
                            && snap
                                .services
                                .iter()
                                .any(|svc| svc.current_start.is_some() && svc.name == svc_name)
                    });
                    if ui
                        .add_enabled(
                            !self.busy && !self.demo && !ops.is_empty(),
                            egui::Button::new(format!("{name} ({})", ops.len())),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::ApplyOps {
                            title: name.into(),
                            ops,
                        });
                    }
                }
            });
            ui.add_space(10.0);
            for (idx, svc) in snap.services.iter().enumerate() {
                let bg = if idx % 2 == 0 { BG_CARD } else { BG_CARD_ALT };
                Frame::new()
                    .fill(bg)
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.add_sized(
                                [230.0, 18.0],
                                egui::Label::new(RichText::new(svc.name).monospace().size(12.5)),
                            );
                            if svc.in_safe_list {
                                pill_badge(ui, "Exovance + LLC", ACCENT_LAVENDER);
                            } else {
                                pill_badge(ui, "LLC", TEXT_MUTED);
                            }
                            let cur_lbl =
                                ServiceStateRow::start_mode_label(svc.current_start, self.ru);
                            let col = match svc.current_start {
                                Some(4) => ACCENT_CYAN,
                                None => TEXT_MUTED,
                                _ => ACCENT_AMBER,
                            };
                            pill_badge(ui, cur_lbl, col);
                            ui.label(
                                RichText::new(format!(
                                    "LLC  {}",
                                    ServiceStateRow::start_mode_label(
                                        Some(svc.default_start),
                                        self.ru
                                    )
                                ))
                                .size(11.5)
                                .color(TEXT_MUTED),
                            );

                            if svc.name.eq_ignore_ascii_case("luafv") {
                                pill_badge(
                                    ui,
                                    self.t("Защищено (UAC)", "Protected (UAC)"),
                                    ACCENT_LAVENDER,
                                );
                            } else {
                                let subkey =
                                    format!(r"SYSTEM\CurrentControlSet\Services\{}", svc.name);
                                if svc.current_start == Some(4) {
                                    if ui
                                        .add_enabled(
                                            !self.busy && !self.demo,
                                            egui::Button::new(
                                                self.t("Вернуть по LLC", "Restore LLC"),
                                            )
                                            .small(),
                                        )
                                        .clicked()
                                    {
                                        self.send(WorkerCommand::ApplyOps {
                                            title: format!(
                                                "Service {} -> {}",
                                                svc.name, svc.default_start
                                            ),
                                            ops: vec![RegEntrySpec::dword(
                                                Hive::Hklm,
                                                subkey,
                                                "Start",
                                                svc.default_start,
                                                false,
                                            )],
                                        });
                                    }
                                } else if svc.current_start.is_some()
                                    && ui
                                        .add_enabled(
                                            !self.busy && !self.demo,
                                            egui::Button::new(
                                                self.t("Отключить (4)", "Disable (4)"),
                                            )
                                            .small(),
                                        )
                                        .clicked()
                                {
                                    self.send(WorkerCommand::ApplyOps {
                                        title: format!("Service {} -> Disabled (4)", svc.name),
                                        ops: vec![RegEntrySpec::dword(
                                            Hive::Hklm,
                                            subkey,
                                            "Start",
                                            4,
                                            false,
                                        )],
                                    });
                                }
                            }
                        });
                    });
            }
        });
    }

    fn render_recovery(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.tab,
            self.t("Восстановление", "Recovery"),
            self.t(
                "Выберите копию реестра и проверьте список значений перед откатом.",
                "Choose a registry backup and review its contents before restoring.",
            ),
        );
        ui.add_space(10.0);

        if snap.backups.is_empty() {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(self.t(
                        "Резервных копий пока нет. Они создаются автоматически при первом применении любого твика.",
                        "No backups yet. Snapshots are created automatically on your first applied tweak.",
                    ))
                    .color(TEXT_SECONDARY),
                );
            });
            return;
        }

        responsive_columns(ui, 2, |index, cell| {
            if index == 0 {
                card_frame().show(cell, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!(
                            "{} ({})",
                            self.t("Сохранённые снимки", "Saved Snapshots"),
                            snap.backups.len()
                        ))
                        .family(semibold())
                        .strong()
                        .color(ACCENT_LAVENDER),
                    );
                    ui.add_space(6.0);
                    ScrollArea::vertical()
                        .id_salt("backup_list_scroll")
                        .max_height(460.0)
                        .show(ui, |ui| {
                            for b in &snap.backups {
                                let selected = self.selected_backup_path.as_ref() == Some(&b.path);
                                let resp = Frame::new()
                                    .fill(if selected { BG_CARD_ALT } else { BG_CARD })
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if selected { ACCENT_VIOLET } else { BORDER },
                                    ))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(&b.title)
                                                .family(semibold())
                                                .strong()
                                                .size(13.0),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {} ключей",
                                                b.created_at, b.entry_count
                                            ))
                                            .monospace()
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                        );
                                    })
                                    .response
                                    .interact(Sense::click());
                                if resp.clicked() {
                                    self.selected_backup_path = Some(b.path.clone());
                                    self.selected_backup_preview =
                                        registry::read_backup_snapshot(&b.path).ok();
                                }
                                ui.add_space(4.0);
                            }
                        });
                });
            }

            if index == 1 {
                card_frame().show(cell, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(preview) = self.selected_backup_preview.clone() {
                        if preview.version == 1 {
                            ui.colored_label(
                                ACCENT_AMBER,
                                self.t(
                                    "Старая копия без проверки последующих изменений.",
                                    "Legacy backup without conflict detection.",
                                ),
                            );
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&preview.title).size(15.0).family(semibold()).strong());
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .add_enabled(
                                        !self.busy,
                                        egui::Button::new(
                                            RichText::new(self.t("Восстановить снимок", "Restore Snapshot"))
                                                .family(semibold()).strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(ACCENT_VIOLET),
                                    )
                                    .clicked()
                                {
                                    self.send(WorkerCommand::RestoreBackup(preview.clone()));
                                }
                            });
                        });
                        ui.label(
                            RichText::new(format!("{} · {} записей", preview.created_at, preview.entries.len()))
                                .monospace()
                                .size(11.5)
                                .color(TEXT_SECONDARY),
                        );
                        ui.add_space(8.0);
                        ScrollArea::vertical()
                            .id_salt("backup_preview_scroll")
                            .max_height(410.0)
                            .show(ui, |ui| {
                                for e in &preview.entries {
                                    let restore_str = match &e.previous {
                                        Some(val) => format!("-> {}", val.display_short()),
                                        None => {
                                            self.t("-> УДАЛИТЬ (ключа не было)", "-> DELETE (did not exist)").into()
                                        }
                                    };
                                    ui.label(
                                        RichText::new(format!(
                                            "{}\\{} :: {}  {}",
                                            e.hive.as_prefix(),
                                            e.subkey,
                                            e.name,
                                            restore_str
                                        ))
                                        .monospace()
                                        .size(11.0)
                                        .color(TEXT_SECONDARY),
                                    );
                                }
                            });
                    } else {
                        ui.label(
                            RichText::new(self.t(
                                "Выберите резервную копию слева, чтобы увидеть точный список изменений перед откатом.",
                                "Select a backup on the left to inspect exact changes before restoring.",
                            ))
                            .color(TEXT_MUTED),
                        );
                    }
                });
            }
        });
    }
}

fn draw_exovance_emblem(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let point = |x: f32, y: f32| rect.min + Vec2::new(x, y) * (size / 32.);
    for (points, color) in [
        ([(1., 5.), (9., 5.), (18., 16.), (10., 16.)], Color32::WHITE),
        (
            [(10., 16.), (18., 16.), (9., 27.), (1., 27.)],
            ACCENT_LAVENDER,
        ),
        (
            [(23., 5.), (31., 5.), (21., 16.), (17., 11.)],
            ACCENT_LAVENDER,
        ),
        (
            [(17., 21.), (21., 16.), (31., 27.), (23., 27.)],
            Color32::from_rgb(157, 119, 252),
        ),
    ] {
        p.add(egui::Shape::convex_polygon(
            points.into_iter().map(|(x, y)| point(x, y)).collect(),
            color,
            Stroke::NONE,
        ));
    }
}

#[derive(Debug, Clone, Copy)]
enum HwIcon {
    Cpu,
    Gpu,
    Network,
    Power,
}

fn draw_hw_icon(ui: &mut egui::Ui, icon: HwIcon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let s = Stroke::new(1.5_f32, color);
    match icon {
        HwIcon::Cpu => {
            let core = rect.shrink(size * 0.24);
            p.rect_stroke(core, CornerRadius::same(2), s, egui::StrokeKind::Inside);
            let inner = rect.shrink(size * 0.38);
            p.rect_filled(
                inner,
                CornerRadius::same(1),
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 140),
            );
            for offset in [-0.22_f32, 0.22_f32] {
                let dx = size * offset;
                let dy = size * offset;
                p.line_segment(
                    [
                        egui::pos2(c.x + dx, rect.top() + 1.0),
                        egui::pos2(c.x + dx, core.top()),
                    ],
                    s,
                );
                p.line_segment(
                    [
                        egui::pos2(c.x + dx, core.bottom()),
                        egui::pos2(c.x + dx, rect.bottom() - 1.0),
                    ],
                    s,
                );
                p.line_segment(
                    [
                        egui::pos2(rect.left() + 1.0, c.y + dy),
                        egui::pos2(core.left(), c.y + dy),
                    ],
                    s,
                );
                p.line_segment(
                    [
                        egui::pos2(core.right(), c.y + dy),
                        egui::pos2(rect.right() - 1.0, c.y + dy),
                    ],
                    s,
                );
            }
        }
        HwIcon::Gpu => {
            let body = egui::Rect::from_center_size(c, Vec2::new(size * 0.88, size * 0.56));
            p.rect_stroke(body, CornerRadius::same(3), s, egui::StrokeKind::Inside);
            p.circle_stroke(egui::pos2(c.x - size * 0.16, c.y), size * 0.16, s);
            p.circle_stroke(egui::pos2(c.x + size * 0.18, c.y), size * 0.14, s);
        }
        HwIcon::Network => {
            let port = rect.shrink(size * 0.16);
            p.rect_stroke(port, CornerRadius::same(3), s, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(c.x - 3.0, port.top() + 3.0),
                    egui::pos2(c.x - 3.0, c.y),
                ],
                s,
            );
            p.line_segment([egui::pos2(c.x, port.top() + 3.0), egui::pos2(c.x, c.y)], s);
            p.line_segment(
                [
                    egui::pos2(c.x + 3.0, port.top() + 3.0),
                    egui::pos2(c.x + 3.0, c.y),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - 3.0, port.bottom() - 3.0),
                    egui::pos2(c.x + 3.0, port.bottom() - 3.0),
                ],
                s,
            );
        }
        HwIcon::Power => {
            let pts = vec![
                egui::pos2(c.x + size * 0.08, rect.top() + 1.5),
                egui::pos2(c.x - size * 0.28, c.y + 1.0),
                egui::pos2(c.x + size * 0.02, c.y + 1.0),
                egui::pos2(c.x - size * 0.08, rect.bottom() - 1.5),
                egui::pos2(c.x + size * 0.28, c.y - 1.0),
                egui::pos2(c.x - size * 0.02, c.y - 1.0),
            ];
            p.add(egui::Shape::closed_line(pts, s));
        }
    }
}

fn draw_nav_icon(ui: &mut egui::Ui, tab: NavTab, size: f32, color: Color32) {
    match tab {
        NavTab::Hardware
        | NavTab::Games
        | NavTab::Look
        | NavTab::Experiments
        | NavTab::System
        | NavTab::Details
        | NavTab::Wizard => studio_pages::nav_symbol(ui, tab, size, color),
        NavTab::GpuStudio => draw_hw_icon(ui, HwIcon::Gpu, size, color),
        NavTab::Power => draw_hw_icon(ui, HwIcon::Power, size, color),
        NavTab::Network => draw_hw_icon(ui, HwIcon::Network, size, color),
        NavTab::WindowsKernel => draw_hw_icon(ui, HwIcon::Cpu, size, color),
        NavTab::Dashboard => {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            let p = ui.painter();
            let s = Stroke::new(1.4_f32, color);
            let gap = 2.0;
            let cell = (size - gap * 3.0) * 0.5;
            for gx in 0..2 {
                for gy in 0..2 {
                    let min = egui::pos2(
                        rect.left() + gap + (gx as f32) * (cell + gap),
                        rect.top() + gap + (gy as f32) * (cell + gap),
                    );
                    p.rect_stroke(
                        egui::Rect::from_min_size(min, Vec2::splat(cell)),
                        CornerRadius::same(2),
                        s,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        NavTab::Services => {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            let p = ui.painter();
            let s = Stroke::new(1.5_f32, color);
            for row in [0.25_f32, 0.52_f32, 0.78_f32] {
                let y = rect.top() + size * row;
                p.line_segment(
                    [
                        egui::pos2(rect.left() + 2.0, y),
                        egui::pos2(rect.right() - 2.0, y),
                    ],
                    s,
                );
            }
        }
        NavTab::Maintenance => {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            let p = ui.painter();
            let s = Stroke::new(1.5_f32, color);
            p.rect_stroke(
                rect.shrink(1.5),
                CornerRadius::same(3),
                s,
                egui::StrokeKind::Inside,
            );
            p.line_segment(
                [
                    egui::pos2(rect.left() + 4.0, rect.top() + 5.0),
                    egui::pos2(rect.center().x, rect.center().y),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(rect.center().x, rect.center().y),
                    egui::pos2(rect.left() + 4.0, rect.bottom() - 5.0),
                ],
                s,
            );
            p.line_segment(
                [
                    egui::pos2(rect.center().x + 1.0, rect.bottom() - 5.0),
                    egui::pos2(rect.right() - 4.0, rect.bottom() - 5.0),
                ],
                s,
            );
        }
        NavTab::Recovery => {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            let p = ui.painter();
            let s = Stroke::new(1.5_f32, color);
            p.circle_stroke(rect.center(), size * 0.38, s);
            p.line_segment(
                [
                    rect.center(),
                    egui::pos2(rect.center().x, rect.top() + size * 0.25),
                ],
                s,
            );
            p.line_segment(
                [
                    rect.center(),
                    egui::pos2(rect.center().x + size * 0.22, rect.center().y + size * 0.1),
                ],
                s,
            );
        }
    }
}

fn draw_progress_ring(ui: &mut egui::Ui, size: f32, ratio: f32, color: Color32, center_txt: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let radius = size * 0.42;
    let thickness = 6.0_f32;
    p.circle_stroke(c, radius, Stroke::new(thickness, BG_INPUT));
    let clamped = ratio.clamp(0.0, 1.0);
    if clamped > 0.001 {
        let steps = ((clamped * 96.0).ceil() as usize).max(2);
        let start = -std::f32::consts::FRAC_PI_2;
        let sweep = clamped * std::f32::consts::TAU;
        let pts: Vec<egui::Pos2> = (0..=steps)
            .map(|i| {
                let a = start + sweep * (i as f32 / steps as f32);
                egui::pos2(c.x + radius * a.cos(), c.y + radius * a.sin())
            })
            .collect();
        p.add(egui::Shape::line(pts, Stroke::new(thickness, color)));
    }
    p.text(
        c,
        egui::Align2::CENTER_CENTER,
        center_txt,
        FontId::new(size * 0.24, semibold()),
        TEXT_PRIMARY,
    );
}

fn render_driver_column(
    ui: &mut egui::Ui,
    header: &str,
    accent: Color32,
    drivers: &[inspector::SystemDriverEntry],
) {
    card_alt_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(header)
                .size(11.0)
                .family(semibold())
                .strong()
                .color(accent),
        );
        ui.add_space(4.0);
        if drivers.is_empty() {
            ui.label(RichText::new("—").size(12.0).color(TEXT_MUTED));
        } else {
            for d in drivers {
                ui.add(
                    egui::Label::new(
                        RichText::new(&d.name)
                            .size(12.5)
                            .family(semibold())
                            .strong(),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "v{} · {} · {}",
                            d.version.as_deref().unwrap_or("—"),
                            d.date.as_deref().unwrap_or("—"),
                            d.sys_file
                                .as_deref()
                                .or(d.inf_path.as_deref())
                                .unwrap_or("—")
                        ))
                        .monospace()
                        .size(11.0)
                        .color(TEXT_SECONDARY),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
            }
        }
    });
}

fn responsive_columns(
    ui: &mut egui::Ui,
    count: usize,
    mut render: impl FnMut(usize, &mut egui::Ui),
) {
    let n = match count {
        4 if ui.available_width() < 760. => 2,
        3 if ui.available_width() < 900. => 1,
        2 if ui.available_width() < 700. => 1,
        _ => count,
    };
    for start in (0..count).step_by(n) {
        ui.columns(n, |cols| {
            for (offset, cell) in cols.iter_mut().enumerate() {
                render(start + offset, cell);
            }
        });
    }
}

fn stack_hint(stack: network::DriverStack, ru: bool) -> &'static str {
    if stack == network::DriverStack::Unknown {
        if ru {
            "Стек не определён"
        } else {
            "Stack unknown"
        }
    } else {
        stack.label()
    }
}

fn short_line(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).truncate())
        .on_hover_text(text);
}

struct OverviewTile<'a> {
    icon: HwIcon,
    color: Color32,
    title: &'a str,
    name: &'a str,
    meta: String,
    detail: String,
    tab: NavTab,
}

fn overview_tile(ui: &mut egui::Ui, tile: &OverviewTile<'_>) -> bool {
    let frame = card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.;
        ui.horizontal(|ui| {
            draw_hw_icon(ui, tile.icon, 18., tile.color);
            ui.label(
                RichText::new(tile.title)
                    .family(semibold())
                    .strong()
                    .color(tile.color)
                    .size(13.),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
                let c = rect.center();
                ui.painter().add(egui::Shape::line(
                    vec![
                        c + egui::vec2(-2., -4.),
                        c + egui::vec2(2., 0.),
                        c + egui::vec2(-2., 4.),
                    ],
                    Stroke::new(1.5_f32, TEXT_SECONDARY),
                ));
            });
        });
        short_line(ui, tile.name, 17.0, TEXT_PRIMARY);
        short_line(ui, &tile.meta, 13.0, TEXT_SECONDARY);
        short_line(ui, &tile.detail, 13.0, TEXT_SECONDARY);
    });
    let r = ui
        .interact(
            frame.response.rect,
            frame.response.id.with("open"),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tile.title));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_stroke(
            r.rect,
            12.,
            Stroke::new(1.0_f32, tile.color),
            egui::StrokeKind::Inside,
        );
    }
    r.clicked()
}

fn accent_card(
    ui: &mut egui::Ui,
    accent: Color32,
    min_height: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let inner = Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin {
            left: 16,
            right: 16,
            top: 16,
            bottom: 14,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(min_height);
            add_contents(ui);
        });
    let r = inner.response.rect;
    let bar = egui::Rect::from_min_max(
        egui::pos2(r.left() + 12.0, r.top() + 1.0),
        egui::pos2(r.right() - 12.0, r.top() + 3.5),
    );
    ui.painter().rect_filled(bar, CornerRadius::same(2), accent);
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(16))
}

fn card_alt_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD_ALT)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
}

// Resolution-independent decoration. Mesh only, no texture loading or idle repaint.
fn ambience(ui: &egui::Ui, rect: egui::Rect, side: bool) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let mut mesh = egui::Mesh::default();
    let w = rect.width();
    let h = rect.height();
    let center = if side { rect.left_top() } else { rect.center() };
    let radius = if side { w * 1.65 } else { w * 0.68 };
    let glow = if side {
        Color32::from_rgba_unmultiplied(51, 60, 205, 70)
    } else {
        Color32::from_rgba_unmultiplied(53, 38, 148, 45)
    };
    mesh.colored_vertex(center, glow);
    for j in 0..=48 {
        let a = std::f32::consts::TAU * j as f32 / 48.;
        mesh.colored_vertex(
            center + egui::vec2(a.cos() * radius, a.sin() * radius.min(h)),
            Color32::TRANSPARENT,
        );
        if j > 0 {
            mesh.add_triangle(0, j, j + 1);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

// Each strip follows the same analytic curve. The rim is evaluated in logical
// pixels and aligned once to the monitor scale, including fractional DPI.
fn draw_ribbon(ui: &egui::Ui, slot: egui::layers::ShapeIdx, rect: egui::Rect, tint: Color32) {
    use egui::emath::GuiRounding;
    let rect = rect.round_to_pixels(ui.painter().pixels_per_point());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let mut mesh = egui::Mesh::default();
    let rgb = Color32::from_rgb;
    let stops = [
        (-1., rgb(7, 9, 20)),
        (-0.75, rgb(6, 7, 17)),
        (-0.65, rgb(4, 17, 28)),
        (-0.59, rgb(27, 27, 34)),
        (-0.36, rgb(42, 40, 47)),
        (-0.29, rgb(70, 66, 79)),
        (-0.26, rgb(120, 117, 131)),
        (-0.259, rgb(5, 5, 11)),
        (-0.19, rgb(3, 3, 14)),
        (-0.10, rgb(1, 8, 58)),
        (-0.058, rgb(3, 37, 166)),
        (-0.032, tint),
        (-0.012, rgb(101, 199, 255)),
        (0., rgb(254, 248, 255)),
        (0.008, rgb(255, 213, 158)),
        (0.017, rgb(255, 102, 45)),
        (0.023, rgb(152, 29, 53)),
        (0.025, rgb(14, 12, 19)),
        (0.19, rgb(20, 20, 24)),
        (0.43, rgb(42, 41, 46)),
    ];
    let n = stops.len() as u32;
    let radius = 20.;
    let h = rect.height();
    let w = rect.width();
    for j in 0..=88 {
        let v = j as f32 / 88.;
        let y = h * v;
        let edge = (radius - y.min(h - y)).max(0.);
        let inset = radius - (radius * radius - edge * edge).max(0.).sqrt();
        let crest =
            0.811 + 0.151 * (v * 2.52 - 0.8).sin() + 0.005 * (v * std::f32::consts::TAU).cos();
        for (i, (dx, color)) in stops.iter().enumerate() {
            let t = if *dx <= -0.259 {
                *dx + 0.11 * (0.5 - v) + 0.76 - crest
            } else {
                *dx
            };
            let x = (w * (crest + t)).clamp(inset, w - inset);
            let shade = if *dx < -0.25 {
                (0.45 + 0.45 * v) * (w / 850.).clamp(0.45, 1.)
            } else {
                1.
            };
            let mut ink = color.gamma_multiply(shade);
            if tint == Color32::GRAY {
                let v = ((u16::from(ink.r()) + u16::from(ink.g()) + u16::from(ink.b())) / 3) as u8;
                ink = Color32::from_gray(v);
            } else if tint == Color32::LIGHT_BLUE {
                ink = Color32::from_rgb(
                    ink.b().saturating_add(12),
                    ink.g().saturating_add(16),
                    ink.r().saturating_add(45),
                );
            }
            mesh.colored_vertex(rect.min + egui::vec2(x, y), ink);
            if j > 0 && i > 0 {
                let k = j * n + i as u32;
                mesh.add_triangle(k - n - 1, k - 1, k);
                mesh.add_triangle(k - n - 1, k, k - n);
            }
        }
    }
    ui.painter().set(
        slot,
        egui::Shape::Vec(vec![
            egui::Shape::rect_filled(rect, radius, Color32::from_rgb(7, 7, 15)),
            egui::Shape::mesh(mesh),
            egui::Shape::rect_stroke(
                rect,
                radius,
                Stroke::new(1_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
                egui::StrokeKind::Inside,
            ),
        ]),
    );
}

fn section_header(ui: &mut egui::Ui, tab: NavTab, title: &str, subtitle: &str) {
    let full = matches!(
        tab,
        NavTab::Hardware
            | NavTab::Games
            | NavTab::Look
            | NavTab::System
            | NavTab::Maintenance
            | NavTab::Experiments
    );
    let slot = ui.painter().add(egui::Shape::Noop);
    let width = ui.available_width();
    let large = full && width > 620.;
    let radius = if large {
        68.
    } else if full {
        42.
    } else {
        27.
    };
    let banner = Frame::new()
        .inner_margin(Margin::symmetric(
            if large { 26 } else { 16 },
            if large { 30 } else { 16 },
        ))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(2. * radius), Sense::hover());
                ui.painter().circle(
                    r.center(),
                    radius,
                    Color32::from_rgb(29, 30, 36),
                    Stroke::new(1_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 54)),
                );
                let size = radius * 0.78;
                let mut icon = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(egui::Rect::from_center_size(r.center(), Vec2::splat(size)))
                        .layout(Layout::top_down(Align::Min)),
                );
                draw_nav_icon(&mut icon, tab, size, Color32::WHITE);
                ui.add_space(if large { 5. } else { 2. });
                ui.vertical(|ui| {
                    if large {
                        ui.add_space(31.);
                    }
                    ui.set_width((width * 0.73 - radius * 2. - 48.).max(225.));
                    ui.spacing_mut().item_spacing.y = 4.;
                    ui.label(
                        RichText::new(title)
                            .size(if large { 26. } else { 21. })
                            .family(semibold())
                            .color(Color32::WHITE),
                    );
                    ui.label(
                        RichText::new(subtitle)
                            .size(13.5)
                            .color(Color32::from_rgb(207, 206, 222)),
                    );
                });
            });
        });
    draw_ribbon(
        ui,
        slot,
        banner.response.rect,
        ui.ctx()
            .data(|d| d.get_temp::<Color32>(egui::Id::new("studio_tint")))
            .unwrap_or(ACCENT_GPU),
    );
    ui.add_space(5.);
}

fn pill_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let color = if color == ACCENT_VIOLET {
        ACCENT_LAVENDER
    } else {
        color
    };
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 18);
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 68),
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(11.0)
                        .family(semibold())
                        .strong()
                        .color(color),
                )
                .wrap(),
            );
        });
}

fn origin_badge(ui: &mut egui::Ui, origin: TweakOrigin, ru: bool) {
    let color = match origin {
        TweakOrigin::Exovance => ACCENT_VIOLET,
        TweakOrigin::Llc => ACCENT_AMBER,
        TweakOrigin::ExovanceAndLlc => ACCENT_LAVENDER,
    };
    pill_badge(ui, origin.label(ru), color);
}

fn net_metric_card(ui: &mut egui::Ui, title: &str, applied: usize, total: usize) {
    card_alt_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(13.0).color(TEXT_SECONDARY));
        let col = if total > 0 && applied == total {
            ACCENT_CYAN
        } else if applied > 0 {
            ACCENT_AMBER
        } else {
            TEXT_MUTED
        };
        ui.label(
            RichText::new(format!("{applied} / {total}"))
                .size(16.0)
                .family(semibold())
                .strong()
                .color(col),
        );
        let ratio = if total == 0 {
            0.0
        } else {
            applied as f32 / total as f32
        };
        progress_bar(ui, ratio, col);
    });
}

fn progress_bar(ui: &mut egui::Ui, ratio: f32, color: Color32) {
    let ratio = ratio.clamp(0.0, 1.0);
    let desired = Vec2::new(ui.available_width().max(40.0), 6.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), BG_INPUT);
    if ratio > 0.0 {
        let mut fill_rect = rect;
        fill_rect.set_right(rect.left() + rect.width() * ratio);
        painter.rect_filled(fill_rect, CornerRadius::same(3), color);
    }
}

fn render_diff_badge(ui: &mut egui::Ui, status: RegDiffStatus, ru: bool) {
    let (txt, color) = match status {
        RegDiffStatus::Applied => (if ru { "ПРИМЕНЕНО" } else { "APPLIED" }, ACCENT_CYAN),
        RegDiffStatus::NotApplied => (if ru { "НЕ ЗАДАН" } else { "NOT SET" }, TEXT_MUTED),
        RegDiffStatus::Drift => (if ru { "ОТЛИЧАЕТСЯ" } else { "DRIFT" }, ACCENT_AMBER),
        RegDiffStatus::AccessDenied => (
            if ru {
                "НЕТ ДОСТУПА"
            } else {
                "DENIED"
            },
            ACCENT_CRIMSON,
        ),
    };
    pill_badge(ui, txt, color);
}

fn render_audit_mini_table(ui: &mut egui::Ui, rows: &[RegEntryAudit], ru: bool) {
    ScrollArea::vertical()
        .max_height(220.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (idx, row) in rows.iter().enumerate() {
                let bg = if idx % 2 == 0 { BG_INPUT } else { BG_CARD_ALT };
                Frame::new()
                    .fill(bg)
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            render_diff_badge(ui, row.status, ru);
                            let task = row.subkey.rsplit_once(r"\Tasks\").map(|(_, task)| task);
                            let name = task.map_or_else(
                                || row.name.clone(),
                                |t| format!("{t} / {}", row.name),
                            );
                            ui.label(
                                RichText::new(name)
                                    .monospace()
                                    .size(12.5)
                                    .family(semibold())
                                    .strong(),
                            )
                            .on_hover_text(format!(
                                "{}\\{}\\{}",
                                row.hive.as_prefix(),
                                row.subkey,
                                row.name
                            ));
                            let target = row.target.as_ref().map_or_else(
                                || {
                                    if ru {
                                        "Удалить".into()
                                    } else {
                                        "Delete".into()
                                    }
                                },
                                RegValue::display_short,
                            );
                            let current = row
                                .current
                                .as_ref()
                                .map_or_else(|| "—".into(), RegValue::display_short);
                            let detail = if let Some(error) = &row.error {
                                error.clone()
                            } else if ru {
                                format!("Сейчас  {current}    /    Цель  {target}")
                            } else {
                                format!("Current  {current}    /    Target  {target}")
                            };
                            ui.label(
                                RichText::new(detail)
                                    .monospace()
                                    .size(12.)
                                    .color(TEXT_SECONDARY),
                            );
                        });
                    });
            }
        });
}

fn render_power_value_editor(
    ui: &mut egui::Ui,
    id_salt: (&str, Uuid, Uuid),
    kind: &SettingKind,
    val: &mut Option<u32>,
) {
    match kind {
        SettingKind::Options(opts) => {
            let cur_label = val
                .and_then(|v| {
                    opts.iter()
                        .find(|(idx, _)| *idx == v)
                        .map(|(idx, lbl)| format!("{idx}: {lbl}"))
                })
                .unwrap_or_else(|| val.map_or_else(|| "—".into(), |v| v.to_string()));
            egui::ComboBox::from_id_salt(id_salt)
                .width(195.0)
                .selected_text(cur_label)
                .show_ui(ui, |ui| {
                    for (idx, lbl) in opts {
                        let text = format!("{idx}: {lbl}");
                        let is_sel = *val == Some(*idx);
                        if ui.selectable_label(is_sel, text).clicked() {
                            *val = Some(*idx);
                        }
                    }
                });
        }
        SettingKind::Range { min, max } => {
            let mut v = val.unwrap_or(*min);
            let resp = ui.add(egui::DragValue::new(&mut v).range(*min..=*max).speed(1.0));
            if resp.changed() {
                *val = Some(v);
            }
            if *max < u32::MAX {
                ui.label(
                    RichText::new(format!("[{min}..{max}]"))
                        .monospace()
                        .size(10.5)
                        .color(TEXT_MUTED),
                );
            }
        }
    }
}

fn log_color(level: LogLevel) -> Color32 {
    match level {
        LogLevel::Info => TEXT_SECONDARY,
        LogLevel::Success => ACCENT_CYAN,
        LogLevel::Warn => ACCENT_AMBER,
        LogLevel::Error => ACCENT_CRIMSON,
    }
}
