use egui::{Color32, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

use crate::chips::catalog::ALL_CHIPS;
use crate::i18n::{self, Language};
use crate::model::board::BoardKind;
use crate::model::ColorRef;

/// Commands emitted by the menu bar (`MENU 50`) and toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    Nuevo,
    Recuperar,
    Almacenar,
    AlmacenarEn,
    ToggleChipDiagram,
    OpenCrossReference,
    Salir,
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ChooseWireColor,
    SetWireColor(ColorRef),
    AddBoard(BoardKind),
    AddChip(i32),
    SetLanguage(Language),
    HowToUse,
    About,
}

/// Render the menu bar hierarchy + runtime language switcher (`Português (Brasil)`, `English`, `Español`).
pub fn show_menu_bar(ui: &mut Ui, lang: Language) -> Option<MenuCommand> {
    let s = i18n::tr(lang);
    let mut cmd = None;

    egui::menu::bar(ui, |ui| {
        // 1. Circuitos / Circuits
        ui.menu_button(s.menu_circuits, |ui| {
            if ui.button(s.menu_new).clicked() {
                cmd = Some(MenuCommand::Nuevo);
                ui.close_menu();
            }
            if ui.button(s.menu_open).clicked() {
                cmd = Some(MenuCommand::Recuperar);
                ui.close_menu();
            }
            if ui.button(s.menu_save).clicked() {
                cmd = Some(MenuCommand::Almacenar);
                ui.close_menu();
            }
            if ui.button(s.menu_save_as).clicked() {
                cmd = Some(MenuCommand::AlmacenarEn);
                ui.close_menu();
            }
            ui.separator();
            if ui.button(s.menu_cross_ref).clicked() {
                cmd = Some(MenuCommand::OpenCrossReference);
                ui.close_menu();
            }
            ui.separator();
            if ui.button(s.menu_exit).clicked() {
                cmd = Some(MenuCommand::Salir);
                ui.close_menu();
            }
        });

        // 2. Placas / Boards / Tableros
        ui.menu_button(s.menu_boards, |ui| {
            let items = [
                (s.board_protoboard, BoardKind::Protoboard),
                (s.board_switches, BoardKind::Interruptores),
                (s.board_pushbuttons, BoardKind::Pulsadores),
                (s.board_leds, BoardKind::Leds),
                (s.board_seven_seg, BoardKind::SieteSegmentos),
                (s.board_timer, BoardKind::Temporizadores),
            ];
            for (label, kind) in items {
                if ui.button(label).clicked() {
                    cmd = Some(MenuCommand::AddBoard(kind));
                    ui.close_menu();
                }
            }
        });

        // 3. Circuitos TTL / TTL ICs (88 chips in exact nested submenus)
        ui.menu_button(s.menu_ttl, |ui| {
            ui.menu_button(s.ttl_basic_gates, |ui| {
                chip_submenu(ui, "And", &[7008, 7011, 7021], lang, &mut cmd);
                chip_submenu(ui, "Nand", &[7000, 7010, 7020, 7030, 7133], lang, &mut cmd);
                chip_submenu(ui, "Not", &[7004], lang, &mut cmd);
                chip_submenu(ui, "Nor", &[7002, 7027, 7260], lang, &mut cmd);
                chip_submenu(ui, "Or", &[7032], lang, &mut cmd);
                chip_submenu(ui, "Xor", &[7086, 7386], lang, &mut cmd);
                chip_submenu(ui, "And - Or - Invert", &[7051, 7054, 7055], lang, &mut cmd);
            });

            ui.menu_button(s.ttl_combinational, |ui| {
                chip_submenu(ui, s.ttl_encoders, &[7147, 7148], lang, &mut cmd);
                chip_submenu(
                    ui,
                    s.ttl_decoders,
                    &[7042, 7047, 7137, 7138, 7139, 7155, 7247],
                    lang,
                    &mut cmd,
                );
                chip_submenu(
                    ui,
                    s.ttl_muxes,
                    &[7151, 7153, 7157, 7158, 7298, 7352, 7398, 7399],
                    lang,
                    &mut cmd,
                );
                chip_submenu(ui, s.ttl_alu, &[7181], lang, &mut cmd);
                chip_submenu(ui, s.ttl_parity, &[7280], lang, &mut cmd);
                chip_submenu(ui, s.ttl_comparator, &[7085], lang, &mut cmd);
                chip_submenu(ui, s.ttl_adders, &[7083, 7283], lang, &mut cmd);
            });

            ui.menu_button(s.ttl_memory, |ui| {
                chip_button(ui, 7170, lang, &mut cmd);
            });

            ui.menu_button(s.ttl_sequential, |ui| {
                chip_submenu(
                    ui,
                    s.ttl_flipflops,
                    &[7073, 7074, 7076, 7107, 7109, 7112, 7113, 7114],
                    lang,
                    &mut cmd,
                );
                ui.menu_button(s.ttl_registers, |ui| {
                    chip_submenu(
                        ui,
                        s.ttl_reg_latches,
                        &[7075, 7077, 7256, 7259, 7279, 7375],
                        lang,
                        &mut cmd,
                    );
                    chip_submenu(
                        ui,
                        s.ttl_reg_flipflops,
                        &[7174, 7175, 7273, 7377, 7378, 7379],
                        lang,
                        &mut cmd,
                    );
                    chip_submenu(
                        ui,
                        s.ttl_reg_shift,
                        &[7095, 7164, 7165, 7166, 7194, 7195],
                        lang,
                        &mut cmd,
                    );
                });
                ui.menu_button(s.ttl_counters, |ui| {
                    chip_submenu(
                        ui,
                        s.ttl_cnt_async,
                        &[7090, 7092, 7093, 7196, 7197, 7290, 7293, 7390, 7393, 7490],
                        lang,
                        &mut cmd,
                    );
                    chip_submenu(
                        ui,
                        s.ttl_cnt_sync,
                        &[
                            7160, 7161, 7162, 7163, 7168, 7169, 7190, 7191, 7192, 7193, 7669,
                        ],
                        lang,
                        &mut cmd,
                    );
                });
            });
        });

        // 4. Tutoriais / Tutorials / Tutoriales
        ui.menu_button(s.menu_tutorials, |ui| {
            if ui.button(s.tutorial_pla).clicked() {
                cmd = Some(MenuCommand::AddBoard(BoardKind::Pla));
                ui.close_menu();
            }
        });

        // 5. Idioma / Language
        ui.menu_button(s.menu_language, |ui| {
            for candidate in Language::ALL {
                let selected = lang == candidate;
                if ui
                    .selectable_label(selected, candidate.display_name())
                    .clicked()
                {
                    cmd = Some(MenuCommand::SetLanguage(candidate));
                    ui.close_menu();
                }
            }
        });

        // 6. Ajuda / Help / Ayuda
        ui.menu_button(s.menu_help, |ui| {
            if ui.button(s.menu_how_to).clicked() {
                cmd = Some(MenuCommand::HowToUse);
                ui.close_menu();
            }
            ui.separator();
            if ui.button(s.menu_contact).clicked() {
                cmd = Some(MenuCommand::About);
                ui.close_menu();
            }
        });
    });

    cmd
}

