//! Native Windows GPU-accelerated Midnight Violet GUI for Exovance (`eframe` / `egui`).
//! All registry and power actions run on a background worker thread so the UI never freezes.

use crate::{
    bundle::Bundle,
    diagnostics,
    gpu::{self, GpuKeyGroup, GpuVendor},
    host,
    inspector::{self, FullPcSnapshot, ServiceStateRow, TweakOrigin},
    journal::Journal,
    launchers,
    network::{self, NetworkMode},
    power,
    power_manager::{self, PowerBackend, PowerSubgroupData, SettingKind, WinPowerBackend},
    profile::{self, PcProfile, ProfileDriftReport},
    registry::{
        self, BackupSnapshot, Hive, RegDiffStatus, RegEntryAudit, RegEntrySpec, RegValue,
        WindowsRegistry,
    },
    tweaks,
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
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
};
use uuid::Uuid;

// Midnight Violet Flagship Palette (Strictly ZERO green)
const BG_CANVAS: Color32 = Color32::from_rgb(9, 9, 18); // #090912
const BG_SIDEBAR: Color32 = Color32::from_rgb(14, 14, 26); // #0E0E1A
const BG_CARD: Color32 = Color32::from_rgb(20, 20, 36); // #141424
const BG_CARD_ALT: Color32 = Color32::from_rgb(27, 27, 48); // #1B1B30
const BG_INPUT: Color32 = Color32::from_rgb(13, 13, 25); // #0D0D19
const BORDER: Color32 = Color32::from_rgb(42, 42, 70); // #2A2A46
const ACCENT_VIOLET: Color32 = Color32::from_rgb(139, 92, 246); // #8B5CF6
const ACCENT_LAVENDER: Color32 = Color32::from_rgb(196, 181, 253); // #C4B5FD
const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248); // #38BDF8 (Applied)
const ACCENT_GPU: Color32 = Color32::from_rgb(96, 165, 250); // #60A5FA
const ACCENT_PINK: Color32 = Color32::from_rgb(244, 114, 182); // #F472B6
const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11); // #F59E0B (Drift / Warn)
const ACCENT_CRIMSON: Color32 = Color32::from_rgb(251, 70, 104); // #FB4668 (Error / Reset)
const TEXT_PRIMARY: Color32 = Color32::from_rgb(244, 246, 252); // #F4F6FC
const TEXT_SECONDARY: Color32 = Color32::from_rgb(156, 168, 192); // #9CA8C0
const TEXT_MUTED: Color32 = Color32::from_rgb(106, 120, 148); // #6A7894

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavTab {
    Dashboard,
    GpuStudio,
    WindowsKernel,
    Power,
    Network,
    Services,
    ToolsAndCmd,
    Recovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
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
    ApplyOps {
        title: String,
        ops: Vec<RegEntrySpec>,
    },
    ApplyNetwork {
        adapter_indices: Vec<String>,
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
    RestoreBackup(PathBuf),
    ApplyMaxRefreshRate,
    LaunchTool(String),
    LaunchLegacyCmd(String),
    ExportDiagnostics,
    SaveProfile,
    DeleteProfile,
    AcceptCurrentFingerprints,
    ResyncProfile,
}

#[derive(Debug, Clone, Copy)]
enum PowerProfileChoice {
    ExovanceV2,
    Arsenza,
    LlcBalanced,
}

enum WorkerEvent {
    Snapshot(Box<FullPcSnapshot>),
    Profile(Option<PcProfile>),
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
}

struct ExovanceGuiApp {
    ru: bool,
    tab: NavTab,
    snapshot: Option<FullPcSnapshot>,
    saved_profile: Option<PcProfile>,
    drift_report: Option<ProfileDriftReport>,
    show_subsystems: bool,
    busy: bool,
    cmd_tx: Sender<WorkerCommand>,
    evt_rx: Receiver<WorkerEvent>,
    console_open: bool,
    console_logs: Vec<ConsoleEntry>,
    toast: Option<(LogLevel, String)>,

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
    expanded_categories: HashSet<String>,

    // Network expandable details
    selected_nic_idx: usize,
    net_show_keys: bool,
    net_search: String,

    // Power scheme manager & diff viewer
    power_subtab: PowerSubTab,
    power_mgr_scheme: Option<Uuid>,
    power_mgr_loaded_for: Option<Uuid>,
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

    // Data root for folder button
    data_root: Option<PathBuf>,
}

pub fn run(external_root: Option<PathBuf>, read_only_demo: bool) -> Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title(format!(
                "Exovance Studio {} · Native Rust Optimizer & GPU Studio",
                env!("CARGO_PKG_VERSION")
            ))
            .with_inner_size([1300.0, 800.0])
            .with_min_inner_size([1020.0, 660.0])
            .with_position([40.0, 20.0]),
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
            )))
        }),
    )
    .map_err(|err| anyhow::anyhow!("Ошибка запуска графического интерфейса: {err}"))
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
    style.spacing.item_spacing = Vec2::new(10.0, 9.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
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
    fn new(ctx: egui::Context, external_root: Option<PathBuf>, read_only_demo: bool) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (evt_tx, evt_rx) = mpsc::channel();
        let data_root = host::data_root().ok();
        let worker_data_root = data_root.clone();
        let can_write = !read_only_demo && host::is_admin();

        thread::spawn(move || {
            worker_loop(
                ctx,
                cmd_rx,
                evt_tx,
                external_root,
                worker_data_root,
                can_write,
            );
        });

        let _ = cmd_tx.send(WorkerCommand::Refresh);

        Self {
            ru: true,
            tab: NavTab::Dashboard,
            snapshot: None,
            saved_profile: None,
            drift_report: None,
            show_subsystems: false,
            busy: true,
            cmd_tx,
            evt_rx,
            console_open: false,
            console_logs: vec![ConsoleEntry {
                time: chrono::Local::now().format("%H:%M:%S").to_string(),
                level: LogLevel::Info,
                message: "Запуск живого сканирования ПК и реестра Windows...".into(),
            }],
            toast: None,
            dash_filter: DashboardFilter::All,
            selected_gpu_idx: 0,
            gpu_selected_keys: HashSet::new(),
            gpu_selection_initialized_for: None,
            gpu_search: String::new(),
            gpu_group_filter: None,
            gpu_status_filter: StatusFilter::All,
            expanded_categories: HashSet::new(),
            selected_nic_idx: 0,
            net_show_keys: false,
            net_search: String::new(),
            power_subtab: PowerSubTab::ProfilesAndAudit,
            power_mgr_scheme: None,
            power_mgr_loaded_for: None,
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
            data_root,
        }
    }

    fn t<'a>(&self, ru: &'a str, en: &'a str) -> &'a str {
        if self.ru {
            ru
        } else {
            en
        }
    }

    fn send(&mut self, cmd: WorkerCommand) {
        self.busy = true;
        let _ = self.cmd_tx.send(cmd);
    }

    fn drain_events(&mut self) {
        while let Ok(evt) = self.evt_rx.try_recv() {
            match evt {
                WorkerEvent::Snapshot(snap) => {
                    let snap = *snap;
                    if let Some(gpu) = snap.gpu_adapters.get(self.selected_gpu_idx) {
                        if self.gpu_selection_initialized_for.as_deref()
                            != Some(gpu.target.class_subkey.as_str())
                        {
                            self.gpu_selected_keys =
                                gpu.key_audits.iter().map(|k| k.name.clone()).collect();
                            self.gpu_selection_initialized_for =
                                Some(gpu.target.class_subkey.clone());
                        }
                    } else {
                        self.selected_gpu_idx = 0;
                    }
                    self.drift_report = self
                        .saved_profile
                        .as_ref()
                        .map(|p| profile::evaluate_drift(p, &snap));
                    self.snapshot = Some(snap);
                }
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
    can_write: bool,
) {
    let mut bundle = Bundle::new(external_root.as_deref()).unwrap_or_default();
    let mut journal = if can_write {
        data_root.as_deref().and_then(|r| Journal::create(r).ok())
    } else {
        None
    };

    let send_snapshot = |tx: &Sender<WorkerEvent>, ctx: &egui::Context, root: Option<&PathBuf>| {
        let snap = inspector::collect_live_snapshot(root.map(PathBuf::as_path));
        let prof = root.and_then(|r| profile::load_profile(r));
        let _ = tx.send(WorkerEvent::Profile(prof));
        let (applied, total) = snap.total_registry_audited();
        worker_log(
            tx,
            ctx,
            LogLevel::Info,
            format!(
                "Снимок ПК обновлён ({}) · CPU: {} · GPU: {} · Реестр: {}/{} применено",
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

        match cmd {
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
                    match registry::apply_with_backup(&mut store, &title, &ops, backup_dir) {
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
                            let summary = format!(
                                "{title}: создано {}, обновлено {}, удалено {}, без изм. {}, подтверждено {}/{}, ошибок {}",
                                report.created,
                                report.updated,
                                report.deleted,
                                report.unchanged,
                                report.verified,
                                report.total,
                                report.failed
                            );
                            let level = if report.failed > 0 || !report.verify_mismatches.is_empty()
                            {
                                LogLevel::Warn
                            } else {
                                LogLevel::Success
                            };
                            worker_log(&evt_tx, &ctx, level, &summary);
                            for err in &report.errors {
                                worker_log(&evt_tx, &ctx, LogLevel::Error, format!("  ERR: {err}"));
                            }
                            for mm in &report.verify_mismatches {
                                worker_log(
                                    &evt_tx,
                                    &ctx,
                                    LogLevel::Warn,
                                    format!("  VERIFY: {mm}"),
                                );
                            }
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
                adapter_indices,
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
                        .filter(|a| adapter_indices.contains(&a.subkey_index))
                        .collect();
                    let ops = network::build_network_ops(&selected, mode);
                    let backup_dir = journal.as_ref().map(|j| j.directory.as_path());
                    match registry::apply_with_backup(&mut store, mode.title(), &ops, backup_dir) {
                        Ok(report) => {
                            if mode == NetworkMode::EsportsLowJitter {
                                if let Some(log) = journal.as_mut() {
                                    for note in network::apply_esports_netsh(log) {
                                        worker_log(&evt_tx, &ctx, LogLevel::Info, note);
                                    }
                                }
                            }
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
                            let lvl = if report.failed > 0 {
                                LogLevel::Warn
                            } else {
                                LogLevel::Success
                            };
                            worker_log(&evt_tx, &ctx, lvl, &msg);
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
            WorkerCommand::ActivatePowerProfile(choice) => {
                if !can_write {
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
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для смены схемы питания.",
                    );
                } else {
                    let mut pb = WinPowerBackend;
                    match pb.set_active_scheme(guid) {
                        Ok(()) => {
                            let msg = format!("Активная схема переключена на {guid}");
                            worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                            send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                        }
                        Err(err) => {
                            let msg = format!("Ошибка переключения схемы: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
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
                    let res = pb
                        .write_value(
                            scheme,
                            power_manager::SUB_PROCESSOR,
                            power_manager::SET_IDLE_DISABLE,
                            Some(value),
                            Some(value),
                        )
                        .and_then(|()| pb.set_active_scheme(scheme));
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
                            format!(
                                "Power Scheme Manager: загружено {total_st} параметров схемы {scheme}"
                            ),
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
                    let mut res = pb.write_value(scheme, subgroup, setting, ac, dc);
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
            WorkerCommand::RestoreBackup(path) => {
                if !can_write {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Нужны права Администратора для отката резервной копии.",
                    );
                } else {
                    let mut store = WindowsRegistry::new();
                    match registry::restore_backup_file(&mut store, &path) {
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
            WorkerCommand::ApplyMaxRefreshRate => {
                let res = match journal.as_mut() {
                    Some(log) => launchers::apply_highest_refresh_rate(log),
                    None => bail_read_only(),
                };
                match res {
                    Ok(summary) => {
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &summary);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, summary);
                        send_snapshot(&evt_tx, &ctx, data_root.as_ref());
                    }
                    Err(err) => {
                        let msg = format!("Ошибка герцовки: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::LaunchTool(id) => {
                let session_dir = journal.as_ref().map(|j| j.directory.clone()).or_else(|| {
                    data_root
                        .as_ref()
                        .map(|r| r.join("logs").join("gui-tools-cache"))
                });
                let res = match (session_dir, journal.as_mut()) {
                    (Some(dir), Some(log)) => {
                        let _ = std::fs::create_dir_all(&dir);
                        launchers::launch_tool_by_id(&mut bundle, &dir, &id, log)
                    }
                    _ if id == "power_cpl" || id == "cmd_legacy_tui" => {
                        let tmp = std::env::temp_dir().join(format!("exovance-{}", Uuid::new_v4()));
                        let _ = std::fs::create_dir_all(&tmp);
                        if let Ok(mut j) = Journal::create(&tmp) {
                            launchers::launch_tool_by_id(&mut bundle, &tmp, &id, &mut j)
                        } else {
                            bail_read_only()
                        }
                    }
                    _ => bail_read_only(),
                };
                match res {
                    Ok(msg) => {
                        worker_log(&evt_tx, &ctx, LogLevel::Success, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Success, msg);
                    }
                    Err(err) => {
                        let msg = format!("Ошибка запуска утилиты: {err:#}");
                        worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                        worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                    }
                }
            }
            WorkerCommand::LaunchLegacyCmd(route) => {
                if let Some(log) = journal.as_mut() {
                    let dir = log.directory.clone();
                    match launchers::launch_legacy_section_in_cmd(&mut bundle, &dir, &route, log) {
                        Ok(msg) => {
                            worker_log(&evt_tx, &ctx, LogLevel::Info, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Info, msg);
                        }
                        Err(err) => {
                            let msg = format!("Ошибка запуска CMD-раздела: {err:#}");
                            worker_log(&evt_tx, &ctx, LogLevel::Error, &msg);
                            worker_toast(&evt_tx, &ctx, LogLevel::Error, msg);
                        }
                    }
                } else {
                    worker_toast(
                        &evt_tx,
                        &ctx,
                        LogLevel::Warn,
                        "Запустите от имени Администратора для запуска CMD-разделов.",
                    );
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
                            "Профиль ПК сохранён ({}): GPU {}, NIC {}, модулей {}. Страж драйверов активен.",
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
                                    "Слепки версий драйверов и Windows обновлены без записи в реестр."
                                        .to_string();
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
            WorkerCommand::ResyncProfile => {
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
                                for err in &report.errors {
                                    worker_log(
                                        &evt_tx,
                                        &ctx,
                                        LogLevel::Error,
                                        format!("  ERR: {err}"),
                                    );
                                }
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
                    if plan.run_esports_netsh {
                        let _ = network::apply_esports_netsh(log);
                        notes.push("netsh URO/RSC=disabled".into());
                    }
                    if let Some(guid) = plan.restore_power_scheme {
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
                    profile::refresh_profile_fingerprints(&mut prof, &snap_after);
                    let _ = profile::save_profile(root, &prof);

                    let msg = if notes.is_empty() {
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
        }

        let _ = evt_tx.send(WorkerEvent::Busy(false));
        ctx.request_repaint();
    }
}

fn bail_read_only() -> Result<String> {
    bail!("Доступно только с правами Администратора (запустите Exovance от имени Администратора).")
}

impl eframe::App for ExovanceGuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events();

        if ctx.input(|i| i.key_pressed(egui::Key::F5)) && !self.busy {
            self.send(WorkerCommand::Refresh);
        }

        // Top Header Bar
        egui::TopBottomPanel::top("exovance_header")
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .inner_margin(Margin::symmetric(22, 14))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                self.render_header(ui);
            });

        // Bottom Collapsible Live Registry Console Drawer
        egui::TopBottomPanel::bottom("exovance_console_bar")
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .inner_margin(Margin::symmetric(18, 9))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                self.render_bottom_console(ui);
            });

        // Left Vertical Navigation Sidebar
        egui::SidePanel::left("exovance_sidebar")
            .resizable(false)
            .exact_width(256.0)
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .inner_margin(Margin::symmetric(14, 16))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                self.render_sidebar(ui);
            });

        // Main Content Canvas
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(24)))
            .show(ctx, |ui| {
                if let Some((lvl, ref msg)) = self.toast.clone() {
                    self.render_toast(ui, lvl, msg);
                    ui.add_space(10.0);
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
                            NavTab::Dashboard => self.render_dashboard(ui),
                            NavTab::GpuStudio => self.render_gpu_studio(ui),
                            NavTab::WindowsKernel => self.render_windows_kernel(ui),
                            NavTab::Power => self.render_power(ui),
                            NavTab::Network => self.render_network(ui),
                            NavTab::Services => self.render_services(ui),
                            NavTab::ToolsAndCmd => self.render_tools_and_cmd(ui),
                            NavTab::Recovery => self.render_recovery(ui),
                        }
                    });
            });
    }
}

impl ExovanceGuiApp {
    fn render_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // Brand Title
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    draw_exovance_emblem(ui, 28.0);
                    ui.label(
                        RichText::new("EXOVANCE STUDIO")
                            .size(21.0)
                            .strong()
                            .color(ACCENT_LAVENDER),
                    );
                    pill_badge(
                        ui,
                        &format!("v{} · RUST NATIVE", env!("CARGO_PKG_VERSION")),
                        ACCENT_VIOLET,
                    );
                    if let Some(snap) = &self.snapshot {
                        if snap.os.is_admin {
                            pill_badge(ui, self.t("АДМИНИСТРАТОР", "ADMINISTRATOR"), ACCENT_CYAN);
                        } else if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(self.t(
                                        "ТОЛЬКО ЧТЕНИЕ · Запустить от Админа",
                                        "READ-ONLY · Elevate Admin",
                                    ))
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::BLACK),
                                )
                                .fill(ACCENT_AMBER)
                                .corner_radius(CornerRadius::same(12)),
                            )
                            .clicked()
                            && host::relaunch_as_admin().unwrap_or(false)
                        {
                            std::process::exit(0);
                        }
                    }
                });
                if let Some(snap) = &self.snapshot {
                    let subtitle = format!(
                        "{} ({}T)  ·  {} {} (Build {})",
                        snap.cpu.name,
                        snap.cpu.logical_threads,
                        snap.os.product_name,
                        snap.os.display_version,
                        snap.os.build_number
                    );
                    ui.label(RichText::new(subtitle).size(11.5).color(TEXT_SECONDARY));
                }
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let lang_label = if self.ru { "RU" } else { "EN" };
                if ui.button(lang_label).clicked() {
                    self.ru = !self.ru;
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(self.t("Отчёт JSON", "Export JSON")),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ExportDiagnostics);
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(
                            RichText::new(self.t("Обновить реестр (F5)", "Refresh Registry (F5)"))
                                .color(Color32::WHITE),
                        )
                        .fill(ACCENT_VIOLET),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::Refresh);
                }
                if self.busy {
                    ui.spinner();
                }
            });
        });
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        let snap = self.snapshot.as_ref();
        let gpu_badge = snap
            .and_then(|s| s.gpu_adapters.first())
            .map(|g| format!("{}/{}", g.summary.applied, g.summary.total));
        let pwr_badge = snap
            .filter(|s| s.power.audit_total > 0)
            .map(|s| format!("{}/{}", s.power.audit_passed, s.power.audit_total));
        let net_badge = snap
            .and_then(|s| s.network_adapters.first())
            .map(|n| format!("{}/{}", n.esports_summary.applied, n.esports_summary.total));
        let svc_badge = snap
            .and_then(|s| s.category("services_safe"))
            .map(|c| format!("{}/{}", c.summary.applied, c.summary.total));
        let bak_badge = snap.map(|s| s.backups.len().to_string());

        let items: [(NavTab, &str, &str, Option<String>); 8] = [
            (
                NavTab::Dashboard,
                "Обзор ПК и Реестра",
                "PC & Registry Overview",
                None,
            ),
            (
                NavTab::GpuStudio,
                "GPU Studio",
                "GPU Registry Studio",
                gpu_badge,
            ),
            (
                NavTab::WindowsKernel,
                "Windows и Ядро",
                "Windows & Kernel",
                None,
            ),
            (
                NavTab::Power,
                "Питание Exovance v2",
                "Power (Exovance v2)",
                pwr_badge,
            ),
            (
                NavTab::Network,
                "Сеть (Ethernet)",
                "Network (NIC)",
                net_badge,
            ),
            (
                NavTab::Services,
                "Службы Windows",
                "Windows Services",
                svc_badge,
            ),
            (
                NavTab::ToolsAndCmd,
                "Утилиты и CMD-мост",
                "Tools & CMD Bridge",
                None,
            ),
            (
                NavTab::Recovery,
                "Бэкапы и Откат",
                "Backups & Restore",
                bak_badge,
            ),
        ];

        ui.label(
            RichText::new(self.t("РАЗДЕЛЫ", "SECTIONS"))
                .size(11.0)
                .strong()
                .color(TEXT_MUTED),
        );
        ui.add_space(4.0);

        for (tab, label_ru, label_en, badge) in items {
            let active = self.tab == tab;
            let fill = if active {
                Color32::from_rgba_unmultiplied(139, 92, 246, 48)
            } else {
                Color32::TRANSPARENT
            };
            let stroke = if active {
                Stroke::new(1.0_f32, ACCENT_VIOLET)
            } else {
                Stroke::NONE
            };
            let inner = Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let txt_color = if active { TEXT_PRIMARY } else { TEXT_SECONDARY };
                        let icon_color = if active { ACCENT_LAVENDER } else { TEXT_MUTED };
                        draw_nav_icon(ui, tab, 16.0, icon_color);
                        let title = if self.ru { label_ru } else { label_en };
                        ui.label(RichText::new(title).size(13.5).strong().color(txt_color));
                        if let Some(b) = badge {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                pill_badge(ui, &b, if active { ACCENT_CYAN } else { TEXT_MUTED });
                            });
                        }
                    });
                });
            if active {
                let r = inner.response.rect;
                let bar = egui::Rect::from_min_max(
                    egui::pos2(r.left() + 1.5, r.top() + 7.0),
                    egui::pos2(r.left() + 4.5, r.bottom() - 7.0),
                );
                ui.painter()
                    .rect_filled(bar, CornerRadius::same(2), ACCENT_LAVENDER);
            }
            let resp = inner.response.interact(Sense::click());
            if resp.clicked() {
                self.tab = tab;
            }
            ui.add_space(3.0);
        }

        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            ui.add_space(4.0);
            if let Some(snap) = &self.snapshot {
                let (applied, total) = snap.total_registry_audited();
                let ratio = if total == 0 {
                    0.0
                } else {
                    applied as f32 / total as f32
                };
                let pct = (ratio * 100.0).round() as u32;
                card_alt_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                        ui.label(
                            RichText::new(self.t("СТАТУС РЕЕСТРА ПК", "LIVE REGISTRY STATUS"))
                                .size(11.0)
                                .strong()
                                .color(ACCENT_LAVENDER),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            draw_progress_ring(ui, 44.0, ratio, ACCENT_VIOLET, &format!("{pct}%"));
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!("{applied} / {total}"))
                                        .size(19.0)
                                        .strong()
                                        .color(ACCENT_CYAN),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{}: {}",
                                        self.t("Скан", "Scan"),
                                        snap.collected_at
                                    ))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                                );
                            });
                        });
                    });
                });
            }
        });
    }

    fn render_bottom_console(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let toggle_txt = if self.console_open {
                format!(
                    "▼ {} ({})",
                    self.t("Живая консоль реестра", "Live Registry Console"),
                    self.console_logs.len()
                )
            } else {
                format!(
                    "▲ {} ({})",
                    self.t("Живая консоль реестра", "Live Registry Console"),
                    self.console_logs.len()
                )
            };
            if ui.button(RichText::new(toggle_txt).size(12.0)).clicked() {
                self.console_open = !self.console_open;
            }
            if let Some(last) = self.console_logs.last() {
                let color = log_color(last.level);
                ui.label(
                    RichText::new(format!("[{}] {}", last.time, last.message))
                        .monospace()
                        .size(11.5)
                        .color(color),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.console_open && ui.button(self.t("Очистить", "Clear")).clicked() {
                    self.console_logs.clear();
                }
            });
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
                    ui.label(RichText::new(msg).size(13.0).color(TEXT_PRIMARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("✕").clicked() {
                            self.toast = None;
                        }
                    });
                });
            });
    }

    fn render_dashboard(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.t(
                "Обзор ПК, драйверов и живого реестра",
                "Deep PC Hardware, Drivers & Live Registry Overview",
            ),
            self.t(
                "Прямое чтение железа, BIOS, драйверов (.sys / версия / дата / INF) и живого реестра — с защитой от сброса после обновлений драйверов и Windows 25H2/26H2+.",
                "Direct live readout of hardware, BIOS, drivers (.sys / version / date / INF), and registry — with driver & Windows 25H2/26H2+ update watchdog.",
            ),
        );
        ui.add_space(10.0);

        // Driver & Windows Update Watchdog Strip / Alert Banner
        self.render_profile_watchdog_banner(ui, &snap);
        ui.add_space(10.0);

        // Hero KPI Strip (Radial Gauge + 4 Big Metric Tiles)
        let (applied_all, total_all) = snap.total_registry_audited();
        let (full_cnt, partial_cnt, untouched_cnt) = snap.module_change_counts();
        let ratio_all = if total_all == 0 {
            0.0
        } else {
            applied_all as f32 / total_all as f32
        };
        let pct_all = (ratio_all * 100.0).round() as u32;
        accent_card(ui, ACCENT_VIOLET, 86.0, |ui| {
            ui.columns(5, |cols| {
                cols[0].horizontal(|ui| {
                    draw_progress_ring(ui, 54.0, ratio_all, ACCENT_VIOLET, &format!("{pct_all}%"));
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(self.t("КЛЮЧИ В РЕЕСТРЕ", "REGISTRY KEYS"))
                                .size(10.5)
                                .strong()
                                .color(TEXT_MUTED),
                        );
                        ui.label(
                            RichText::new(format!("{applied_all} / {total_all}"))
                                .size(21.0)
                                .strong()
                                .color(ACCENT_LAVENDER),
                        );
                    });
                });
                kpi_tile(
                    &mut cols[1],
                    self.t("ИЗМЕНЕНО ПОЛНОСТЬЮ", "FULLY APPLIED"),
                    &full_cnt.to_string(),
                    self.t("модулей активно", "active modules"),
                    ACCENT_CYAN,
                );
                kpi_tile(
                    &mut cols[2],
                    self.t("ЧАСТИЧНО ПРИМЕНЕНО", "PARTIALLY APPLIED"),
                    &partial_cnt.to_string(),
                    self.t("можно донастроить", "partial tweaks"),
                    ACCENT_AMBER,
                );
                kpi_tile(
                    &mut cols[3],
                    self.t("НЕ МЕНЯЛОСЬ (ДЕФОЛТ)", "WINDOWS DEFAULT"),
                    &untouched_cnt.to_string(),
                    self.t("штатный Windows", "stock settings"),
                    TEXT_SECONDARY,
                );
                kpi_tile(
                    &mut cols[4],
                    self.t("БЭКАПЫ РЕЕСТРА", "REGISTRY BACKUPS"),
                    &snap.backups.len().to_string(),
                    self.t("готовы к откату", "ready for rollback"),
                    ACCENT_LAVENDER,
                );
            });
        });

        ui.add_space(12.0);

        // Row 1: Deep CPU + Deep GPU & Driver (Equal-height 182px luxury cards)
        ui.columns(2, |cols| {
            // Card 1: CPU, Topology, RAM & Security
            accent_card(&mut cols[0], ACCENT_VIOLET, 182.0, |ui| {
                ui.horizontal(|ui| {
                    draw_hw_icon(ui, HwIcon::Cpu, 18.0, ACCENT_LAVENDER);
                    ui.label(
                        RichText::new(
                            self.t("ПРОЦЕССОР, ОЗУ И ПЛАНИРОВЩИК", "CPU, MEMORY & SCHEDULER"),
                        )
                        .size(11.5)
                        .strong()
                        .color(ACCENT_LAVENDER),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        pill_badge(ui, &snap.cpu.topology_label(), ACCENT_VIOLET);
                    });
                });
                ui.add_space(6.0);
                ui.add(egui::Label::new(RichText::new(&snap.cpu.name).size(16.0).strong()).wrap());
                let freq_str = snap
                    .cpu
                    .base_mhz
                    .map(|m| format!("{m} MHz · "))
                    .unwrap_or_default();
                let ram_line = match snap.ram {
                    Some(r) => format!(
                        "{freq_str}{} · RAM: {:.1} ГБ (свободно {:.1} ГБ, загрузка {}%)",
                        snap.cpu.vendor,
                        r.total_mb as f64 / 1024.0,
                        r.available_mb as f64 / 1024.0,
                        r.memory_load_pct
                    ),
                    None => format!("{freq_str}{}", snap.cpu.vendor),
                };
                ui.add(
                    egui::Label::new(RichText::new(ram_line).size(12.5).color(TEXT_SECONDARY))
                        .wrap(),
                );
                ui.add_space(4.0);
                let prio = snap
                    .win32_priority_separation
                    .map(|v| inspector::decode_win32_priority_separation(v, self.ru))
                    .unwrap_or_else(|| {
                        self.t("0x02 (дефолт Windows)", "0x02 (Windows default)")
                            .into()
                    });
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("Win32Priority: {prio}"))
                            .monospace()
                            .size(12.0)
                            .color(ACCENT_CYAN),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                let vbs_lbl = match snap.cpu.vbs_enabled {
                    Some(1) => self.t("VBS: ВКЛ", "VBS: ON"),
                    Some(0) => self.t("VBS: ВЫКЛ", "VBS: OFF"),
                    _ => "VBS: Default",
                };
                let hvci_lbl = match snap.cpu.hvci_enabled {
                    Some(1) => self.t("HVCI (Изоляция ядра): ВКЛ", "HVCI: ON"),
                    Some(0) => self.t("HVCI (Изоляция ядра): ВЫКЛ", "HVCI: OFF"),
                    _ => "HVCI: Default",
                };
                let sb_lbl = match snap.firmware.secure_boot_enabled {
                    Some(1) => "Secure Boot: ВКЛ",
                    Some(0) => "Secure Boot: ВЫКЛ",
                    _ => "Secure Boot: —",
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "Плата: {} · BIOS: {} ({})",
                            snap.firmware.motherboard_label(),
                            snap.firmware.bios_version.as_deref().unwrap_or("—"),
                            snap.firmware.bios_date.as_deref().unwrap_or("—")
                        ))
                        .size(11.5)
                        .color(TEXT_MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if snap.win32_priority_separation == Some(0x18) {
                        origin_badge(ui, TweakOrigin::Llc, self.ru);
                    }
                    pill_badge(
                        ui,
                        sb_lbl,
                        if snap.firmware.secure_boot_enabled == Some(1) {
                            ACCENT_CYAN
                        } else {
                            TEXT_MUTED
                        },
                    );
                    pill_badge(
                        ui,
                        vbs_lbl,
                        if snap.cpu.vbs_enabled == Some(1) {
                            ACCENT_AMBER
                        } else {
                            TEXT_MUTED
                        },
                    );
                    pill_badge(
                        ui,
                        hvci_lbl,
                        if snap.cpu.hvci_enabled == Some(1) {
                            ACCENT_AMBER
                        } else {
                            TEXT_MUTED
                        },
                    );
                });
            });

            // Card 2: Deep GPU & Display Driver
            accent_card(&mut cols[1], ACCENT_GPU, 182.0, |ui| {
                ui.horizontal(|ui| {
                    draw_hw_icon(ui, HwIcon::Gpu, 18.0, ACCENT_GPU);
                    ui.label(
                        RichText::new(self.t("ВИДЕОКАРТА И ДРАЙВЕР GPU", "GPU & DISPLAY DRIVER"))
                            .size(11.5)
                            .strong()
                            .color(ACCENT_GPU),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(self.t("GPU Studio →", "GPU Studio →"))
                            .clicked()
                        {
                            self.tab = NavTab::GpuStudio;
                        }
                    });
                });
                ui.add_space(6.0);
                if snap.gpu_adapters.is_empty() {
                    ui.label(
                        RichText::new(self.t(
                            "Дискретный NVIDIA/AMD адаптер не обнаружен",
                            "No tunable NVIDIA/AMD adapter detected",
                        ))
                        .color(TEXT_SECONDARY),
                    );
                } else {
                    for g in &snap.gpu_adapters {
                        let vram = g
                            .vram_bytes
                            .map(|b| format!("{:.1} ГБ", b as f64 / (1024.0 * 1024.0 * 1024.0)))
                            .unwrap_or_else(|| "—".into());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("{} ({vram})", g.target.name))
                                    .size(15.5)
                                    .strong(),
                            );
                            pill_badge(
                                ui,
                                &format!("Реестр: {}/{}", g.summary.applied, g.summary.total),
                                if g.summary.applied == g.summary.total {
                                    ACCENT_CYAN
                                } else if g.summary.applied > 0 {
                                    ACCENT_AMBER
                                } else {
                                    TEXT_MUTED
                                },
                            );
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "Драйвер: {}  ·  Дата: {}  ·  {}",
                                    g.driver_version.as_deref().unwrap_or("—"),
                                    g.driver_date.as_deref().unwrap_or("—"),
                                    g.provider_name
                                        .as_deref()
                                        .unwrap_or(g.target.vendor.label())
                                ))
                                .size(12.5)
                                .color(ACCENT_CYAN),
                            )
                            .wrap(),
                        );
                        let short_idx = g
                            .target
                            .driver
                            .rsplit('\\')
                            .next()
                            .unwrap_or(&g.target.driver);
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "Файл: {}  ·  INF: {}  ·  Ветка: {}",
                                    g.sys_file.as_deref().unwrap_or("—"),
                                    g.inf_path.as_deref().unwrap_or("—"),
                                    short_idx
                                ))
                                .monospace()
                                .size(11.5)
                                .color(TEXT_SECONDARY),
                            )
                            .wrap(),
                        )
                        .on_hover_text(format!("HKLM\\{}", g.target.class_subkey));
                    }
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let hags_txt = match snap.hags_mode {
                        Some(2) => "HAGS: ВКЛ (2)",
                        Some(1) => "HAGS: ВЫКЛ (1)",
                        _ => "HAGS: Дефолт",
                    };
                    pill_badge(
                        ui,
                        hags_txt,
                        if snap.hags_mode == Some(2) {
                            ACCENT_CYAN
                        } else {
                            TEXT_MUTED
                        },
                    );
                });
                for other in snap.all_display_adapters.iter().filter(|a| !a.tunable) {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "iGPU: {} · v{} ({}, {})",
                                other.name,
                                other.driver_version.as_deref().unwrap_or("—"),
                                other.driver_date.as_deref().unwrap_or("—"),
                                other.inf_path.as_deref().unwrap_or("—")
                            ))
                            .size(11.5)
                            .color(TEXT_MUTED),
                        )
                        .wrap(),
                    );
                }
            });
        });

        ui.add_space(12.0);

        // Row 2: Deep Network & NIC Driver + Deep Power, OS & Monitors (Equal-height 174px)
        ui.columns(2, |cols| {
            // Card 3: Deep Network & Ethernet Driver
            accent_card(&mut cols[0], ACCENT_CYAN, 174.0, |ui| {
                ui.horizontal(|ui| {
                    draw_hw_icon(ui, HwIcon::Network, 18.0, ACCENT_CYAN);
                    ui.label(
                        RichText::new(
                            self.t("ИНТЕРНЕТ И ДРАЙВЕР СЕТИ (NIC)", "NETWORK & ETHERNET DRIVER"),
                        )
                        .size(11.5)
                        .strong()
                        .color(ACCENT_CYAN),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(self.t("Открыть Сеть →", "Network →"))
                            .clicked()
                        {
                            self.tab = NavTab::Network;
                        }
                    });
                });
                ui.add_space(6.0);
                if let Some(nic) = snap.network_adapters.first() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&nic.adapter.driver_desc).size(15.5).strong());
                        pill_badge(ui, nic.adapter.driver_stack.label(), ACCENT_CYAN);
                        if !nic.adapter.is_usb_or_rndis {
                            pill_badge(ui, "PCIe Ethernet", ACCENT_VIOLET);
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "Драйвер: {}  ·  Дата: {}  ·  {}",
                                nic.adapter.driver_version.as_deref().unwrap_or("—"),
                                nic.adapter.driver_date.as_deref().unwrap_or("—"),
                                nic.adapter.provider_name.as_deref().unwrap_or("—")
                            ))
                            .size(12.5)
                            .color(ACCENT_CYAN),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "Файл: {}  ·  Служба: {}  ·  INF: {}",
                                nic.adapter.sys_file.as_deref().unwrap_or("—"),
                                nic.adapter.service,
                                nic.adapter.inf_path.as_deref().unwrap_or("—")
                            ))
                            .monospace()
                            .size(11.5)
                            .color(TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(
                            ui,
                            &format!(
                                "Green/EEE Выкл: {}/{}",
                                nic.green_eee_summary.applied, nic.green_eee_summary.total
                            ),
                            if nic.green_eee_summary.applied == nic.green_eee_summary.total
                                && nic.green_eee_summary.total > 0
                            {
                                ACCENT_CYAN
                            } else {
                                TEXT_MUTED
                            },
                        );
                        pill_badge(
                            ui,
                            &format!(
                                "Энергия Выкл: {}/{}",
                                nic.powersaving_summary.applied, nic.powersaving_summary.total
                            ),
                            if nic.powersaving_summary.applied == nic.powersaving_summary.total
                                && nic.powersaving_summary.total > 0
                            {
                                ACCENT_CYAN
                            } else {
                                TEXT_MUTED
                            },
                        );
                        pill_badge(
                            ui,
                            &format!(
                                "Esports: {}/{}",
                                nic.esports_summary.applied, nic.esports_summary.total
                            ),
                            if nic.esports_summary.applied > 0 {
                                ACCENT_AMBER
                            } else {
                                TEXT_MUTED
                            },
                        );
                    });
                } else {
                    ui.label(
                        RichText::new(self.t(
                            "Проводной Ethernet-адаптер не обнаружен (активен Wi-Fi).",
                            "No wired Ethernet adapter found.",
                        ))
                        .size(13.0)
                        .color(TEXT_SECONDARY),
                    );
                }
            });

            // Card 4: Power Scheme, OS Build & Monitors
            accent_card(&mut cols[1], ACCENT_PINK, 174.0, |ui| {
                ui.horizontal(|ui| {
                    draw_hw_icon(ui, HwIcon::Power, 18.0, ACCENT_PINK);
                    ui.label(
                        RichText::new(self.t("ПИТАНИЕ, ОС И МОНИТОРЫ", "POWER, OS & DISPLAYS"))
                            .size(11.5)
                            .strong()
                            .color(ACCENT_PINK),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button(self.t("Питание →", "Power →")).clicked() {
                            self.tab = NavTab::Power;
                        }
                        if ui
                            .add_enabled(
                                !self.busy,
                                egui::Button::new(self.t("Макс. Гц", "Max Hz")).small(),
                            )
                            .clicked()
                        {
                            self.send(WorkerCommand::ApplyMaxRefreshRate);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&snap.power.active_name).size(15.5).strong());
                    if snap.power.active_guid == Some(power::EXOVANCE.id)
                        || snap.power.active_guid == Some(power::ARSENZA.id)
                    {
                        origin_badge(ui, TweakOrigin::Exovance, self.ru);
                    } else if snap.power.active_name.to_ascii_lowercase().contains("llc") {
                        origin_badge(ui, TweakOrigin::Llc, self.ru);
                    }
                });
                let idle_str = match snap.power.idledisable_ac {
                    Some(0) => self.t(
                        "IDLEDISABLE=0 (C-states Вкл · без перегрева)",
                        "IDLEDISABLE=0 (C-states On)",
                    ),
                    Some(1) => self.t(
                        "IDLEDISABLE=1 (C-states Выкл · +нагрев)",
                        "IDLEDISABLE=1 (C-states Off)",
                    ),
                    _ => "IDLEDISABLE: —",
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "Эталон Exovance v2: {}/{} · {}",
                            snap.power.audit_passed, snap.power.audit_total, idle_str
                        ))
                        .size(12.5)
                        .color(
                            if snap.power.audit_passed == snap.power.audit_total
                                && snap.power.audit_total > 0
                            {
                                ACCENT_CYAN
                            } else {
                                ACCENT_AMBER
                            },
                        ),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "ОС: {} · Build {} ({})",
                            snap.os.generation_label(),
                            snap.os.full_build_string(),
                            snap.os.product_name
                        ))
                        .size(12.0)
                        .color(TEXT_SECONDARY),
                    )
                    .wrap(),
                );
                for disp in snap.displays.iter().take(2) {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "Монитор: {} · {}x{} @ {} Hz (макс. {} Hz)",
                                disp.description,
                                disp.current_width,
                                disp.current_height,
                                disp.current_hz,
                                disp.best_hz
                            ))
                            .size(11.5)
                            .color(TEXT_MUTED),
                        )
                        .wrap(),
                    );
                }
            });
        });

        ui.add_space(12.0);

        // Collapsible Deep Hardware & Subsystem Drivers Card (BIOS, USB xHCI, NVMe/Storage, Audio)
        self.render_subsystems_card(ui, &snap);

        ui.add_space(14.0);

        // Live Changes & EXOVANCE vs LLC Matrix Header + Styled Pill Filters
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(self.t(
                    "Что изменено в реестре · Где EXOVANCE, а где LLC",
                    "What Changed in Registry · EXOVANCE vs LLC",
                ))
                .size(17.5)
                .strong()
                .color(ACCENT_LAVENDER),
            );
            origin_badge(ui, TweakOrigin::Exovance, self.ru);
            origin_badge(ui, TweakOrigin::Llc, self.ru);
            origin_badge(ui, TweakOrigin::ExovanceAndLlc, self.ru);
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (f, ru_lbl, en_lbl) in [
                (DashboardFilter::All, "Все модули", "All Modules"),
                (
                    DashboardFilter::Changed,
                    "Только изменённые",
                    "Changed Only",
                ),
                (
                    DashboardFilter::Unchanged,
                    "Не менялось (Дефолт Windows)",
                    "Untouched (Windows Default)",
                ),
                (
                    DashboardFilter::OnlyExovance,
                    "Только EXOVANCE",
                    "EXOVANCE Only",
                ),
                (DashboardFilter::OnlyLlc, "Только LLC БАЗА", "LLC Base Only"),
            ] {
                let selected = self.dash_filter == f;
                let mut btn = egui::Button::new(
                    RichText::new(self.t(ru_lbl, en_lbl))
                        .size(12.5)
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

            for g in &snap.gpu_adapters {
                let origin = TweakOrigin::ExovanceAndLlc;
                if !self.matches_dash_filter(origin, g.summary.applied, g.summary.drift) {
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
                    self.tab = NavTab::GpuStudio;
                }
            }

            for cat in &snap.categories {
                if cat.id == "services_full" {
                    continue;
                }
                if !self.matches_dash_filter(cat.origin, cat.summary.applied, cat.summary.drift) {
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
                    self.tab = target_tab;
                }
            }

            for nic in snap.network_adapters.iter().filter(|n| !n.adapter.is_usb_or_rndis) {
                let origin = TweakOrigin::ExovanceAndLlc;
                if !self.matches_dash_filter(
                    origin,
                    nic.esports_summary.applied,
                    nic.esports_summary.drift,
                ) {
                    continue;
                }
                shown += 1;
                if self.render_matrix_row(
                    ui,
                    origin,
                    &format!("NIC · {} (Esports Low-Jitter)", nic.adapter.driver_desc),
                    self.t(
                        "Откл. Green Ethernet/EEE/экономии энергии (Exovance 63) + буферы/IntMod (LLC 64) + RSC/USO=0",
                        "Disable Green Ethernet/EEE/powersaving (Exovance 63) + LLC buffers/IntMod (64) + RSC/USO=0",
                    ),
                    nic.esports_summary.applied,
                    nic.esports_summary.total,
                    nic.esports_summary.drift,
                ) {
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
                            self.t(
                                "СТРАЖ ДРАЙВЕРОВ · ОБНАРУЖЕН СБРОС",
                                "DRIVER WATCHDOG · DRIFT",
                            ),
                            ACCENT_AMBER,
                        );
                        if report.os_updated {
                            pill_badge(
                                ui,
                                &format!(
                                    "Windows: {} → {}",
                                    report.old_os_build, report.new_os_build
                                ),
                                ACCENT_VIOLET,
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !self.busy,
                                    egui::Button::new(self.t("Принять как есть", "Accept Current"))
                                        .small(),
                                )
                                .clicked()
                            {
                                self.send(WorkerCommand::AcceptCurrentFingerprints);
                            }
                            if report.needs_reapply() {
                                let btn_txt = format!(
                                    "{} ({})",
                                    self.t(
                                        "Восстановить профиль в актуальные ветки",
                                        "Re-Apply Profile to Live Branches"
                                    ),
                                    report.total_drifted_keys
                                );
                                if ui
                                    .add_enabled(
                                        !self.busy,
                                        egui::Button::new(
                                            RichText::new(btn_txt).strong().color(Color32::WHITE),
                                        )
                                        .fill(ACCENT_VIOLET),
                                    )
                                    .clicked()
                                {
                                    self.send(WorkerCommand::ResyncProfile);
                                }
                            }
                        });
                    });
                    ui.add_space(4.0);
                    for g in &report.gpu_alerts {
                        let mut parts = vec![format!("GPU {}", g.name)];
                        if g.driver_changed {
                            parts.push(format!("драйвер {} → {}", g.old_version, g.new_version));
                        }
                        if g.branch_shifted {
                            parts.push(format!("ветка {} → {}", g.old_branch, g.new_branch));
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
                            parts.push(format!("драйвер {} → {}", n.old_version, n.new_version));
                        }
                        if n.branch_shifted {
                            parts.push(format!("ветка {} → {}", n.old_branch, n.new_branch));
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
                        pill_badge(
                            ui,
                            self.t("СТРАЖ ДРАЙВЕРОВ АКТИВЕН", "DRIVER WATCHDOG ACTIVE"),
                            ACCENT_CYAN,
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} {} · GPU: {} · NIC: {} · Win {}",
                                self.t("Профиль ПК синхронизирован от", "PC Profile synced at"),
                                prof.saved_at,
                                prof.gpus.len(),
                                prof.nics.len(),
                                snap.os.full_build_string()
                            ))
                            .size(12.5)
                            .color(TEXT_SECONDARY),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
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
            card_alt_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    pill_badge(ui, self.t("ПРОФИЛЬ ПК", "PC PROFILE"), ACCENT_VIOLET);
                    ui.label(
                        RichText::new(self.t(
                            "Сохрани профиль этого ПК — после обновления драйвера NVIDIA/AMD/Realtek или Windows 25H2/26H2+ Exovance сам покажет, что слетело, и вернёт твики в новую ветку за 1 клик.",
                            "Save this PC's profile — after NVIDIA/AMD/NIC or Windows 25H2/26H2+ updates, Exovance automatically detects reset keys & branch shifts and restores them in 1 click.",
                        ))
                        .size(12.5)
                        .color(TEXT_SECONDARY),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                !self.busy,
                                egui::Button::new(
                                    RichText::new(self.t("Сохранить профиль ПК", "Save PC Profile"))
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(ACCENT_VIOLET),
                            )
                            .clicked()
                        {
                            self.send(WorkerCommand::SaveProfile);
                        }
                    });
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
                    RichText::new(self.t(
                        "Драйверы подсистем ПК (USB xHCI · NVMe/Storage · Audio)",
                        "PC Subsystem Drivers (USB xHCI · NVMe/Storage · Audio)",
                    ))
                    .size(14.5)
                    .strong()
                    .color(ACCENT_LAVENDER),
                );
                pill_badge(ui, &format!("USB xHCI: {usb_n}"), ACCENT_CYAN);
                pill_badge(ui, &format!("Storage: {sto_n}"), ACCENT_GPU);
                pill_badge(ui, &format!("Audio: {aud_n}"), ACCENT_PINK);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let lbl = if self.show_subsystems {
                        self.t("Свернуть ▲", "Collapse ▲")
                    } else {
                        self.t("Показать драйверы ▼", "Inspect Drivers ▼")
                    };
                    if ui.small_button(lbl).clicked() {
                        self.show_subsystems = !self.show_subsystems;
                    }
                });
            });

            if self.show_subsystems {
                ui.add_space(8.0);
                ui.columns(3, |cols| {
                    render_driver_column(
                        &mut cols[0],
                        self.t("USB xHCI КОНТРОЛЛЕРЫ", "USB xHCI CONTROLLERS"),
                        ACCENT_CYAN,
                        &snap.subsystems.usb_xhci,
                    );
                    render_driver_column(
                        &mut cols[1],
                        self.t("НАКОПИТЕЛИ (NVMe / AHCI)", "STORAGE (NVMe / AHCI)"),
                        ACCENT_GPU,
                        &snap.subsystems.storage,
                    );
                    render_driver_column(
                        &mut cols[2],
                        self.t("АУДИОДРАЙВЕРЫ (MEDIA)", "AUDIO DRIVERS (MEDIA)"),
                        ACCENT_PINK,
                        &snap.subsystems.audio,
                    );
                });
            }
        });
    }

    fn matches_dash_filter(&self, origin: TweakOrigin, applied: usize, drift: usize) -> bool {
        let changed = applied > 0 || drift > 0;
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
        let mut clicked = false;
        let (badge_txt, color) = if total > 0 && applied == total {
            (
                format!("{applied}/{total} {}", self.t("ИЗМЕНЕНО", "APPLIED")),
                ACCENT_CYAN,
            )
        } else if applied > 0 || drift > 0 {
            (
                format!("{applied}/{total} {}", self.t("ЧАСТИЧНО", "PARTIAL")),
                ACCENT_AMBER,
            )
        } else {
            (
                format!("0/{total} {}", self.t("НЕ МЕНЯЛОСЬ", "DEFAULT")),
                TEXT_MUTED,
            )
        };
        Frame::new()
            .fill(BG_CARD_ALT)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 4.5, color);

                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            origin_badge(ui, origin, self.ru);
                            ui.label(RichText::new(title).size(14.0).strong());
                        });
                        ui.label(RichText::new(desc).size(12.0).color(TEXT_SECONDARY));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(self.t("Открыть →", "Open →")).clicked() {
                            clicked = true;
                        }
                        pill_badge(ui, &badge_txt, color);
                        let ratio = if total == 0 {
                            0.0
                        } else {
                            applied as f32 / total as f32
                        };
                        ui.allocate_ui(Vec2::new(115.0, 10.0), |ui| {
                            progress_bar(ui, ratio, color);
                        });
                    });
                });
            });
        ui.add_space(6.0);
        clicked
    }

    fn render_gpu_studio(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.t("GPU Registry Studio", "GPU Registry Studio"),
            self.t(
                "Полная видимость всех ключей реестра видеокарты (NVIDIA 69 / AMD 120 — оригинальная основа Exovance сохранена 100%). Выбирайте все ключи или точное нужное количество.",
                "Full live visibility of every GPU driver registry key (NVIDIA 69 / AMD 120 — 100% original Exovance baseline preserved). Apply all or any exact subset.",
            ),
        );
        ui.add_space(10.0);

        // System-level GPU controls (GraphicsDrivers + Quick Tools)
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t(
                        "СИСТЕМНЫЕ НАСТРОЙКИ GPU (GraphicsDrivers)",
                        "WINDOWS GPU SYSTEM SETTINGS (GraphicsDrivers)",
                    ))
                    .size(11.5)
                    .strong()
                    .color(ACCENT_GPU),
                );
                pill_badge(ui, snap.os.generation_label(), ACCENT_VIOLET);
            });
            ui.add_space(8.0);
            ui.columns(2, |cols| {
                // HAGS
                card_alt_frame().show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(86.0);
                    ui.label(RichText::new("HAGS (HwSchMode)").strong());
                    let state = match snap.hags_mode {
                        Some(2) => (self.t("Включён (2)", "Enabled (2)"), ACCENT_CYAN),
                        Some(1) => (self.t("Выключен (1)", "Disabled (1)"), ACCENT_AMBER),
                        Some(_) => (self.t("Нестандартное", "Custom"), ACCENT_AMBER),
                        None => (self.t("По умолчанию", "Default"), TEXT_MUTED),
                    };
                    pill_badge(ui, state.0, state.1);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(!self.busy, egui::Button::new(self.t("Вкл (2)", "On (2)")))
                            .clicked()
                        {
                            self.send(WorkerCommand::ApplyOps {
                                title: "HAGS Enable".into(),
                                ops: tweaks::hags_enable_ops(),
                            });
                        }
                        if ui
                            .add_enabled(
                                !self.busy,
                                egui::Button::new(self.t("Выкл (1)", "Off (1)")),
                            )
                            .clicked()
                        {
                            self.send(WorkerCommand::ApplyOps {
                                title: "HAGS Disable".into(),
                                ops: tweaks::hags_disable_ops(),
                            });
                        }
                    });
                });

                // TDR Readout & Quick Tools
                card_alt_frame().show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(86.0);
                    ui.label(RichText::new("TDR & GPU Tools").strong());
                    ui.label(
                        RichText::new(format!(
                            "TdrDelay: {} · TdrLevel: {}",
                            snap.tdr_delay
                                .map_or("дефолт (2с)".into(), |v| format!("{v}с")),
                            snap.tdr_level
                                .map_or("дефолт (3)".into(), |v| v.to_string())
                        ))
                        .monospace()
                        .size(11.5)
                        .color(TEXT_SECONDARY),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("NVPI-R").clicked() {
                            self.send(WorkerCommand::LaunchTool("nvpi".into()));
                        }
                        if ui.button("Device Tweaker").clicked() {
                            self.send(WorkerCommand::LaunchTool("device_tweaker".into()));
                        }
                    });
                });
            });
        });

        ui.add_space(12.0);

        if snap.gpu_adapters.is_empty() {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(self.t(
                        "Активный адаптер NVIDIA или AMD с проверенным ключом Control\\Class\\{4d36e968-...}\\NNNN не найден.",
                        "No active NVIDIA or AMD adapter with verified Display Class registry key found.",
                    ))
                    .color(ACCENT_AMBER),
                );
            });
            return;
        }

        // Adapter selector if multiple discrete GPUs
        if snap.gpu_adapters.len() > 1 {
            ui.horizontal(|ui| {
                for (i, g) in snap.gpu_adapters.iter().enumerate() {
                    if ui
                        .selectable_label(
                            self.selected_gpu_idx == i,
                            format!("{} [{}]", g.target.name, g.target.vendor.label()),
                        )
                        .clicked()
                    {
                        self.selected_gpu_idx = i;
                        self.gpu_selected_keys =
                            g.key_audits.iter().map(|k| k.name.clone()).collect();
                        self.gpu_selection_initialized_for = Some(g.target.class_subkey.clone());
                    }
                }
            });
            ui.add_space(6.0);
        }

        let gpu = snap.gpu_adapters[self.selected_gpu_idx.min(snap.gpu_adapters.len() - 1)].clone();

        // GPU Target Info + Big Action Bar
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&gpu.target.name)
                                .size(17.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        pill_badge(ui, gpu.target.vendor.label(), ACCENT_GPU);
                        if let Some(vram) = gpu.vram_bytes {
                            pill_badge(
                                ui,
                                &format!("{:.1} GB VRAM", vram as f64 / (1024.0 * 1024.0 * 1024.0)),
                                ACCENT_VIOLET,
                            );
                        }
                    });
                    ui.label(
                        RichText::new(format!(
                            "Драйвер: {}  ·  Дата: {}  ·  Ветка реестра: HKLM\\{}",
                            gpu.driver_version.as_deref().unwrap_or("—"),
                            gpu.driver_date.as_deref().unwrap_or("—"),
                            gpu.target.class_subkey
                        ))
                        .monospace()
                        .size(11.5)
                        .color(TEXT_SECONDARY),
                    );
                });
            });

            ui.add_space(10.0);

            // Live Counter Strip
            let selected_count = gpu
                .key_audits
                .iter()
                .filter(|k| self.gpu_selected_keys.contains(&k.name))
                .count();
            let selected_pending = gpu
                .key_audits
                .iter()
                .filter(|k| {
                    self.gpu_selected_keys.contains(&k.name) && k.status != RegDiffStatus::Applied
                })
                .count();
            ui.horizontal_wrapped(|ui| {
                pill_badge(
                    ui,
                    &format!(
                        "{}: {} / {}",
                        self.t("В реестре сейчас", "Applied in Registry"),
                        gpu.summary.applied,
                        gpu.summary.total
                    ),
                    if gpu.summary.applied == gpu.summary.total {
                        ACCENT_CYAN
                    } else {
                        ACCENT_VIOLET
                    },
                );
                pill_badge(
                    ui,
                    &format!("{}: {}", self.t("Отличаются", "Drift"), gpu.summary.drift),
                    ACCENT_AMBER,
                );
                pill_badge(
                    ui,
                    &format!(
                        "{}: {}",
                        self.t("Не заданы", "Not set"),
                        gpu.summary.not_applied
                    ),
                    TEXT_MUTED,
                );
                pill_badge(
                    ui,
                    &format!(
                        "{}: {} / {} ({}: {})",
                        self.t("Выбрано", "Selected"),
                        selected_count,
                        gpu.summary.total,
                        self.t("к записи", "to write"),
                        selected_pending
                    ),
                    ACCENT_LAVENDER,
                );
            });

            ui.add_space(10.0);

            // Primary Apply Buttons
            ui.horizontal_wrapped(|ui| {
                let apply_all_btn = egui::Button::new(
                    RichText::new(format!(
                        "{} ({}/{})",
                        self.t("Применить ВСЕ ключи GPU", "Apply ALL GPU Keys"),
                        gpu.summary.total,
                        gpu.summary.total
                    ))
                    .strong()
                    .color(Color32::WHITE),
                )
                .fill(ACCENT_VIOLET);
                if ui.add_enabled(!self.busy, apply_all_btn).clicked() {
                    if let Ok(ops) =
                        gpu::build_gpu_ops(gpu.target.vendor, true, &gpu.target.class_subkey)
                    {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!(
                                "GPU {} Full Optimize ({})",
                                gpu.target.vendor.label(),
                                gpu.target.name
                            ),
                            ops,
                        });
                    }
                }

                let apply_sel_btn = egui::Button::new(
                    RichText::new(format!(
                        "{} ({selected_count} · {}: {selected_pending})",
                        self.t("Применить выбранные", "Apply Selected"),
                        self.t("к записи", "to write")
                    ))
                    .strong()
                    .color(Color32::BLACK),
                )
                .fill(ACCENT_CYAN);
                if ui
                    .add_enabled(!self.busy && selected_count > 0, apply_sel_btn)
                    .clicked()
                {
                    if let Ok(ops) = gpu::build_gpu_ops_selected(
                        gpu.target.vendor,
                        true,
                        &gpu.target.class_subkey,
                        &self.gpu_selected_keys,
                    ) {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!(
                                "GPU {} Selected ({selected_count} keys)",
                                gpu.target.vendor.label()
                            ),
                            ops,
                        });
                    }
                }

                if ui
                    .add_enabled(
                        !self.busy && selected_count > 0,
                        egui::Button::new(format!(
                            "{} ({selected_count})",
                            self.t("Удалить выбранные", "Delete Selected")
                        )),
                    )
                    .clicked()
                {
                    if let Ok(ops) = gpu::build_gpu_ops_selected(
                        gpu.target.vendor,
                        false,
                        &gpu.target.class_subkey,
                        &self.gpu_selected_keys,
                    ) {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!(
                                "GPU {} Revert Selected ({selected_count} keys)",
                                gpu.target.vendor.label()
                            ),
                            ops,
                        });
                    }
                }

                let reset_all_btn = egui::Button::new(
                    RichText::new(self.t("Сбросить весь GPU-реестр", "Reset All GPU Keys"))
                        .color(ACCENT_CRIMSON),
                )
                .stroke(Stroke::new(1.0_f32, ACCENT_CRIMSON));
                if ui.add_enabled(!self.busy, reset_all_btn).clicked() {
                    if let Ok(ops) =
                        gpu::build_gpu_ops(gpu.target.vendor, false, &gpu.target.class_subkey)
                    {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!(
                                "GPU {} Full Revert ({})",
                                gpu.target.vendor.label(),
                                gpu.target.name
                            ),
                            ops,
                        });
                    }
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            // Search + Group & Status Filter Bar
            let gpu_search_hint = self
                .t("Поиск ключа (PowerMizer, ASPM...)", "Search key name...")
                .to_string();
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.gpu_search)
                        .desired_width(240.0)
                        .hint_text(gpu_search_hint),
                );
                ui.separator();
                if ui
                    .selectable_label(
                        self.gpu_status_filter == StatusFilter::All,
                        self.t("Все", "All"),
                    )
                    .clicked()
                {
                    self.gpu_status_filter = StatusFilter::All;
                }
                if ui
                    .selectable_label(
                        self.gpu_status_filter == StatusFilter::Applied,
                        self.t("Применено", "Applied"),
                    )
                    .clicked()
                {
                    self.gpu_status_filter = StatusFilter::Applied;
                }
                if ui
                    .selectable_label(
                        self.gpu_status_filter == StatusFilter::NotApplied,
                        self.t("Не применено", "Not set"),
                    )
                    .clicked()
                {
                    self.gpu_status_filter = StatusFilter::NotApplied;
                }
                if ui
                    .selectable_label(
                        self.gpu_status_filter == StatusFilter::Drift,
                        self.t("Отличается", "Drift"),
                    )
                    .clicked()
                {
                    self.gpu_status_filter = StatusFilter::Drift;
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(
                        self.gpu_group_filter.is_none(),
                        self.t("Все группы", "All Groups"),
                    )
                    .clicked()
                {
                    self.gpu_group_filter = None;
                }
                for grp in GpuKeyGroup::ALL {
                    if ui
                        .selectable_label(self.gpu_group_filter == Some(grp), grp.label(self.ru))
                        .clicked()
                    {
                        self.gpu_group_filter = Some(grp);
                    }
                }
            });

            // Filter visible rows
            let search_lc = self.gpu_search.trim().to_ascii_lowercase();
            let filtered: Vec<&RegEntryAudit> = gpu
                .key_audits
                .iter()
                .filter(|row| {
                    if let Some(grp) = self.gpu_group_filter {
                        if gpu::classify_gpu_key(gpu.target.vendor, &row.name) != grp {
                            return false;
                        }
                    }
                    match self.gpu_status_filter {
                        StatusFilter::All => {}
                        StatusFilter::Applied => {
                            if row.status != RegDiffStatus::Applied {
                                return false;
                            }
                        }
                        StatusFilter::NotApplied => {
                            if row.status != RegDiffStatus::NotApplied {
                                return false;
                            }
                        }
                        StatusFilter::Drift => {
                            if row.status != RegDiffStatus::Drift {
                                return false;
                            }
                        }
                    }
                    search_lc.is_empty() || row.name.to_ascii_lowercase().contains(&search_lc)
                })
                .collect();

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .small_button(format!(
                        "{} ({})",
                        self.t("Выбрать ВСЕ", "Select ALL"),
                        gpu.key_audits.len()
                    ))
                    .clicked()
                {
                    self.gpu_selected_keys =
                        gpu.key_audits.iter().map(|r| r.name.clone()).collect();
                }
                if ui
                    .small_button(self.t(
                        "PowerMizer + Flip + Телеметрия",
                        "PowerMizer + Flip + Telemetry",
                    ))
                    .clicked()
                {
                    self.gpu_selected_keys = gpu
                        .key_audits
                        .iter()
                        .filter(|r| {
                            matches!(
                                gpu::classify_gpu_key(gpu.target.vendor, &r.name),
                                GpuKeyGroup::PowerMizerAndPStates
                                    | GpuKeyGroup::FlipAndDisplay
                                    | GpuKeyGroup::TelemetryAndLogs
                            )
                        })
                        .map(|r| r.name.clone())
                        .collect();
                }
                if ui
                    .small_button(format!(
                        "{} ({})",
                        self.t("Выбрать видимые", "Select Visible"),
                        filtered.len()
                    ))
                    .clicked()
                {
                    for row in &filtered {
                        self.gpu_selected_keys.insert(row.name.clone());
                    }
                }
                if ui
                    .small_button(self.t("Снять видимые", "Clear Visible"))
                    .clicked()
                {
                    for row in &filtered {
                        self.gpu_selected_keys.remove(&row.name);
                    }
                }
                if ui
                    .small_button(self.t("Только неприменённые", "Only Unapplied"))
                    .clicked()
                {
                    self.gpu_selected_keys.clear();
                    for row in &gpu.key_audits {
                        if row.status != RegDiffStatus::Applied {
                            self.gpu_selected_keys.insert(row.name.clone());
                        }
                    }
                }
                if ui.small_button(self.t("Снять все", "Clear All")).clicked() {
                    self.gpu_selected_keys.clear();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}: {} / {}",
                            self.t("Показано", "Showing"),
                            filtered.len(),
                            gpu.key_audits.len()
                        ))
                        .size(11.5)
                        .color(TEXT_MUTED),
                    );
                });
            });

            ui.add_space(8.0);
            self.render_gpu_table(ui, gpu.target.vendor, &filtered);
        });
    }

    fn render_gpu_table(&mut self, ui: &mut egui::Ui, vendor: GpuVendor, rows: &[&RegEntryAudit]) {
        let avail = ui.available_width();
        let col_key = (avail * 0.24).clamp(175.0, 235.0);
        let col_val = (avail * 0.135).clamp(105.0, 130.0);
        let col_status = 96.0;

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
                        egui::Label::new(RichText::new("✓").strong().color(TEXT_MUTED)),
                    );
                    ui.add_sized(
                        [col_key, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Ключ реестра", "Registry Key"))
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.add_sized(
                        [col_val, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Сейчас", "Current"))
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.add_sized(
                        [col_val, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Цель", "Target"))
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.add_sized(
                        [col_status, 16.0],
                        egui::Label::new(
                            RichText::new(self.t("Статус", "Status"))
                                .strong()
                                .color(TEXT_MUTED),
                        ),
                    );
                    ui.label(
                        RichText::new(self.t("Группа / Описание", "Group / Description"))
                            .strong()
                            .color(TEXT_MUTED),
                    );
                });
            });

        ui.add_space(4.0);
        let row_height = 28.0;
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
                                if ui.checkbox(&mut checked, "").changed() {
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
                                    .map_or_else(|| "— (нет)".into(), RegValue::display_short);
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
            ui,
            self.t("Windows, Ядро и Планировщик", "Windows, Kernel & Scheduler"),
            self.t(
                "Все параметры применяются нативно через Win32 Registry API с автоматическим JSON-бэкапом и проверкой чтения.",
                "All settings apply natively via Win32 Registry APIs with automatic JSON backup and readback verification.",
            ),
        );
        ui.add_space(10.0);

        // Win32PrioritySeparation Card
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Win32PrioritySeparation (CPU Scheduler Quantum)")
                        .size(15.0)
                        .strong()
                        .color(ACCENT_LAVENDER),
                );
                origin_badge(ui, TweakOrigin::Llc, self.ru);
                let cur_label = snap
                    .win32_priority_separation
                    .map(|v| inspector::decode_win32_priority_separation(v, self.ru))
                    .unwrap_or_else(|| self.t("По умолчанию (0x02)", "Default (0x02)").into());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill_badge(ui, &cur_label, ACCENT_CYAN);
                });
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (val, label) in [
                    (0x18u32, "0x18 · Long / Fixed / 1:1 (LLC / Exovance)"),
                    (0x02u32, "0x02 · Windows Default"),
                ] {
                    let is_cur = snap.win32_priority_separation == Some(val);
                    let mut btn = egui::Button::new(RichText::new(label).color(if is_cur {
                        Color32::WHITE
                    } else {
                        TEXT_PRIMARY
                    }));
                    if is_cur {
                        btn = btn.fill(ACCENT_VIOLET);
                    }
                    if ui.add_enabled(!self.busy, btn).clicked() {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!("Win32PrioritySeparation = 0x{val:02X}"),
                            ops: tweaks::win32_priority_separation_ops(val),
                        });
                    }
                }
            });
        });

        ui.add_space(10.0);

        // Expandable Registry Category Cards
        self.render_tweak_card(
            ui,
            &snap,
            "fso",
            self.t("Отключить FSO (5 ключей)", "Disable FSO (5 keys)"),
            tweaks::fso_disable_ops(),
            self.t("Вернуть FSO", "Enable FSO"),
            tweaks::fso_enable_ops(),
        );
        self.render_tweak_card(
            ui,
            &snap,
            "game_bar",
            self.t(
                "Отключить Game Bar / DVR (7 ключей)",
                "Disable Game Bar / DVR",
            ),
            tweaks::game_bar_disable_ops(),
            self.t("Включить Game Bar", "Enable Game Bar"),
            tweaks::game_bar_enable_ops(),
        );
        self.render_tweak_card(
            ui,
            &snap,
            "game_mode",
            self.t("Отключить Game Mode", "Disable Game Mode"),
            tweaks::game_mode_disable_ops(),
            self.t("Включить Game Mode", "Enable Game Mode"),
            tweaks::game_mode_enable_ops(),
        );
        self.render_tweak_card(
            ui,
            &snap,
            "mouse_accel",
            self.t("Отключить (3 ключа)", "Disable (3 keys)"),
            tweaks::mouse_acceleration_disable_ops(),
            self.t("Вернуть дефолт", "Restore Default"),
            tweaks::mouse_acceleration_enable_ops(),
        );
        self.render_tweak_card(
            ui,
            &snap,
            "notifications",
            self.t("Отключить (14 ключей)", "Disable (14 keys)"),
            tweaks::notifications_disable_ops(),
            self.t("Включить", "Enable"),
            tweaks::notifications_enable_ops(),
        );
        self.render_tweak_card(
            ui,
            &snap,
            "kernel",
            self.t(
                "Применить Kernel Latency (3 ключа)",
                "Apply Kernel Latency (3 keys)",
            ),
            tweaks::kernel_latency_bundle_ops(),
            self.t("Сбросить в дефолт", "Restore Default"),
            tweaks::clock_interrupts_restore_ops(),
        );

        // MMCSS Card with extra NetAdapterCx info + Audio Stutters / Network Throttling
        self.render_tweak_card(
            ui,
            &snap,
            "mmcss",
            self.t(
                "Оптимизировать MMCSS (15 ключей)",
                "Optimize MMCSS (15 keys)",
            ),
            tweaks::mmcss_optimize_ops(),
            self.t("Fix Audio Stutters", "Fix Audio Stutters"),
            tweaks::mmcss_fix_audio_stutters_ops(),
        );

        card_alt_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(self.t("Дополнительно для MMCSS:", "MMCSS Extra:"))
                        .size(12.5)
                        .color(TEXT_SECONDARY),
                );
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new("NetworkThrottlingIndex = 0xFFFFFFFF"),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyOps {
                        title: "MMCSS Disable Network Throttling".into(),
                        ops: tweaks::mmcss_disable_network_throttling_ops(),
                    });
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(self.t("Включить службу MMCSS", "Enable MMCSS Service")),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyOps {
                        title: "MMCSS Service Enable".into(),
                        ops: tweaks::mmcss_enable_ops(),
                    });
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(
                            self.t("Отключить службу MMCSS", "Disable MMCSS Service"),
                        ),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyOps {
                        title: "MMCSS Service Disable".into(),
                        ops: tweaks::mmcss_disable_ops(),
                    });
                }
            });
            if !snap.nic_stacks.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(self.t("Обнаруженный стек NIC:", "Detected NIC Stack:"))
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                    for nic in snap.nic_stacks.iter().take(4) {
                        pill_badge(
                            ui,
                            &format!("{} [{}]", nic.driver_desc, nic.stack.as_str()),
                            ACCENT_CYAN,
                        );
                    }
                });
            }
        });
        ui.add_space(8.0);

        self.render_tweak_card(
            ui,
            &snap,
            "uac",
            self.t("Отключить UAC (10 ключей)", "Disable UAC (10 keys)"),
            tweaks::uac_disable_ops(),
            self.t("Включить UAC (дефолт)", "Enable UAC (Default)"),
            tweaks::uac_enable_ops(),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn render_tweak_card(
        &mut self,
        ui: &mut egui::Ui,
        snap: &FullPcSnapshot,
        cat_id: &str,
        apply_label: &str,
        apply_ops: Vec<RegEntrySpec>,
        revert_label: &str,
        revert_ops: Vec<RegEntrySpec>,
    ) {
        let Some(cat) = snap.category(cat_id) else {
            return;
        };
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let title = if self.ru { cat.title_ru } else { cat.title_en };
                origin_badge(ui, cat.origin, self.ru);
                ui.label(RichText::new(title).size(14.5).strong());
                let badge_col = if cat.summary.applied == cat.summary.total && cat.summary.total > 0
                {
                    ACCENT_CYAN
                } else if cat.summary.applied > 0 {
                    ACCENT_AMBER
                } else {
                    TEXT_MUTED
                };
                pill_badge(
                    ui,
                    &format!("{}/{}", cat.summary.applied, cat.summary.total),
                    badge_col,
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let expanded = self.expanded_categories.contains(cat_id);
                    if ui
                        .small_button(if expanded {
                            self.t("Скрыть ключи ▲", "Hide Keys ▲")
                        } else {
                            self.t("Ключи в реестре ▼", "Inspect Keys ▼")
                        })
                        .clicked()
                    {
                        if expanded {
                            self.expanded_categories.remove(cat_id);
                        } else {
                            self.expanded_categories.insert(cat_id.to_string());
                        }
                    }
                    if ui
                        .add_enabled(!self.busy, egui::Button::new(revert_label))
                        .clicked()
                    {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!("{} ({revert_label})", cat.title_en),
                            ops: revert_ops,
                        });
                    }
                    if ui
                        .add_enabled(
                            !self.busy,
                            egui::Button::new(RichText::new(apply_label).color(Color32::WHITE))
                                .fill(ACCENT_VIOLET),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::ApplyOps {
                            title: format!("{} ({apply_label})", cat.title_en),
                            ops: apply_ops,
                        });
                    }
                });
            });

            if self.expanded_categories.contains(cat_id) {
                ui.add_space(8.0);
                render_audit_mini_table(ui, &cat.rows, self.ru);
            }
        });
        ui.add_space(8.0);
    }

    fn render_power(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.t(
                "Электропитание · Exovance v2 & Rust Power Scheme Manager",
                "Power · Exovance v2 & Native Rust Power Scheme Manager",
            ),
            self.t(
                "Схема Exovance v2 (IDLEDISABLE=0) + полноценный нативный Rust-редактор всех схем, подгрупп и скрытых параметров питания Windows через powrprof.dll.",
                "Exovance v2 (IDLEDISABLE=0) + full native Rust Power Scheme Manager for all Windows schemes, subgroups, and hidden settings via powrprof.dll.",
            ),
        );
        ui.add_space(10.0);

        // 3-tab sub-navigation bar inside Power
        ui.horizontal_wrapped(|ui| {
            for (st, ru_lbl, en_lbl) in [
                (
                    PowerSubTab::ProfilesAndAudit,
                    "Профили и эталон Exovance v2",
                    "Profiles & Exovance v2 Audit",
                ),
                (
                    PowerSubTab::FullSchemeManager,
                    "★ Rust Power Scheme Manager (Все параметры)",
                    "★ Rust Power Scheme Manager (All Settings)",
                ),
                (
                    PowerSubTab::SchemeDiff,
                    "Сравнение схем (Diff AC/DC)",
                    "Compare Schemes (AC/DC Diff)",
                ),
            ] {
                let selected = self.power_subtab == st;
                let mut btn = egui::Button::new(
                    RichText::new(self.t(ru_lbl, en_lbl))
                        .size(13.0)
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
                        !self.busy,
                        egui::Button::new(
                            RichText::new(self.t(
                                "★ [EXOVANCE] Активировать Exovance v2 (Рекомендовано)",
                                "★ [EXOVANCE] Activate Exovance v2 (Recommended)",
                            ))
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
                        !self.busy,
                        egui::Button::new("[EXOVANCE] Exovance v2.3 (Arsenza)"),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ActivatePowerProfile(
                        PowerProfileChoice::Arsenza,
                    ));
                }
                if ui
                    .add_enabled(!self.busy, egui::Button::new("[LLC БАЗА] Balanced (LLC)"))
                    .clicked()
                {
                    self.send(WorkerCommand::ActivatePowerProfile(
                        PowerProfileChoice::LlcBalanced,
                    ));
                }
                if ui
                    .button(self.t("Панель Windows (powercfg.cpl)", "Windows Power CPL"))
                    .clicked()
                {
                    self.send(WorkerCommand::LaunchTool("power_cpl".into()));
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
                                format!("● {}", s.name)
                            } else {
                                s.name.clone()
                            })
                            .color(if s.active {
                                ACCENT_CYAN
                            } else {
                                TEXT_PRIMARY
                            }),
                        );
                        if ui.add_enabled(!self.busy && !s.active, btn).clicked() {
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
                    RichText::new(format!(
                        "{}: {} / {}",
                        self.t(
                            "Аудит активной схемы (эталон Exovance v2)",
                            "Active Scheme Audit (Exovance v2 Baseline)"
                        ),
                        snap.power.audit_passed,
                        snap.power.audit_total
                    ))
                    .size(15.0)
                    .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(guid) = snap.power.active_guid {
                        if ui
                            .add_enabled(
                                !self.busy,
                                egui::Button::new(
                                    RichText::new(self.t(
                                        "Исправить все отклонения (AC + DC)",
                                        "Fix All Mismatches (AC + DC)",
                                    ))
                                    .color(Color32::BLACK),
                                )
                                .fill(ACCENT_CYAN),
                            )
                            .clicked()
                        {
                            self.send(WorkerCommand::ApplyPowerBaseline(guid));
                        }
                    }
                });
            });

            ui.add_space(8.0);
            if let Some(guid) = snap.power.active_guid {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Быстрый переключатель C-States (IDLEDISABLE):")
                            .size(12.5)
                            .color(TEXT_SECONDARY),
                    );
                    if ui
                        .add_enabled(
                            !self.busy,
                            egui::Button::new(
                                "IDLEDISABLE = 0 (C-states Вкл · штатно для Exovance v2)",
                            ),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::SetPowerIdleDisable {
                            scheme: guid,
                            value: 0,
                        });
                    }
                    if ui
                        .add_enabled(
                            !self.busy,
                            egui::Button::new(
                                RichText::new("IDLEDISABLE = 1 (Выкл · +5°C нагрев)")
                                    .color(ACCENT_AMBER),
                            ),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::SetPowerIdleDisable {
                            scheme: guid,
                            value: 1,
                        });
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
                        ui.horizontal(|ui| {
                            pill_badge(
                                ui,
                                if item.ok { "OK" } else { "FIX" },
                                if item.ok { ACCENT_CYAN } else { ACCENT_AMBER },
                            );
                            ui.label(RichText::new(item.expectation).size(12.5));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("цель: {}", item.expected_label))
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

        if self.power_mgr_loaded_for != Some(scheme_id) && !self.busy {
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
                        .strong()
                        .color(ACCENT_LAVENDER),
                );
                for s in &snap.power.schemes {
                    let is_sel = s.id == scheme_id;
                    let lbl = if s.active {
                        format!("● {}", s.name)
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

        if self.power_mgr_tree.is_empty() {
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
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

            let q = self.power_mgr_search.trim().to_ascii_lowercase();
            let tree_snapshot = self.power_mgr_tree.clone();
            let mut matched_rows: Vec<(Uuid, String, power_manager::PowerSettingInfo)> = Vec::new();
            for sg in &tree_snapshot {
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
                        let hit = st.name.to_ascii_lowercase().contains(&q)
                            || st.description.to_ascii_lowercase().contains(&q)
                            || sg.name.to_ascii_lowercase().contains(&q)
                            || st.setting.to_string().contains(&q);
                        if !hit {
                            continue;
                        }
                    }
                    matched_rows.push((sg.id, sg.name.clone(), st.clone()));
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
                                    ui.label(RichText::new(&st.name).size(13.0).strong())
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

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let apply_lbl =
                                            if ru { "Применить" } else { "Apply" };
                                        let mut apply_btn = egui::Button::new(
                                            RichText::new(apply_lbl).size(12.0).strong().color(
                                                if dirty { Color32::WHITE } else { TEXT_PRIMARY },
                                            ),
                                        );
                                        if dirty {
                                            apply_btn = apply_btn.fill(ACCENT_VIOLET);
                                        }
                                        if ui.add_enabled(!busy, apply_btn).clicked() {
                                            pending_write =
                                                Some(WorkerCommand::WritePowerSetting {
                                                    scheme: scheme_id,
                                                    subgroup: *sg_id,
                                                    setting: st.setting,
                                                    name: st.name.clone(),
                                                    ac: draft.0,
                                                    dc: draft.1,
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
            ui,
            self.t("Сетевые адаптеры (Ethernet · NDIS / NetAdapterCx)", "Network Adapters (Wired Ethernet)"),
            self.t(
                "Автоопределение физических проводных адаптеров и стека драйвера (NetAdapterCx vs NDIS) с живой проверкой ключей.",
                "Auto-detection of physical wired Ethernet adapters and driver stack (NetAdapterCx vs NDIS) with live Registry audit.",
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
                        "PCIe Ethernet"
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
                        self.selected_nic_idx = i;
                    }
                }
            });
            ui.add_space(6.0);
        }

        let nic =
            &snap.network_adapters[self.selected_nic_idx.min(snap.network_adapters.len() - 1)];
        let idx_vec = vec![nic.adapter.subkey_index.clone()];

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&nic.adapter.driver_desc).size(16.0).strong());
                pill_badge(ui, nic.adapter.driver_stack.label(), ACCENT_CYAN);
                if nic.adapter.is_usb_or_rndis {
                    pill_badge(ui, "USB / RNDIS", ACCENT_AMBER);
                } else {
                    pill_badge(ui, "PCIe Ethernet", ACCENT_VIOLET);
                }
                pill_badge(
                    ui,
                    &format!("Service: {}", nic.adapter.service),
                    TEXT_MUTED,
                );
            });
            ui.label(
                RichText::new(format!(
                    "Драйвер: {}  ·  Дата: {}  ·  {}  ·  Файл: {}  ·  INF: {}",
                    nic.adapter.driver_version.as_deref().unwrap_or("—"),
                    nic.adapter.driver_date.as_deref().unwrap_or("—"),
                    nic.adapter.provider_name.as_deref().unwrap_or("—"),
                    nic.adapter.sys_file.as_deref().unwrap_or("—"),
                    nic.adapter.inf_path.as_deref().unwrap_or("—")
                ))
                .size(12.0)
                .color(ACCENT_CYAN),
            );
            ui.label(
                RichText::new(format!("HKLM\\{}", nic.adapter.class_subkey))
                    .monospace()
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(10.0);

            // 4 Live Network Breakdown Counters
            ui.columns(4, |cols| {
                net_metric_card(
                    &mut cols[0],
                    self.t("Green Ethernet / EEE Выкл", "Green Ethernet / EEE Off"),
                    nic.green_eee_summary.applied,
                    nic.green_eee_summary.total,
                );
                net_metric_card(
                    &mut cols[1],
                    self.t("Экономия энергии Выкл", "NIC Powersaving Off"),
                    nic.powersaving_summary.applied,
                    nic.powersaving_summary.total,
                );
                net_metric_card(
                    &mut cols[2],
                    self.t("Сетевая база LLC", "LLC Core Tweaks"),
                    nic.original_llc_summary.applied,
                    nic.original_llc_summary.total,
                );
                net_metric_card(
                    &mut cols[3],
                    self.t("Exovance RSC/USO Выкл", "Exovance RSC/USO Off"),
                    nic.rsc_uso_off_summary.applied,
                    nic.rsc_uso_off_summary.total,
                );
            });
            ui.add_space(12.0);

            // 3 Crystal-Clear Profile Cards explaining EXOVANCE vs LLC!
            ui.columns(3, |cols| {
                card_alt_frame().show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        origin_badge(ui, TweakOrigin::ExovanceAndLlc, self.ru);
                        ui.label(RichText::new("Esports Low-Jitter").strong());
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(self.t(
                                "ВСЁ сразу: отключает Green Ethernet, EEE, GigaLite, ASPM, Wake-on-LAN и экономию энергии (63) + буферы/IntMod/RSS из LLC (64) + отключает RSC/USO/URO для минимального джиттера.",
                                "Complete pack: disables Green Ethernet, EEE, ASPM, WOL & powersaving (63) + LLC buffers/IntMod/RSS (64) + disables RSC/USO/URO for lowest jitter.",
                            ))
                            .size(11.5)
                            .color(TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                    ui.add_space(6.0);
                    if ui
                        .add_enabled(
                            !self.busy,
                            egui::Button::new(
                                RichText::new(format!(
                                    "Применить ({}/{})",
                                    nic.esports_summary.applied, nic.esports_summary.total
                                ))
                                .strong()
                                .color(Color32::WHITE),
                            )
                            .fill(ACCENT_VIOLET),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::ApplyNetwork {
                            adapter_indices: idx_vec.clone(),
                            mode: NetworkMode::EsportsLowJitter,
                        });
                    }
                });

                card_alt_frame().show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        origin_badge(ui, TweakOrigin::Llc, self.ru);
                        ui.label(RichText::new("Original LLC v2").strong());
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(self.t(
                                "Оригинальный пресет LLC из CMD: буферы 4096, InterruptModeration=0, RSS=1, RSC=1, USO=1. ВАЖНО: сам по себе НЕ включает блок отключения Green Ethernet и экономии энергии!",
                                "Original LLC CMD preset: 4096 buffers, IntMod=0, RSS=1, RSC=1, USO=1. Note: does NOT include Green Ethernet / powersaving off!",
                            ))
                            .size(11.5)
                            .color(TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                    ui.add_space(6.0);
                    if ui
                        .add_enabled(
                            !self.busy,
                            egui::Button::new(format!(
                                "Применить LLC ({}/{})",
                                nic.original_llc_summary.applied, nic.original_llc_summary.total
                            )),
                        )
                        .clicked()
                    {
                        self.send(WorkerCommand::ApplyNetwork {
                            adapter_indices: idx_vec.clone(),
                            mode: NetworkMode::OriginalLlc,
                        });
                    }
                });

                card_alt_frame().show(&mut cols[2], |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        origin_badge(ui, TweakOrigin::Exovance, self.ru);
                        ui.label(RichText::new(self.t("Только энергия Выкл", "Powersaving Off Only")).strong());
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(self.t(
                                "Отключает ТОЛЬКО Green Ethernet, EEE, AdvancedEEE, GigaLite, ASPM, CLKREQ, PowerSavingMode, Selective Suspend и WOL (63 ключа). Буферы и offload не трогает.",
                                "Disables ONLY Green Ethernet, EEE, GigaLite, ASPM, PowerSavingMode, Selective Suspend & WOL (63 keys). Leaves offloads/buffers untouched.",
                            ))
                            .size(11.5)
                            .color(TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(
                                !self.busy,
                                egui::Button::new(
                                    RichText::new(format!(
                                        "Откл. ({}/{})",
                                        nic.powersaving_summary.applied,
                                        nic.powersaving_summary.total
                                    ))
                                    .color(Color32::BLACK),
                                )
                                .fill(ACCENT_CYAN),
                            )
                            .clicked()
                        {
                            self.send(WorkerCommand::ApplyNetwork {
                                adapter_indices: idx_vec.clone(),
                                mode: NetworkMode::PowersavingOff,
                            });
                        }
                        if ui
                            .add_enabled(
                                !self.busy,
                                egui::Button::new(
                                    RichText::new(self.t("Сбросить всё", "Reset All"))
                                        .color(ACCENT_CRIMSON),
                                )
                                .stroke(Stroke::new(1.0_f32, ACCENT_CRIMSON)),
                            )
                            .clicked()
                        {
                            self.send(WorkerCommand::ApplyNetwork {
                                adapter_indices: idx_vec,
                                mode: NetworkMode::Revert,
                            });
                        }
                    });
                });
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .button(if self.net_show_keys {
                        self.t("Скрыть таблицу ключей ▲", "Hide Key Table ▲")
                    } else {
                        self.t(
                            "Показать все сетевые ключи в реестре ▼",
                            "Inspect Network Registry Keys ▼",
                        )
                    })
                    .clicked()
                {
                    self.net_show_keys = !self.net_show_keys;
                }
                if self.net_show_keys {
                    let net_hint = self
                        .t("Поиск ключа (Rss, EEE, ASPM...)", "Search key...")
                        .to_string();
                    ui.add(
                        egui::TextEdit::singleline(&mut self.net_search)
                            .desired_width(220.0)
                            .hint_text(net_hint),
                    );
                }
            });

            if self.net_show_keys {
                ui.add_space(8.0);
                let q = self.net_search.trim().to_ascii_lowercase();
                let filtered: Vec<RegEntryAudit> = nic
                    .esports_rows
                    .iter()
                    .filter(|r| q.is_empty() || r.name.to_ascii_lowercase().contains(&q))
                    .cloned()
                    .collect();
                render_audit_mini_table(ui, &filtered, self.ru);
            }
        });
    }

    fn render_services(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.t("Службы Windows (Live Registry Start Mode)", "Windows Services (Live Start Mode)"),
            self.t(
                "Реальное значение параметра Start в HKLM\\SYSTEM\\CurrentControlSet\\Services\\<Service>.",
                "Live Start value in HKLM\\SYSTEM\\CurrentControlSet\\Services\\<Service>.",
            ),
        );
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(
                            RichText::new(self.t(
                                "[EXOVANCE] Отключить безопасные службы (11)",
                                "[EXOVANCE] Disable Safe Services (11)",
                            ))
                            .color(Color32::WHITE),
                        )
                        .fill(ACCENT_VIOLET),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyOps {
                        title: "Services: Disable Safe (11)".into(),
                        ops: tweaks::services_safe_disable_ops(),
                    });
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(self.t(
                            "[LLC БАЗА] Отключить полный список (19)",
                            "[LLC BASE] Disable Full List (19)",
                        )),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyOps {
                        title: "Services: Disable Full (19)".into(),
                        ops: tweaks::services_full_disable_ops(),
                    });
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(
                            RichText::new(
                                self.t("Восстановить дефолт Windows", "Restore Windows Defaults"),
                            )
                            .color(ACCENT_CYAN),
                        ),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyOps {
                        title: "Services: Restore Windows Defaults".into(),
                        ops: tweaks::services_restore_defaults_ops(),
                    });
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
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [230.0, 18.0],
                                egui::Label::new(RichText::new(svc.name).monospace().size(12.5)),
                            );
                            if svc.in_safe_list {
                                pill_badge(ui, "SAFE", ACCENT_VIOLET);
                            } else {
                                pill_badge(ui, "FULL", TEXT_MUTED);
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
                                    "{}: {}",
                                    self.t("Дефолт", "Default"),
                                    ServiceStateRow::start_mode_label(
                                        Some(svc.default_start),
                                        self.ru
                                    )
                                ))
                                .size(11.5)
                                .color(TEXT_MUTED),
                            );

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let subkey =
                                    format!(r"SYSTEM\CurrentControlSet\Services\{}", svc.name);
                                if svc.current_start == Some(4) {
                                    if ui
                                        .add_enabled(
                                            !self.busy,
                                            egui::Button::new(self.t("Включить", "Restore"))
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
                                            !self.busy,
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
                            });
                        });
                    });
            }
        });
    }

    fn render_tools_and_cmd(&mut self, ui: &mut egui::Ui) {
        section_header(
            ui,
            self.t("Утилиты и опциональный CMD-мост", "Tools & Optional CMD Bridge"),
            self.t(
                "Основные твики работают нативно в GUI без окон CMD. Здесь можно запустить встроенные утилиты или при желании открыть классическое окно CMD для расширенных разделов.",
                "Core tweaks run natively in GUI with zero CMD windows. Launch bundled tools or open an explicit CMD window for legacy PowerShell sections here.",
            ),
        );
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.t("ВСТРОЕННЫЕ УТИЛИТЫ", "BUNDLED TOOLS"))
                    .size(11.5)
                    .strong()
                    .color(ACCENT_LAVENDER),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new("NVIDIA Profile Inspector (NVPI-R)"),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::LaunchTool("nvpi".into()));
                }
                if ui
                    .add_enabled(!self.busy, egui::Button::new("Exovance Device Tweaker"))
                    .clicked()
                {
                    self.send(WorkerCommand::LaunchTool("device_tweaker".into()));
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(self.t(
                            "Макс. герцовка мониторов (Max Hz)",
                            "Set Max Display Refresh Rate",
                        )),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::ApplyMaxRefreshRate);
                }
                if let Some(root) = &self.data_root {
                    if ui
                        .button(self.t(
                            "Открыть папку логов и бэкапов",
                            "Open Logs & Backups Folder",
                        ))
                        .clicked()
                    {
                        let _ = std::fs::create_dir_all(root);
                        let _ = host::open_folder(root);
                    }
                }
            });
        });

        ui.add_space(12.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.t(
                    "ОПЦИОНАЛЬНОЕ ОКНО CMD / POWERSHELL (ТОЛЬКО ПО НАЖАТИЮ)",
                    "OPTIONAL CMD / POWERSHELL BRIDGE (ON-DEMAND ONLY)",
                ))
                .size(11.5)
                .strong()
                .color(ACCENT_AMBER),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(self.t(
                    "При нажатии откроется отдельное консольное окно Exovance с живым выводом для дополнительных разделов (QOL, Autostart, Powersaving, Drivers, Auto).",
                    "Clicking opens a dedicated controlled console window for legacy PowerShell sections (QOL, Autostart, Powersaving, Drivers, Auto).",
                ))
                .size(12.5)
                .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (route, label) in [
                    ("qol", "QOL (CMD)"),
                    ("autostart", "Autostart (CMD)"),
                    ("powersaving", "Powersaving (CMD)"),
                    ("drivers", "Drivers (CMD)"),
                    ("autoRegistryTweaks", "Auto Registry Tweaks (CMD)"),
                ] {
                    if ui.add_enabled(!self.busy, egui::Button::new(label)).clicked() {
                        self.send(WorkerCommand::LaunchLegacyCmd(route.into()));
                    }
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(self.t("Открыть классический TUI (--tui)", "Open Classic TUI (--tui)")),
                    )
                    .clicked()
                {
                    self.send(WorkerCommand::LaunchTool("cmd_legacy_tui".into()));
                }
            });
        });
    }

    fn render_recovery(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        section_header(
            ui,
            self.t("Резервные копии и откат реестра (JSON)", "Registry Backups & 1-Click Rollback"),
            self.t(
                "Перед каждым изменением Exovance автоматически сохраняет точные исходные значения и типы реестра.",
                "Before every change, Exovance saves an exact JSON snapshot of original Registry values and types.",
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

        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!(
                        "{} ({})",
                        self.t("Сохранённые снимки", "Saved Snapshots"),
                        snap.backups.len()
                    ))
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
                                    ui.label(RichText::new(&b.title).strong().size(13.0));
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

            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                if let (Some(path), Some(preview)) = (
                    self.selected_backup_path.clone(),
                    self.selected_backup_preview.clone(),
                ) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&preview.title).size(15.0).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !self.busy,
                                    egui::Button::new(
                                        RichText::new(self.t("Восстановить снимок", "Restore Snapshot"))
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(ACCENT_VIOLET),
                                )
                                .clicked()
                            {
                                self.send(WorkerCommand::RestoreBackup(path));
                            }
                        });
                    });
                    ui.label(
                        RichText::new(format!(
                            "{} · {} записей",
                            preview.created_at,
                            preview.entries.len()
                        ))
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
                                    Some(val) => format!("→ {}", val.display_short()),
                                    None => self.t("→ УДАЛИТЬ (ключа не было)", "→ DELETE (did not exist)").into(),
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
        });
    }
}

