pub mod canvas;
pub mod chip_diagram;
pub mod dialogs;
pub mod menu;
pub mod render_boards;

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::chips::catalog::find_spec;
use crate::i18n::{self, Language};
use crate::io::circuit_file::{self, LoadError};
use crate::io::cross_ref::{self, CrossRefFormat};
use crate::model::board::BoardKind;
use crate::model::ColorRef;
use crate::sim::{ChipMountRejectReason, ConnectRejectReason, Workspace};
use crate::ui::canvas::{net_type_label, BoardContextRequest, InteractionMode};
use crate::ui::dialogs::{ActiveDialog, DialogOutcome, MsgKind, PendingAction};
use crate::ui::menu::{MenuCommand, ToolbarState};

const MAX_UNDO_HISTORY: usize = 64;
const MAX_RECENT_WIRE_COLORS: usize = 6;
const MIN_ZOOM: f32 = 0.5;
const MAX_ZOOM: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TitleMode {
    Initial,
    NewCircuit,
    FilePath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileDialogKind {
    Open,
    SaveAs { after_save: Option<PendingAction> },
    ExportCrossRef(CrossRefFormat),
}

struct PendingFileDialog {
    kind: FileDialogKind,
    rx: Receiver<Option<PathBuf>>,
}

struct StatusHint {
    text: String,
    is_warning: bool,
    expires_at: Instant,
}

#[derive(Debug, Clone, Copy)]
struct BoardContextMenuState {
    req: BoardContextRequest,
    just_opened: bool,
}

pub struct ConstructorApp {
    pub language: Language,
    pub workspace: Workspace,
    pub undo_stack: Vec<Workspace>,
    pub redo_stack: Vec<Workspace>,
    pub zoom: f32,
    pub ic_search: String,
    pub is_modified: bool,
    pub is_new_circuit: bool,
    pub current_file_path: Option<PathBuf>,
    title_mode: TitleMode,
    pub window_title: String,
    pub custom_colors: [ColorRef; 16],
    /// Up to 6 recently used non-red/non-black wire colors (shown alongside pinned Red & Black).
    pub recent_wire_colors: Vec<ColorRef>,
    pub interaction_mode: InteractionMode,
    pub active_dialog: Option<ActiveDialog>,
    pending_file_dialog: Option<PendingFileDialog>,
    board_context_menu: Option<BoardContextMenuState>,
    status_hint: Option<StatusHint>,
    canvas_hover_hint: Option<&'static str>,
    diagram_open: bool,
    diagram_selected_chip: usize,
    hovered_chip_pin: Option<(usize, usize)>,
    pub cursor_coords: (i32, i32),
    pub last_timer_tick: Instant,
    pub allow_close: bool,
}

impl Default for ConstructorApp {
    fn default() -> Self {
        let language = Language::default();
        let initial_title = i18n::tr(language).app_title.to_string();
        Self {
            language,
            workspace: Workspace::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            zoom: 1.0,
            ic_search: String::new(),
            is_modified: false,
            is_new_circuit: true,
            current_file_path: None,
            title_mode: TitleMode::Initial,
            window_title: initial_title,
            custom_colors: dialogs::default_custom_colors(),
            recent_wire_colors: Vec::new(),
            interaction_mode: InteractionMode::Idle,
            active_dialog: None,
            pending_file_dialog: None,
            board_context_menu: None,
            status_hint: None,
            canvas_hover_hint: None,
            diagram_open: false,
            diagram_selected_chip: 0,
            hovered_chip_pin: None,
            cursor_coords: (0, 0),
            last_timer_tick: Instant::now(),
            allow_close: false,
        }
    }
}

impl ConstructorApp {
    fn set_title(&mut self, ctx: &egui::Context, title: String) {
        if self.window_title != title {
            self.window_title = title.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        }
    }

    fn refresh_localized_title(&mut self, ctx: &egui::Context) {
        let s = i18n::tr(self.language);
        match self.title_mode {
            TitleMode::Initial => self.set_title(ctx, s.app_title.to_string()),
            TitleMode::NewCircuit => self.set_title(ctx, s.new_circuit_title.to_string()),
            TitleMode::FilePath => {}
        }
    }

    fn set_status_hint(&mut self, text: impl Into<String>, is_warning: bool) {
        self.status_hint = Some(StatusHint {
            text: text.into(),
            is_warning,
            expires_at: Instant::now() + Duration::from_secs(5),
        });
    }

    /// Record a wire color actually used on the simulator into the quick-select strip
    /// (Red and Black are always pinned; up to 6 additional colors are kept, max 8 total).
    pub fn record_used_wire_color(&mut self, color: ColorRef) {
        let red = ColorRef::from_rgb(255, 0, 0);
        let black = ColorRef::from_rgb(0, 0, 0);
        if color == red || color == black {
            return;
        }
        if self.recent_wire_colors.contains(&color) {
            return;
        }
        if self.recent_wire_colors.len() >= MAX_RECENT_WIRE_COLORS {
            self.recent_wire_colors.remove(0);
        }
        self.recent_wire_colors.push(color);
    }

    /// Prune any dynamic wire colors that no longer have any wires on the canvas,
    /// and backfill (up to 6) from existing wires (e.g. after Undo/Redo).
    /// Red and Black remain pinned separately and are never removed.
    pub fn sync_recent_wire_colors(&mut self) {
        let red = ColorRef::from_rgb(255, 0, 0);
        let black = ColorRef::from_rgb(0, 0, 0);
        self.recent_wire_colors
            .retain(|c| self.workspace.wires.iter().any(|w| w.color == *c));
        for w in &self.workspace.wires {
            if self.recent_wire_colors.len() >= MAX_RECENT_WIRE_COLORS {
                break;
            }
            if w.color != red && w.color != black && !self.recent_wire_colors.contains(&w.color) {
                self.recent_wire_colors.push(w.color);
            }
        }
    }

    fn push_undo_snapshot(&mut self, snapshot: Workspace) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(snapshot);
        self.redo_stack.clear();
    }

    fn perform_undo(&mut self) {
        if self.workspace.power_on {
            let s = i18n::tr(self.language);
            self.set_status_hint(s.status_power_lock_undo, true);
            return;
        }
        if let Some(prev) = self.undo_stack.pop() {
            let keep_color = self.workspace.active_wire_color;
            let current = std::mem::replace(&mut self.workspace, prev);
            self.workspace.active_wire_color = keep_color;
            self.workspace.rebuild_netlist();
            self.workspace.run_simulation();
            self.sync_recent_wire_colors();
            self.redo_stack.push(current);
            self.is_modified = true;
        }
    }

    fn perform_redo(&mut self) {
        if self.workspace.power_on {
            let s = i18n::tr(self.language);
            self.set_status_hint(s.status_power_lock_undo, true);
            return;
        }
        if let Some(next) = self.redo_stack.pop() {
            let keep_color = self.workspace.active_wire_color;
            let current = std::mem::replace(&mut self.workspace, next);
            self.workspace.active_wire_color = keep_color;
            self.workspace.rebuild_netlist();
            self.workspace.run_simulation();
            self.sync_recent_wire_colors();
            self.undo_stack.push(current);
            self.is_modified = true;
        }
    }

    fn show_error(&mut self, title: &str, body: &str) {
        self.active_dialog = Some(ActiveDialog::Message {
            title: title.to_string(),
            body: body.to_string(),
            kind: MsgKind::Error,
            follow_up: None,
        });
    }

    fn show_warning(&mut self, title: &str, body: &str) {
        self.active_dialog = Some(ActiveDialog::Message {
            title: title.to_string(),
            body: body.to_string(),
            kind: MsgKind::Warning,
            follow_up: None,
        });
    }

    fn show_warning_with_followup(&mut self, t1: &str, b1: &str, t2: &str, b2: &str) {
        self.active_dialog = Some(ActiveDialog::Message {
            title: t1.to_string(),
            body: b1.to_string(),
            kind: MsgKind::Warning,
            follow_up: Some(Box::new((t2.to_string(), b2.to_string(), MsgKind::Error))),
        });
    }

    fn show_oscillation_alert(&mut self) {
        let s = i18n::tr(self.language);
        self.active_dialog = Some(ActiveDialog::Message {
            title: s.title_info.to_string(),
            body: s.err_oscillation.to_string(),
            kind: MsgKind::Info,
            follow_up: None,
        });
    }

    fn handle_command(&mut self, ctx: &egui::Context, cmd: MenuCommand) {
        match cmd {
            MenuCommand::Nuevo => self.request_lifecycle_action(ctx, PendingAction::Nuevo),
            MenuCommand::Recuperar => self.request_lifecycle_action(ctx, PendingAction::Recuperar),
            MenuCommand::Salir => self.request_lifecycle_action(ctx, PendingAction::Salir),
            MenuCommand::Almacenar => {
                if self.is_new_circuit {
                    self.start_save_circuit_as(ctx, None);
                } else {
                    let _ = self.save_circuit_current(ctx);
                }
            }
            MenuCommand::AlmacenarEn => {
                self.start_save_circuit_as(ctx, None);
            }
            MenuCommand::ToggleChipDiagram => {
                self.diagram_open = !self.diagram_open;
                if self.diagram_open && !self.workspace.chips.is_empty() {
                    self.diagram_selected_chip = self
                        .diagram_selected_chip
                        .min(self.workspace.chips.len() - 1);
                }
            }
            MenuCommand::OpenCrossReference => {
                self.active_dialog = Some(ActiveDialog::CrossReference);
            }
            MenuCommand::Undo => self.perform_undo(),
            MenuCommand::Redo => self.perform_redo(),
            MenuCommand::ZoomIn => {
                self.zoom = (self.zoom * 1.15).clamp(MIN_ZOOM, MAX_ZOOM);
            }
            MenuCommand::ZoomOut => {
                self.zoom = (self.zoom / 1.15).clamp(MIN_ZOOM, MAX_ZOOM);
            }
            MenuCommand::ZoomReset => {
                self.zoom = 1.0;
            }
            MenuCommand::ChooseWireColor => {
                let (r, g, b) = self.workspace.active_wire_color.to_rgb();
                self.active_dialog = Some(ActiveDialog::ColorPicker {
                    selected_rgb: [r, g, b],
                    selected_custom_slot: 0,
                });
            }
            MenuCommand::SetWireColor(col) => {
                self.workspace.active_wire_color = col;
            }
            MenuCommand::AddBoard(kind) => {
                let snap = self.workspace.clone();
                self.workspace.add_board(kind);
                self.push_undo_snapshot(snap);
                self.is_modified = true;
            }
            MenuCommand::AddChip(menu_id) => {
                let snap = self.workspace.clone();
                if self.workspace.add_chip(menu_id).is_some() {
                    self.push_undo_snapshot(snap);
                    self.is_modified = true;
                    let s = i18n::tr(self.language);
                    let name = find_spec(menu_id)
                        .map(|sp| sp.silkscreen())
                        .unwrap_or_default();
                    self.set_status_hint(format!("{name}: {}", s.status_chip_added), false);
                }
            }
            MenuCommand::SetLanguage(lang) => {
                self.language = lang;
                self.refresh_localized_title(ctx);
            }
            MenuCommand::HowToUse => {
                self.active_dialog = Some(ActiveDialog::HowToUse);
            }
            MenuCommand::About => {
                self.active_dialog = Some(ActiveDialog::About);
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) -> Option<MenuCommand> {
        ctx.input(|i| {
            if i.key_pressed(egui::Key::F1) {
                return Some(MenuCommand::HowToUse);
            }
            let cmd = i.modifiers.ctrl || i.modifiers.command;
            if !cmd {
                return None;
            }
            if i.key_pressed(egui::Key::N) {
                Some(MenuCommand::Nuevo)
            } else if i.key_pressed(egui::Key::O) {
                Some(MenuCommand::Recuperar)
            } else if i.key_pressed(egui::Key::S) && i.modifiers.shift {
                Some(MenuCommand::AlmacenarEn)
            } else if i.key_pressed(egui::Key::S) {
                Some(MenuCommand::Almacenar)
            } else if i.key_pressed(egui::Key::Z) && i.modifiers.shift {
                Some(MenuCommand::Redo)
            } else if i.key_pressed(egui::Key::Z) {
                Some(MenuCommand::Undo)
            } else if i.key_pressed(egui::Key::Y) {
                Some(MenuCommand::Redo)
            } else if i.key_pressed(egui::Key::Num0) {
                Some(MenuCommand::ZoomReset)
            } else {
                None
            }
        })
    }

    /// Implements the shared power-ON + unsaved-changes confirmation flow (`CLONE_SPEC.md` §3.4 & §9).
    fn request_lifecycle_action(&mut self, ctx: &egui::Context, action: PendingAction) {
        let s = i18n::tr(self.language);
        if self.workspace.power_on {
            let msg = match action {
                PendingAction::Nuevo => s.err_power_before_new,
                PendingAction::Recuperar => s.err_power_before_open,
                PendingAction::Salir => s.err_power_before_exit,
            };
            self.show_error(s.title_info, msg);
            return;
        }
        if self.is_modified {
            self.active_dialog = Some(ActiveDialog::ConfirmSave { pending: action });
            return;
        }
        self.execute_lifecycle_action(ctx, action);
    }

    fn execute_lifecycle_action(&mut self, ctx: &egui::Context, action: PendingAction) {
        let s = i18n::tr(self.language);
        match action {
            PendingAction::Nuevo => {
                self.workspace.initialize_default();
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.recent_wire_colors.clear();
                self.interaction_mode = InteractionMode::Idle;
                self.is_new_circuit = true;
                self.is_modified = false;
                self.current_file_path = None;
                self.title_mode = TitleMode::NewCircuit;
                self.set_title(ctx, s.new_circuit_title.to_string());
            }
            PendingAction::Recuperar => {
                self.open_circuit(ctx);
            }
            PendingAction::Salir => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// Non-blocking `RecuperaCircuito`.
    fn open_circuit(&mut self, ctx: &egui::Context) {
        if self.pending_file_dialog.is_some() {
            return;
        }
        let s = i18n::tr(self.language);
        let filter_circuits = s.filter_circuits.to_string();
        let filter_all = s.filter_all.to_string();
        let ctx_clone = ctx.clone();
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .add_filter(&filter_circuits, &["txt"])
                .add_filter(&filter_all, &["*"])
                .pick_file();
            let _ = tx.send(picked);
            ctx_clone.request_repaint();
        });

        self.pending_file_dialog = Some(PendingFileDialog {
            kind: FileDialogKind::Open,
            rx,
        });
    }

    fn finish_open_circuit(&mut self, ctx: &egui::Context, picked: Option<PathBuf>) {
        let s = i18n::tr(self.language);
        let Some(path) = picked else {
            self.show_warning(s.err_file_title, s.err_file_name);
            return;
        };

        match circuit_file::load_from_file(&path) {
            Ok(loaded_ws) => {
                crate::debug_log::log_line(
                    "LOAD",
                    &format!(
                        "Loaded {} ({} boards, {} wires, {} chips)",
                        path.display(),
                        loaded_ws.boards.len(),
                        loaded_ws.wires.len(),
                        loaded_ws.chips.len()
                    ),
                );
                let keep_color = self.workspace.active_wire_color;
                self.workspace = loaded_ws;
                self.workspace.active_wire_color = keep_color;
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.recent_wire_colors.clear();
                let loaded_colors: Vec<ColorRef> =
                    self.workspace.wires.iter().map(|w| w.color).collect();
                for col in loaded_colors {
                    self.record_used_wire_color(col);
                }
                self.interaction_mode = InteractionMode::Idle;
                self.is_new_circuit = false;
                self.is_modified = false;
                let title = path.to_string_lossy().to_string();
                self.current_file_path = Some(path);
                self.title_mode = TitleMode::FilePath;
                self.set_title(ctx, title);
            }
            Err(LoadError::IoError) | Err(LoadError::ParseError) => {
                self.show_warning(s.err_file_title, s.err_file_read);
            }
            Err(LoadError::WrongVersion) => {
                self.show_warning(s.err_version_title, s.err_version_body);
            }
        }
    }

    /// Non-blocking `GuardaCircuitoComo`.
    fn start_save_circuit_as(&mut self, ctx: &egui::Context, after_save: Option<PendingAction>) {
        if self.pending_file_dialog.is_some() {
            return;
        }
        let s = i18n::tr(self.language);
        let filter_known = s.filter_known.to_string();
        let filter_all = s.filter_all.to_string();
        let ctx_clone = ctx.clone();
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .add_filter(&filter_known, &["txt"])
                .add_filter(&filter_all, &["*"])
                .set_file_name("circuito.txt")
                .save_file();
            let _ = tx.send(picked);
            ctx_clone.request_repaint();
        });

        self.pending_file_dialog = Some(PendingFileDialog {
            kind: FileDialogKind::SaveAs { after_save },
            rx,
        });
    }

    fn finish_save_circuit_as(
        &mut self,
        ctx: &egui::Context,
        picked: Option<PathBuf>,
        after_save: Option<PendingAction>,
    ) {
        let s = i18n::tr(self.language);
        let Some(mut path) = picked else {
            self.show_warning_with_followup(
                s.err_file_title,
                s.err_new_not_saved,
                s.title_info,
                s.err_new_save_failed,
            );
            return;
        };

        if path.extension().is_none() {
            path.set_extension("txt");
        }

        if circuit_file::save_to_file(&self.workspace, &path).is_err() {
            self.show_warning_with_followup(
                s.err_file_title,
                s.err_file_cannot_save,
                s.title_info,
                s.err_new_save_failed,
            );
            return;
        }

        self.is_new_circuit = false;
        self.is_modified = false;
        let title = path.to_string_lossy().to_string();
        self.current_file_path = Some(path);
        self.title_mode = TitleMode::FilePath;
        self.set_title(ctx, title);

        if let Some(action) = after_save {
            self.execute_lifecycle_action(ctx, action);
        }
    }

    fn save_circuit_current(&mut self, ctx: &egui::Context) -> bool {
        let s = i18n::tr(self.language);
        let Some(path) = self.current_file_path.clone() else {
            self.start_save_circuit_as(ctx, None);
            return false;
        };
        if circuit_file::save_to_file(&self.workspace, &path).is_err() {
            self.show_warning_with_followup(
                s.err_file_title,
                s.err_file_cannot_save,
                s.title_info,
                s.err_save_failed,
            );
            return false;
        }
        self.is_modified = false;
        let title = path.to_string_lossy().to_string();
        self.title_mode = TitleMode::FilePath;
        self.set_title(ctx, title);
        true
    }

    fn start_export_cross_ref(&mut self, ctx: &egui::Context, fmt: CrossRefFormat) {
        if self.pending_file_dialog.is_some() {
            return;
        }
        let s = i18n::tr(self.language);
        let ext = fmt.extension().to_string();
        let filter_name = match fmt {
            CrossRefFormat::Csv => "CSV (*.csv)".to_string(),
            CrossRefFormat::Markdown => "Markdown (*.md)".to_string(),
            CrossRefFormat::ExcelXls => "Excel (*.xls)".to_string(),
        };
        let filter_all = s.filter_all.to_string();
        let default_name = fmt.default_filename().to_string();
        let ctx_clone = ctx.clone();
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .add_filter(&filter_name, &[ext.as_str()])
                .add_filter(&filter_all, &["*"])
                .set_file_name(&default_name)
                .save_file();
            let _ = tx.send(picked);
            ctx_clone.request_repaint();
        });

        self.pending_file_dialog = Some(PendingFileDialog {
            kind: FileDialogKind::ExportCrossRef(fmt),
            rx,
        });
    }

    fn finish_export_cross_ref(&mut self, fmt: CrossRefFormat, picked: Option<PathBuf>) {
        let Some(mut path) = picked else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension(fmt.extension());
        }
        let tables = cross_ref::build_cross_reference(&self.workspace, self.language);
        let content = match fmt {
            CrossRefFormat::Csv => cross_ref::export_csv(&tables, self.language),
            CrossRefFormat::Markdown => cross_ref::export_markdown(&tables, self.language),
            CrossRefFormat::ExcelXls => cross_ref::export_excel_xls(&tables, self.language),
        };
        let s = i18n::tr(self.language);
        match std::fs::write(&path, content) {
            Ok(()) => {
                self.set_status_hint(
                    format!("{} ({})", s.xref_exported_ok, path.display()),
                    false,
                );
            }
            Err(_) => {
                self.show_warning(s.err_file_title, s.err_file_cannot_save);
            }
        }
    }

    fn poll_file_dialog(&mut self, ctx: &egui::Context) {
        let result = match self.pending_file_dialog.as_ref() {
            Some(pending) => match pending.rx.try_recv() {
                Ok(picked) => Some((pending.kind, picked)),
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(100));
                    None
                }
                Err(TryRecvError::Disconnected) => Some((pending.kind, None)),
            },
            None => None,
        };

        if let Some((kind, picked)) = result {
            self.pending_file_dialog = None;
            match kind {
                FileDialogKind::Open => self.finish_open_circuit(ctx, picked),
                FileDialogKind::SaveAs { after_save } => {
                    self.finish_save_circuit_as(ctx, picked, after_save);
                }
                FileDialogKind::ExportCrossRef(fmt) => {
                    self.finish_export_cross_ref(fmt, picked);
                }
            }
        }
    }

    fn board_display_name(kind: BoardKind, lang: Language) -> &'static str {
        let s = i18n::tr(lang);
        match kind {
            BoardKind::Protoboard => s.board_protoboard,
            BoardKind::Interruptores => s.board_switches,
            BoardKind::Pulsadores => s.board_pushbuttons,
            BoardKind::Leds => s.board_leds,
            BoardKind::SieteSegmentos => s.board_seven_seg,
            BoardKind::Temporizadores => s.board_timer,
            BoardKind::Pla => s.tutorial_pla,
            BoardKind::FuenteDC => "5V DC",
        }
    }

    fn show_board_context_menu(&mut self, ctx: &egui::Context) {
        let Some(menu) = self.board_context_menu else {
            return;
        };
        let Some(board_idx) = self
            .workspace
            .boards
            .iter()
            .position(|b| b.id == menu.req.board_id && b.visible)
        else {
            self.board_context_menu = None;
            return;
        };

        let board_kind = self.workspace.boards[board_idx].kind;
        let has_rename = self.workspace.boards[board_idx].has_renameable_channels();
        let is_removable = board_idx >= 1;
        let is_clean = self.workspace.boards[board_idx].is_clean();
        let power_on = self.workspace.power_on;
        let s = i18n::tr(self.language);

        let mut close_menu = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut do_rename = false;
        let mut do_remove = false;

        // Clamp menu position inside screen so it never clips off the bottom/right edge
        let screen = ctx.screen_rect();
        let pos = egui::Pos2::new(
            menu.req
                .screen_pos
                .x
                .min(screen.max.x - 250.0)
                .max(screen.min.x + 4.0),
            menu.req
                .screen_pos
                .y
                .min(screen.max.y - 90.0)
                .max(screen.min.y + 4.0),
        );

        let area_resp = egui::Area::new(egui::Id::new("board_context_menu"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(Self::board_display_name(
                                board_kind,
                                self.language,
                            ))
                            .size(11.5)
                            .strong()
                            .color(egui::Color32::from_rgb(150, 160, 175)),
                        );
                        ui.separator();

                        let can_remove = !power_on && is_clean;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if has_rename && ui.button(s.ctx_rename_channels).clicked() {
                                do_rename = true;
                                close_menu = true;
                            }

                            if is_removable {
                                if can_remove {
                                    let lbl = egui::RichText::new(s.ctx_remove_board)
                                        .color(egui::Color32::from_rgb(245, 115, 115));
                                    if ui.button(lbl).clicked() {
                                        do_remove = true;
                                        close_menu = true;
                                    }
                                } else {
                                    ui.add_enabled(false, egui::Button::new(s.ctx_remove_board));
                                }
                            }
                        });

                        if is_removable && !can_remove {
                            let reason = if power_on {
                                s.ctx_reason_power_on
                            } else {
                                s.ctx_reason_occupied
                            };
                            ui.label(
                                egui::RichText::new(format!("({reason})"))
                                    .size(10.5)
                                    .italics()
                                    .color(egui::Color32::from_rgb(145, 150, 160)),
                            );
                        }
                    });
            });

        if !menu.just_opened && area_resp.response.clicked_elsewhere() {
            close_menu = true;
        }

        if do_rename {
            if let Some(board) = self.workspace.board_by_id(menu.req.board_id) {
                self.active_dialog = Some(ActiveDialog::RenameChannels {
                    board_id: menu.req.board_id,
                    focus_idx: menu.req.channel_hint.unwrap_or(0),
                    labels: board.channel_labels.clone(),
                    focus_requested: false,
                });
            }
        } else if do_remove {
            let snap = self.workspace.clone();
            if board_idx == 1 && self.workspace.boards[board_idx].kind == BoardKind::Temporizadores
            {
                self.workspace.boards[board_idx].visible = false;
            } else {
                self.workspace.boards.remove(board_idx);
                self.workspace.rebuild_netlist();
                self.workspace.run_simulation();
            }
            self.push_undo_snapshot(snap);
            self.sync_recent_wire_colors();
            self.is_modified = true;
        }

        if close_menu {
            self.board_context_menu = None;
        } else if let Some(m) = self.board_context_menu.as_mut() {
            m.just_opened = false;
        }
    }
}