fn chip_submenu(
    ui: &mut Ui,
    title: &str,
    ids: &[i32],
    lang: Language,
    cmd: &mut Option<MenuCommand>,
) {
    ui.menu_button(title, |ui| {
        for &id in ids {
            chip_button(ui, id, lang, cmd);
        }
    });
}

fn chip_button(ui: &mut Ui, menu_id: i32, lang: Language, cmd: &mut Option<MenuCommand>) {
    if let Some(label) = i18n::chip_menu_label(menu_id, lang) {
        if ui.button(label).clicked() {
            *cmd = Some(MenuCommand::AddChip(menu_id));
            ui.close_menu();
        }
    }
}

#[derive(Clone, Copy)]
enum ToolbarIcon {
    NewDoc,
    OpenFolder,
    SaveDisk,
    ChipDip,
    TableGrid,
    UndoArrow,
    RedoArrow,
    ColorSwatch(Color32),
}

const PINNED_WIRE_COLORS: &[(&str, &str, &str, ColorRef)] = &[
    (
        "Vermelho (+5V / Vcc)",
        "Red (+5V / Vcc)",
        "Rojo (+5V / Vcc)",
        ColorRef(0x0000_00FF), // RGB(255, 0, 0)
    ),
    (
        "Preto (GND)",
        "Black (GND)",
        "Negro (GND)",
        ColorRef(0x0000_0000), // RGB(0, 0, 0)
    ),
];