fn draw_exovance_emblem(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = size * 0.46;
    let hex: Vec<egui::Pos2> = (0..6)
        .map(|i| {
            let angle = std::f32::consts::FRAC_PI_6 + (i as f32) * std::f32::consts::FRAC_PI_3;
            egui::pos2(c.x + r * angle.cos(), c.y + r * angle.sin())
        })
        .collect();
    p.add(egui::Shape::convex_polygon(
        hex,
        Color32::from_rgba_unmultiplied(139, 92, 246, 55),
        Stroke::new(1.5_f32, ACCENT_VIOLET),
    ));
    // Inner lightning / pulse glyph
    let pts = vec![
        egui::pos2(c.x - r * 0.42, c.y + r * 0.05),
        egui::pos2(c.x - r * 0.12, c.y + r * 0.05),
        egui::pos2(c.x + r * 0.04, c.y - r * 0.38),
        egui::pos2(c.x + r * 0.16, c.y + r * 0.34),
        egui::pos2(c.x + r * 0.42, c.y - r * 0.04),
    ];
    p.add(egui::Shape::line(pts, Stroke::new(1.6_f32, ACCENT_CYAN)));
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
        NavTab::ToolsAndCmd => {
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
    let thickness = 4.5_f32;
    p.circle_stroke(c, radius, Stroke::new(thickness, BG_INPUT));
    let clamped = ratio.clamp(0.0, 1.0);
    if clamped > 0.001 {
        let steps = ((clamped * 48.0).ceil() as usize).max(2);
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
        FontId::new(size * 0.24, FontFamily::Proportional),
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
        ui.label(RichText::new(header).size(11.0).strong().color(accent));
        ui.add_space(4.0);
        if drivers.is_empty() {
            ui.label(RichText::new("—").size(12.0).color(TEXT_MUTED));
        } else {
            for d in drivers.iter().take(4) {
                ui.add(egui::Label::new(RichText::new(&d.name).size(12.5).strong()).wrap());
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

fn kpi_tile(ui: &mut egui::Ui, label: &str, value: &str, sub: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(10.5).strong().color(TEXT_MUTED));
        ui.label(RichText::new(value).size(22.0).strong().color(color));
        ui.label(RichText::new(sub).size(11.5).color(TEXT_SECONDARY));
    });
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

fn section_header(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(24.0).strong().color(TEXT_PRIMARY));
    ui.add_space(2.0);
    ui.label(RichText::new(subtitle).size(13.5).color(TEXT_SECONDARY));
}

fn pill_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 30);
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 120),
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(text).size(11.0).strong().color(color))
                    .wrap_mode(egui::TextWrapMode::Extend),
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
        ui.label(RichText::new(title).size(11.0).color(TEXT_SECONDARY));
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
                        ui.horizontal(|ui| {
                            render_diff_badge(ui, row.status, ru);
                            ui.label(RichText::new(&row.name).monospace().size(12.0).strong())
                                .on_hover_text(format!(
                                    "{}\\{}\\{}",
                                    row.hive.as_prefix(),
                                    row.subkey,
                                    row.name
                                ));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let tgt = row
                                    .target
                                    .as_ref()
                                    .map_or_else(|| "DELETE".into(), RegValue::display_short);
                                let cur = row
                                    .current
                                    .as_ref()
                                    .map_or_else(|| "—".into(), RegValue::display_short);
                                ui.label(
                                    RichText::new(format!("{cur}  →  {tgt}"))
                                        .monospace()
                                        .size(11.5)
                                        .color(TEXT_SECONDARY),
                                );
                            });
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