impl eframe::App for ConstructorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.request_lifecycle_action(ctx, PendingAction::Salir);
        }

        // Expire transient status hint
        if let Some(ref hint) = self.status_hint {
            if Instant::now() >= hint.expires_at {
                self.status_hint = None;
            }
        }

        // System 47ms Timer (`WM_TIMER` ID 1)
        let timer_period = Duration::from_millis(47);
        if self.workspace.power_on && self.workspace.timer_visible() {
            let now = Instant::now();
            if now.duration_since(self.last_timer_tick) >= timer_period {
                self.last_timer_tick = now;
                if let Some(osc_hit) = self.workspace.tick_timer() {
                    if osc_hit && self.active_dialog.is_none() {
                        self.show_oscillation_alert();
                    }
                }
            }
            ctx.request_repaint_after(timer_period);
        }

        // Poll background Open/Save file dialogs without blocking the GUI event loop
        self.poll_file_dialog(ctx);

        let modal_open = self.active_dialog.is_some() || self.pending_file_dialog.is_some();

        // Keyboard shortcuts (Ctrl+N/O/S/Z/Y/0)
        let mut pending_cmd = if !modal_open {
            self.handle_shortcuts(ctx)
        } else {
            None
        };

        // Top panel: Menu Bar + Toolbar
        let lang = self.language;
        let active_wire_color = self.workspace.active_wire_color;
        let can_undo = !self.workspace.power_on && !self.undo_stack.is_empty();
        let can_redo = !self.workspace.power_on && !self.redo_stack.is_empty();
        let diagram_open = self.diagram_open;
        let zoom = self.zoom;

        egui::TopBottomPanel::top("top_chrome").show(ctx, |ui| {
            if modal_open {
                ui.disable();
            }
            if let Some(cmd) = menu::show_menu_bar(ui, lang) {
                pending_cmd = Some(cmd);
            }
            ui.separator();
            if let Some(cmd) = menu::show_toolbar(
                ui,
                ToolbarState {
                    lang,
                    active_wire_color,
                    recent_wire_colors: &self.recent_wire_colors,
                    can_undo,
                    can_redo,
                    diagram_open,
                    zoom,
                    ic_search: &mut self.ic_search,
                },
            ) {
                pending_cmd = Some(cmd);
            }
        });

        // Bottom Status Bar (4 panes: Live hints/rejection | Power badge | Zoom | Canvas coords)
        let s = i18n::tr(lang);
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Pane 0: Live hint / rejection feedback / context-sensitive hover hint
                    let (hint_text, hint_col) = if let Some(ref hint) = self.status_hint {
                        let col = if hint.is_warning {
                            egui::Color32::from_rgb(245, 165, 55)
                        } else {
                            egui::Color32::from_rgb(130, 210, 155)
                        };
                        (hint.text.as_str(), col)
                    } else if let Some(hover_hint) = self.canvas_hover_hint {
                        (hover_hint, egui::Color32::from_rgb(195, 215, 235))
                    } else if self.workspace.power_on {
                        (s.status_hint_sim, egui::Color32::from_rgb(185, 190, 196))
                    } else {
                        (s.status_hint_edit, egui::Color32::from_rgb(165, 170, 178))
                    };
                    ui.label(egui::RichText::new(hint_text).size(12.0).color(hint_col));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Pane 3: Canvas coordinates
                        ui.label(
                            egui::RichText::new(format!(
                                "({}, {})",
                                self.cursor_coords.0, self.cursor_coords.1
                            ))
                            .monospace()
                            .size(12.0),
                        );
                        ui.separator();

                        // Pane 2: Zoom percentage
                        ui.label(
                            egui::RichText::new(format!("{}%", (self.zoom * 100.0).round() as i32))
                                .monospace()
                                .size(12.0),
                        );
                        ui.separator();

                        // Pane 1: Live Power ON/OFF status badge
                        let (pwr_lbl, pwr_col) = if self.workspace.power_on {
                            (s.status_power_on, egui::Color32::from_rgb(90, 225, 115))
                        } else {
                            (s.status_power_off, egui::Color32::from_rgb(165, 170, 178))
                        };
                        ui.label(
                            egui::RichText::new(pwr_lbl)
                                .size(12.0)
                                .strong()
                                .color(pwr_col),
                        );
                    });
                });
            });

        // Central Scrollable, Zoomable Workspace Canvas
        let canvas_blocked = modal_open || self.board_context_menu.is_some();
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let ev = canvas::show_canvas(
                    ui,
                    &mut self.workspace,
                    &mut self.interaction_mode,
                    canvas_blocked,
                    lang,
                    self.zoom,
                );
                if let Some(pos) = ev.cursor_canvas {
                    self.cursor_coords = pos;
                }
                self.canvas_hover_hint = ev.hover_hint;
                self.hovered_chip_pin = match (ev.hovered_chip, ev.hovered_chip_pin) {
                    (Some(cidx), Some(pin)) => Some((cidx, pin)),
                    _ => None,
                };
                if let Some(cidx) = ev.clicked_chip {
                    if self.diagram_open {
                        self.diagram_selected_chip = cidx;
                    }
                }
                if let Some(factor) = ev.zoom_step {
                    self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
                }
                if let Some(snap) = ev.undo_snapshot {
                    self.push_undo_snapshot(snap);
                }
                if let Some(col) = ev.wire_created_color {
                    self.record_used_wire_color(col);
                }
                if ev.modified {
                    self.sync_recent_wire_colors();
                    self.is_modified = true;
                }
                if ev.oscillation_alert {
                    self.show_oscillation_alert();
                }
                if let Some(req) = ev.board_context_menu {
                    self.board_context_menu = Some(BoardContextMenuState {
                        req,
                        just_opened: true,
                    });
                }
                if let Some(reason) = ev.wire_rejected {
                    let s = i18n::tr(self.language);
                    let msg = match reason {
                        ConnectRejectReason::PortOccupied => s.reject_port_occupied.to_string(),
                        ConnectRejectReason::SameNet => s.reject_same_net.to_string(),
                        ConnectRejectReason::DriverContention(a, b) => format!(
                            "{} ({} ↔ {})",
                            s.reject_driver_conflict,
                            net_type_label(a, self.language),
                            net_type_label(b, self.language)
                        ),
                        ConnectRejectReason::MissingPort => s.reject_port_occupied.to_string(),
                    };
                    self.set_status_hint(msg, true);
                }
                if let Some(reason) = ev.chip_rejected {
                    let s = i18n::tr(self.language);
                    let msg = match reason {
                        ChipMountRejectReason::PortOccupied => s.reject_chip_occupied,
                        ChipMountRejectReason::DriverConflict => s.reject_chip_conflict,
                        ChipMountRejectReason::OutsideProtoboard => "",
                    };
                    if !msg.is_empty() {
                        self.set_status_hint(msg, true);
                    }
                }
            });

        // Process menu / toolbar / shortcut command
        if let Some(cmd) = pending_cmd {
            self.board_context_menu = None;
            self.handle_command(ctx, cmd);
        }

        // Right-click context menu for boards (Rename channels / Remove board)
        if !modal_open {
            self.show_board_context_menu(ctx);
        } else {
            self.board_context_menu = None;
        }

        // Movable bottom-left IC Internal Diagram / Pinout floating window (toggled from toolbar)
        if self.diagram_open {
            self.diagram_open = chip_diagram::show_chip_diagram_window(
                ctx,
                &self.workspace,
                &mut self.diagram_selected_chip,
                self.hovered_chip_pin,
                self.language,
            );
        }

        // Render active modal dialog & handle its outcome
        let outcome = dialogs::show_dialog(
            ctx,
            &mut self.active_dialog,
            &mut self.custom_colors,
            &self.workspace,
            self.language,
        );
        match outcome {
            DialogOutcome::None | DialogOutcome::CloseDialog => {}
            DialogOutcome::ConfirmCancel => {
                self.active_dialog = None;
            }
            DialogOutcome::ConfirmNo(action) => {
                self.active_dialog = None;
                self.execute_lifecycle_action(ctx, action);
            }
            DialogOutcome::ConfirmYes(action) => {
                self.active_dialog = None;
                if self.is_new_circuit {
                    self.start_save_circuit_as(ctx, Some(action));
                } else if self.save_circuit_current(ctx) {
                    self.execute_lifecycle_action(ctx, action);
                }
            }
            DialogOutcome::ColorChosen(col) => {
                self.workspace.active_wire_color = col;
                self.active_dialog = None;
            }
            DialogOutcome::ChannelsRenamed { board_id, labels } => {
                if let Some(board) = self.workspace.board_by_id_mut(board_id) {
                    board.channel_labels = labels;
                }
                self.active_dialog = None;
            }
            DialogOutcome::ExportCrossRef(fmt) => {
                self.start_export_cross_ref(ctx, fmt);
            }
            DialogOutcome::CopyCrossRefMarkdown => {
                let tables = cross_ref::build_cross_reference(&self.workspace, self.language);
                let md = cross_ref::export_markdown(&tables, self.language);
                ctx.copy_text(md);
                let s = i18n::tr(self.language);
                self.set_status_hint(s.xref_copied_ok, false);
            }
        }
    }
}