pub struct ToolbarState<'a> {
    pub lang: Language,
    pub active_wire_color: ColorRef,
    /// Up to 6 recently used non-red/non-black wire colors (shown after Red and Black, max 8 total).
    pub recent_wire_colors: &'a [ColorRef],
    pub can_undo: bool,
    pub can_redo: bool,
    pub diagram_open: bool,
    pub zoom: f32,
    pub ic_search: &'a mut String,
}

/// Render the top toolbar: file actions, undo/redo, wire colors, quick IC search, and zoom controls.
pub fn show_toolbar(ui: &mut Ui, state: ToolbarState<'_>) -> Option<MenuCommand> {
    let s = i18n::tr(state.lang);
    let mut cmd = None;

    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.5;

        if toolbar_button(
            ui,
            ToolbarIcon::NewDoc,
            Some(s.tb_new),
            s.tip_new,
            true,
            false,
        ) {
            cmd = Some(MenuCommand::Nuevo);
        }
        if toolbar_button(
            ui,
            ToolbarIcon::OpenFolder,
            Some(s.tb_open),
            s.tip_open,
            true,
            false,
        ) {
            cmd = Some(MenuCommand::Recuperar);
        }
        if toolbar_button(
            ui,
            ToolbarIcon::SaveDisk,
            Some(s.tb_save),
            s.tip_save,
            true,
            false,
        ) {
            cmd = Some(MenuCommand::Almacenar);
        }
        if toolbar_button(
            ui,
            ToolbarIcon::ChipDip,
            Some(s.tb_ic_diagram),
            s.tip_ic_diagram,
            true,
            state.diagram_open,
        ) {
            cmd = Some(MenuCommand::ToggleChipDiagram);
        }
        if toolbar_button(
            ui,
            ToolbarIcon::TableGrid,
            Some(s.tb_cross_ref),
            s.tip_cross_ref,
            true,
            false,
        ) {
            cmd = Some(MenuCommand::OpenCrossReference);
        }

        ui.separator();

        if toolbar_button(
            ui,
            ToolbarIcon::UndoArrow,
            None,
            s.tip_undo,
            state.can_undo,
            false,
        ) {
            cmd = Some(MenuCommand::Undo);
        }
        if toolbar_button(
            ui,
            ToolbarIcon::RedoArrow,
            None,
            s.tip_redo,
            state.can_redo,
            false,
        ) {
            cmd = Some(MenuCommand::Redo);
        }

        ui.separator();

        if toolbar_button(
            ui,
            ToolbarIcon::ColorSwatch(state.active_wire_color.to_color32()),
            Some(s.tb_wire_color),
            s.tip_wire_color,
            true,
            false,
        ) {
            cmd = Some(MenuCommand::ChooseWireColor);
        }

        // Quick wire color swatches: Red & Black pinned by default + up to 6 used colors (max 8)
        ui.spacing_mut().item_spacing.x = 2.5;
        for &(pt_name, en_name, es_name, preset) in PINNED_WIRE_COLORS {
            let tip = match state.lang {
                Language::PtBr => pt_name,
                Language::En => en_name,
                Language::Es => es_name,
            };
            if draw_quick_color_swatch(ui, preset, preset == state.active_wire_color, tip) {
                cmd = Some(MenuCommand::SetWireColor(preset));
            }
        }
        for &recent in state.recent_wire_colors.iter().take(6) {
            let (r, g, b) = recent.to_rgb();
            let tip = format!("#{r:02X}{g:02X}{b:02X}");
            if draw_quick_color_swatch(ui, recent, recent == state.active_wire_color, &tip) {
                cmd = Some(MenuCommand::SetWireColor(recent));
            }
        }

        ui.spacing_mut().item_spacing.x = 3.5;
        ui.separator();

        // Quick IC Search input + live dropdown
        let search_resp = ui.add(
            egui::TextEdit::singleline(state.ic_search)
                .desired_width(120.0)
                .hint_text(s.search_ic_hint),
        );

        let query = state.ic_search.trim().to_lowercase();
        if !query.is_empty() {
            let matches: Vec<(i32, &'static str)> = ALL_CHIPS
                .iter()
                .filter_map(|spec| {
                    let lbl = i18n::chip_menu_label(spec.menu_id, state.lang)?;
                    let hay = format!(
                        "{} {} {} {}",
                        spec.part_name.to_lowercase(),
                        spec.menu_id - 7000,
                        lbl.to_lowercase(),
                        spec.menu_label.to_lowercase()
                    );
                    if hay.contains(&query) {
                        Some((spec.menu_id, lbl))
                    } else {
                        None
                    }
                })
                .take(12)
                .collect();

            if search_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(&(first_id, _)) = matches.first() {
                    cmd = Some(MenuCommand::AddChip(first_id));
                    state.ic_search.clear();
                }
            }

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                state.ic_search.clear();
            }

            if !state.ic_search.trim().is_empty() {
                let popup_pos = Pos2::new(search_resp.rect.min.x, search_resp.rect.max.y + 4.0);
                egui::Area::new(egui::Id::new("ic_search_dropdown"))
                    .fixed_pos(popup_pos)
                    .order(egui::Order::Foreground)
                    .show(ui.ctx(), |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.set_min_width(270.0);
                            if matches.is_empty() {
                                ui.label(s.search_ic_none);
                            } else {
                                for &(menu_id, lbl) in &matches {
                                    if ui.selectable_label(false, lbl).clicked() {
                                        cmd = Some(MenuCommand::AddChip(menu_id));
                                        state.ic_search.clear();
                                    }
                                }
                            }
                        });
                    });
            }
        }

        // Right-aligned Help (?) + Zoom controls (- 100% +)
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if ui
                .add_sized([24.0, 24.0], egui::Button::new("?"))
                .on_hover_text(s.tip_how_to)
                .clicked()
            {
                cmd = Some(MenuCommand::HowToUse);
            }
            if ui
                .add_sized([24.0, 24.0], egui::Button::new("+"))
                .on_hover_text(s.tip_zoom_in)
                .clicked()
            {
                cmd = Some(MenuCommand::ZoomIn);
            }
            let pct = format!("{}%", (state.zoom * 100.0).round() as i32);
            if ui
                .add_sized([46.0, 24.0], egui::Button::new(pct))
                .on_hover_text(s.tip_zoom_reset)
                .clicked()
            {
                cmd = Some(MenuCommand::ZoomReset);
            }
            if ui
                .add_sized([24.0, 24.0], egui::Button::new("−"))
                .on_hover_text(s.tip_zoom_out)
                .clicked()
            {
                cmd = Some(MenuCommand::ZoomOut);
            }
        });
    });
    ui.add_space(2.0);
    cmd
}

fn draw_quick_color_swatch(ui: &mut Ui, color: ColorRef, is_active: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(17.0, 17.0), Sense::click());
    let painter = ui.painter();
    let fill_rect = if is_active {
        rect.shrink(0.8)
    } else {
        rect.shrink(1.8)
    };
    painter.rect_filled(fill_rect, Rounding::same(3.5), color.to_color32());
    let (border_w, border_col) = if is_active {
        (2.0_f32, Color32::WHITE)
    } else if resp.hovered() {
        (1.5_f32, Color32::from_rgb(200, 200, 200))
    } else {
        (1.0_f32, Color32::from_rgb(100, 104, 110))
    };
    painter.rect_stroke(
        fill_rect,
        Rounding::same(3.5),
        Stroke::new(border_w, border_col),
    );
    resp.on_hover_text(tooltip).clicked()
}

fn toolbar_button(
    ui: &mut Ui,
    icon: ToolbarIcon,
    label: Option<&str>,
    tooltip: &str,
    enabled: bool,
    active: bool,
) -> bool {
    let font = egui::FontId::proportional(12.5);
    let icon_size = 15.0_f32;
    let gap = 4.5_f32;
    let pad_x = if label.is_some() { 6.5_f32 } else { 5.0_f32 };
    let height = 27.0_f32;

    let text_w = label
        .map(|l| {
            ui.painter()
                .layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE)
                .size()
                .x
        })
        .unwrap_or(0.0);

    let width = if label.is_some() {
        pad_x + icon_size + gap + text_w + pad_x
    } else {
        pad_x + icon_size + pad_x
    };

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let visuals = if enabled {
        ui.style().interact(&response)
    } else {
        &ui.style().visuals.widgets.noninteractive
    };
    let fg = if enabled {
        if active {
            Color32::WHITE
        } else {
            visuals.text_color()
        }
    } else {
        visuals.text_color().linear_multiply(0.45)
    };
    let bg_fill = if active {
        ui.style().visuals.selection.bg_fill
    } else {
        visuals.bg_fill
    };
    let bg_stroke = if active {
        ui.style().visuals.selection.stroke
    } else {
        visuals.bg_stroke
    };
    let painter = ui.painter();

    painter.rect(rect, Rounding::same(4.0), bg_fill, bg_stroke);

    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + pad_x, rect.center().y - icon_size * 0.5),
        Vec2::splat(icon_size),
    );
    draw_toolbar_icon(painter, icon_rect, icon, fg);

    if let Some(l) = label {
        let galley = painter.layout_no_wrap(l.to_string(), font.clone(), fg);
        let text_pos = Pos2::new(
            icon_rect.max.x + gap,
            rect.center().y - galley.size().y * 0.5,
        );
        painter.text(text_pos, egui::Align2::LEFT_TOP, l, font, fg);
    }

    response.on_hover_text(tooltip).clicked() && enabled
}

fn draw_toolbar_icon(painter: &egui::Painter, r: Rect, icon: ToolbarIcon, fg: Color32) {
    let stroke = Stroke::new(1.4_f32, fg);
    match icon {
        ToolbarIcon::NewDoc => {
            let x0 = r.min.x + 2.5;
            let x1 = r.max.x - 2.5;
            let y0 = r.min.y + 1.5;
            let y1 = r.max.y - 1.5;
            let fold = 4.0;
            let pts = [
                Pos2::new(x0, y0),
                Pos2::new(x1 - fold, y0),
                Pos2::new(x1, y0 + fold),
                Pos2::new(x1, y1),
                Pos2::new(x0, y1),
                Pos2::new(x0, y0),
            ];
            for seg in pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], stroke);
            }
            painter.line_segment(
                [Pos2::new(x1 - fold, y0), Pos2::new(x1 - fold, y0 + fold)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(x1 - fold, y0 + fold), Pos2::new(x1, y0 + fold)],
                stroke,
            );
            let cx = (x0 + x1) * 0.5;
            let cy = (y0 + y1) * 0.5 + 1.5;
            painter.line_segment([Pos2::new(cx - 2.5, cy), Pos2::new(cx + 2.5, cy)], stroke);
            painter.line_segment([Pos2::new(cx, cy - 2.5), Pos2::new(cx, cy + 2.5)], stroke);
        }
        ToolbarIcon::OpenFolder => {
            let x0 = r.min.x + 1.5;
            let x1 = r.max.x - 1.5;
            let y0 = r.min.y + 3.0;
            let y1 = r.max.y - 2.5;
            let pts = [
                Pos2::new(x0, y1),
                Pos2::new(x0, y0),
                Pos2::new(x0 + 5.0, y0),
                Pos2::new(x0 + 6.5, y0 + 2.0),
                Pos2::new(x1, y0 + 2.0),
                Pos2::new(x1, y1),
                Pos2::new(x0, y1),
            ];
            for seg in pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], stroke);
            }
            painter.line_segment(
                [Pos2::new(x0 + 1.5, y0 + 5.0), Pos2::new(x1 - 1.5, y0 + 5.0)],
                Stroke::new(1.1_f32, fg),
            );
        }
        ToolbarIcon::SaveDisk => {
            let box_r = r.shrink(1.5);
            painter.rect_stroke(box_r, Rounding::same(1.5), stroke);
            let shutter = Rect::from_min_max(
                Pos2::new(box_r.min.x + 3.0, box_r.min.y),
                Pos2::new(box_r.max.x - 3.5, box_r.min.y + 5.0),
            );
            painter.rect_stroke(shutter, Rounding::same(0.5), Stroke::new(1.1_f32, fg));
            let label_r = Rect::from_min_max(
                Pos2::new(box_r.min.x + 2.5, box_r.max.y - 5.0),
                Pos2::new(box_r.max.x - 2.5, box_r.max.y),
            );
            painter.rect_stroke(label_r, Rounding::same(0.5), Stroke::new(1.1_f32, fg));
        }
        ToolbarIcon::ChipDip => {
            // DIP IC package with top & bottom legs
            let body = Rect::from_min_max(
                Pos2::new(r.min.x + 1.5, r.min.y + 4.0),
                Pos2::new(r.max.x - 1.5, r.max.y - 4.0),
            );
            painter.rect_stroke(body, Rounding::same(1.5), stroke);
            for i in 0..4 {
                let lx = body.min.x + 2.2 + (i as f32) * 2.9;
                painter.line_segment(
                    [Pos2::new(lx, r.min.y + 1.2), Pos2::new(lx, body.min.y)],
                    stroke,
                );
                painter.line_segment(
                    [Pos2::new(lx, body.max.y), Pos2::new(lx, r.max.y - 1.2)],
                    stroke,
                );
            }
        }
        ToolbarIcon::TableGrid => {
            let box_r = r.shrink(1.5);
            painter.rect_stroke(box_r, Rounding::same(1.5), stroke);
            let y_h = box_r.min.y + 4.5;
            let y_m = box_r.min.y + 8.5;
            let x_m = box_r.center().x;
            painter.line_segment(
                [Pos2::new(box_r.min.x, y_h), Pos2::new(box_r.max.x, y_h)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(box_r.min.x, y_m), Pos2::new(box_r.max.x, y_m)],
                Stroke::new(1.0_f32, fg),
            );
            painter.line_segment(
                [Pos2::new(x_m, y_h), Pos2::new(x_m, box_r.max.y)],
                Stroke::new(1.0_f32, fg),
            );
        }
        ToolbarIcon::UndoArrow => {
            // Curved left-pointing undo arrow
            let c = r.center();
            let pts = [
                Pos2::new(r.min.x + 3.0, c.y - 1.5),
                Pos2::new(r.max.x - 4.5, c.y - 1.5),
                Pos2::new(r.max.x - 2.5, c.y + 0.5),
                Pos2::new(r.max.x - 2.5, c.y + 3.5),
                Pos2::new(r.max.x - 4.5, c.y + 5.0),
                Pos2::new(c.x - 1.0, c.y + 5.0),
            ];
            for seg in pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], stroke);
            }
            // Arrowhead
            painter.line_segment(
                [
                    Pos2::new(r.min.x + 3.0, c.y - 1.5),
                    Pos2::new(r.min.x + 6.5, c.y - 4.8),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(r.min.x + 3.0, c.y - 1.5),
                    Pos2::new(r.min.x + 6.5, c.y + 1.8),
                ],
                stroke,
            );
        }
        ToolbarIcon::RedoArrow => {
            let c = r.center();
            let pts = [
                Pos2::new(r.max.x - 3.0, c.y - 1.5),
                Pos2::new(r.min.x + 4.5, c.y - 1.5),
                Pos2::new(r.min.x + 2.5, c.y + 0.5),
                Pos2::new(r.min.x + 2.5, c.y + 3.5),
                Pos2::new(r.min.x + 4.5, c.y + 5.0),
                Pos2::new(c.x + 1.0, c.y + 5.0),
            ];
            for seg in pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], stroke);
            }
            painter.line_segment(
                [
                    Pos2::new(r.max.x - 3.0, c.y - 1.5),
                    Pos2::new(r.max.x - 6.5, c.y - 4.8),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(r.max.x - 3.0, c.y - 1.5),
                    Pos2::new(r.max.x - 6.5, c.y + 1.8),
                ],
                stroke,
            );
        }
        ToolbarIcon::ColorSwatch(col) => {
            let sw = r.shrink(1.0);
            painter.rect_filled(sw, Rounding::same(3.0), col);
            painter.rect_stroke(
                sw,
                Rounding::same(3.0),
                Stroke::new(1.4_f32, Color32::WHITE),
            );
        }
    }
}
