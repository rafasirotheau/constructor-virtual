use egui::{CursorIcon, Sense, Ui, Vec2};

use crate::i18n::{self, Language};
use crate::model::board::BoardKind;
use crate::model::wire::Cable;
use crate::model::{LogicState, PortRef, PortType};
use crate::sim::{
    ChipMountRejectReason, ConnectRejectReason, Workspace, CANVAS_HEIGHT, CANVAS_WIDTH,
};
use crate::ui::render_boards::{self, CanvasTransform};

/// Active mouse interaction mode (`ClientWndProc` state machine, `CLONE_SPEC.md` §3.3).
#[derive(Debug, Clone)]
pub enum InteractionMode {
    Idle,
    DraggingChip {
        chip_idx: usize,
        offset_x: i32,
        offset_y: i32,
        snapshot: Workspace,
    },
    DraggingBoard {
        board_id: i32,
        last_x: i32,
        last_y: i32,
        moved: bool,
        snapshot: Workspace,
    },
    CreatingWire {
        cable: Cable,
        snapshot: Workspace,
    },
    ReshapingWire {
        wire_idx: usize,
        seg_idx: usize,
        moved: bool,
        snapshot: Workspace,
    },
    HoldingPushbutton {
        board_id: i32,
        button_idx: usize,
    },
}

/// Request to open the board right-click context menu at `screen_pos`.
#[derive(Debug, Clone, Copy)]
pub struct BoardContextRequest {
    pub board_id: i32,
    pub channel_hint: Option<usize>,
    pub screen_pos: egui::Pos2,
}

/// Side-effect events emitted by the canvas back to the main application controller.
#[derive(Debug, Default)]
pub struct CanvasEvents {
    pub modified: bool,
    /// Pre-edit workspace snapshot to push onto the Undo stack when a mutating gesture completes.
    pub undo_snapshot: Option<Workspace>,
    pub oscillation_alert: bool,
    pub wire_rejected: Option<ConnectRejectReason>,
    pub chip_rejected: Option<ChipMountRejectReason>,
    pub zoom_step: Option<f32>,
    pub cursor_canvas: Option<(i32, i32)>,
    /// Chip currently hovered directly or via one of its mounted protoboard strips.
    pub hovered_chip: Option<usize>,
    /// 1-indexed pin highlighted when hovering a protoboard strip belonging to `hovered_chip`.
    pub hovered_chip_pin: Option<usize>,
    /// Chip left-clicked on canvas (allows selecting it in the open IC Diagram window).
    pub clicked_chip: Option<usize>,
    /// Color of a newly committed wire (so it can be added to the quick-select palette).
    pub wire_created_color: Option<crate::model::ColorRef>,
    /// Right-clicking a board opens its context menu (Rename channels / Remove board).
    pub board_context_menu: Option<BoardContextRequest>,
    /// Context-sensitive status bar hint based on the current hover target or interaction.
    pub hover_hint: Option<&'static str>,
}

/// Render the scrollable, zoomable `2000 × 1500` canvas and run the interaction state machine.
pub fn show_canvas(
    ui: &mut Ui,
    ws: &mut Workspace,
    mode: &mut InteractionMode,
    modal_open: bool,
    lang: Language,
    zoom: f32,
) -> CanvasEvents {
    let mut events = CanvasEvents::default();

    // Ctrl + Mouse Wheel zoom
    if !modal_open {
        let ctrl_scroll = ui.input(|i| {
            if i.modifiers.ctrl || i.modifiers.command {
                i.raw_scroll_delta.y
            } else {
                0.0
            }
        });
        if ctrl_scroll.abs() > 0.1 {
            events.zoom_step = Some(if ctrl_scroll > 0.0 { 1.1 } else { 1.0 / 1.1 });
        }
    }

    // Middle-mouse drag panning
    let middle_delta = if !modal_open {
        ui.input(|i| {
            if i.pointer.middle_down() {
                i.pointer.delta()
            } else {
                Vec2::ZERO
            }
        })
    } else {
        Vec2::ZERO
    };

    let mut scroll_area = egui::ScrollArea::both().auto_shrink([false, false]);
    if middle_delta != Vec2::ZERO {
        scroll_area = scroll_area
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible);
    }

    scroll_area.show(ui, |ui| {
        if middle_delta != Vec2::ZERO {
            ui.scroll_with_delta(middle_delta);
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }

        let desired = Vec2::new(CANVAS_WIDTH as f32 * zoom, CANVAS_HEIGHT as f32 * zoom);
        let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());
        let tf = CanvasTransform::new(rect.min, zoom);
        let painter = ui.painter_at(rect);

        // Convert screen pointer to logical canvas coordinates
        let pointer_pos = ui.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos()));
        let canvas_pt = pointer_pos.and_then(|p| {
            if rect.contains(p) || !matches!(mode, InteractionMode::Idle) {
                Some((
                    ((p.x - rect.min.x) / zoom).round() as i32,
                    ((p.y - rect.min.y) / zoom).round() as i32,
                ))
            } else {
                None
            }
        });
        if let Some((cx, cy)) = canvas_pt {
            if cx >= 0 && cy >= 0 && cx < CANVAS_WIDTH && cy < CANVAS_HEIGHT {
                events.cursor_canvas = Some((cx, cy));
            }
        }

        // Process mouse state machine when no modal is open
        if !modal_open && middle_delta == Vec2::ZERO {
            handle_mouse(ui, &response, ws, mode, canvas_pt, pointer_pos, &mut events);
        }

        // Compute hover target for live inspector + highlights + context-sensitive status hint
        let mut hovered_port: Option<PortRef> = None;
        let mut hovered_wire: Option<(usize, usize)> = None;
        let mut hovered_chip: Option<usize> = None;
        let mut hovered_drag_board: Option<i32> = None;
        let mut highlight_net: Option<i32> = None;
        let s = i18n::tr(lang);

        if !modal_open {
            if let Some((cx, cy)) = canvas_pt {
                if let Some(pref) = ws.port_at(cx, cy) {
                    hovered_port = Some(pref);
                    if let Some(b) = ws.board_by_id(pref.board_id) {
                        highlight_net = Some(b.ports[pref.port_idx].net_id);
                    }
                    if let Some((cidx, pin, _)) = ws.chip_pin_on_proto_strip(pref) {
                        events.hovered_chip = Some(cidx);
                        events.hovered_chip_pin = Some(pin);
                    }
                    events.hover_hint = Some(if ws.power_on {
                        s.hint_hover_port_sim
                    } else {
                        s.hint_hover_port_edit
                    });
                } else if matches!(mode, InteractionMode::Idle) {
                    for idx in (0..ws.chips.len()).rev() {
                        if ws.chips[idx].hit_test(cx, cy) {
                            hovered_chip = Some(idx);
                            events.hovered_chip = Some(idx);
                            events.hover_hint = Some(if ws.power_on {
                                s.hint_hover_chip_sim
                            } else {
                                s.hint_hover_chip_edit
                            });
                            if !ws.power_on {
                                ui.ctx().set_cursor_icon(CursorIcon::Grab);
                            }
                            break;
                        }
                    }
                    if hovered_chip.is_none() && !ws.power_on {
                        for idx in (0..ws.wires.len()).rev() {
                            if let Some(seg) = ws.wires[idx].hit_test_interior(cx, cy) {
                                hovered_wire = Some((idx, seg));
                                events.hover_hint = Some(s.hint_hover_wire);
                                ui.ctx().set_cursor_icon(CursorIcon::Grab);
                                break;
                            }
                        }
                    }
                    if hovered_chip.is_none() && hovered_wire.is_none() {
                        if let Some(top_board) = ws.topmost_board_at(cx, cy) {
                            if top_board.kind == BoardKind::FuenteDC
                                && top_board.input_control_at(cx, cy).is_some()
                            {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                events.hover_hint = Some(s.hint_hover_power_sw);
                            } else if top_board.channel_at(cx, cy).is_some() {
                                if ws.power_on && top_board.input_control_at(cx, cy).is_some() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                events.hover_hint = Some(if ws.power_on {
                                    s.hint_hover_channel_sim
                                } else {
                                    s.hint_hover_channel_edit
                                });
                            } else if !ws.power_on && top_board.can_drag_at(cx, cy) {
                                ui.ctx().set_cursor_icon(CursorIcon::Grab);
                                if top_board.hit_drag_handle(cx, cy) {
                                    hovered_drag_board = Some(top_board.id);
                                }
                                events.hover_hint = Some(s.hint_hover_board_drag);
                            }
                        }
                    }
                }
            }
            if let InteractionMode::CreatingWire { cable, .. } = mode {
                events.hover_hint = Some(s.hint_creating_wire);
                if let Some(pidx) = cable.port_idx_a {
                    if let Some(b) = ws.board_by_id(cable.board_id_a) {
                        if highlight_net.is_none() {
                            highlight_net = Some(b.ports[pidx].net_id);
                        }
                    }
                }
            }
        }

        // --- Z-Order Rendering ---
        // 1. Background canvas (2000 x 1500)
        render_boards::draw_background(&painter, tf, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32);

        // 2. All boards in vector order [0..N-1], with per-board net & drag-handle highlights
        //    so foreground boards naturally occlude highlights on any board underneath them.
        for board in &ws.boards {
            render_boards::draw_board(&painter, tf, board, lang);
            if let Some(net_id) = highlight_net {
                render_boards::draw_board_net_highlight(&painter, tf, board, net_id);
            }
            if hovered_drag_board == Some(board.id) {
                render_boards::draw_board_drag_handle_highlight(&painter, tf, board);
            }
        }

        // 3. All TTL ICs (with duplicate #1/#2 ordinals matching Cross Reference ordering)
        let dup_ordinals = compute_duplicate_chip_ordinals(ws);
        for (idx, chip) in ws.chips.iter().enumerate() {
            render_boards::draw_chip(&painter, tf, chip, dup_ordinals[idx]);
        }

        // 3.5. Hover glow on editable wire segment
        if let Some((widx, seg)) = hovered_wire {
            if let Some(wire) = ws.wires.get(widx) {
                render_boards::draw_wire_segment_highlight(&painter, tf, wire, seg);
            }
        }

        // 4. All committed wires
        for wire in &ws.wires {
            render_boards::draw_cable(&painter, tf, wire);
        }

        // 5. In-progress rubber-band wire preview
        if let InteractionMode::CreatingWire { cable, .. } = mode {
            render_boards::draw_cable(&painter, tf, cable);
        }

        // 6. Live Hover Inspector Tooltip (ports, mounted ICs, editable wires)
        if !modal_open && matches!(mode, InteractionMode::Idle) {
            if let Some(pref) = hovered_port {
                if let Some(text) = format_port_tooltip(ws, pref, lang) {
                    egui::show_tooltip_at_pointer(
                        ui.ctx(),
                        ui.layer_id(),
                        egui::Id::new("port_inspector_tip"),
                        |ui| {
                            ui.label(text);
                        },
                    );
                }
            } else if let Some(cidx) = hovered_chip {
                let text = format_chip_tooltip(ws, cidx, lang);
                egui::show_tooltip_at_pointer(
                    ui.ctx(),
                    ui.layer_id(),
                    egui::Id::new("chip_inspector_tip"),
                    |ui| {
                        ui.label(text);
                    },
                );
            } else if hovered_wire.is_some() {
                let s = i18n::tr(lang);
                egui::show_tooltip_at_pointer(
                    ui.ctx(),
                    ui.layer_id(),
                    egui::Id::new("wire_inspector_tip"),
                    |ui| {
                        ui.label(s.insp_wire_hint);
                    },
                );
            }
        }
    });

    events
}

fn format_port_tooltip(ws: &Workspace, pref: PortRef, lang: Language) -> Option<String> {
    let s = i18n::tr(lang);
    let board = ws.board_by_id(pref.board_id)?;
    let port = board.ports.get(pref.port_idx)?;

    let location = match board.kind {
        BoardKind::Protoboard => {
            if pref.port_idx < 320 {
                let col = pref.port_idx / 5 + 1;
                let row = ['A', 'B', 'C', 'D', 'E'][pref.port_idx % 5];
                format!(
                    "Protoboard • {} {}, {} {}",
                    s.insp_col, col, s.insp_row, row
                )
            } else if pref.port_idx < 640 {
                let col = (pref.port_idx - 320) / 5 + 1;
                let row = ['F', 'G', 'H', 'I', 'J'][(pref.port_idx - 320) % 5];
                format!(
                    "Protoboard • {} {}, {} {}",
                    s.insp_col, col, s.insp_row, row
                )
            } else {
                let rail = (pref.port_idx - 640) / 60;
                let rname = match rail {
                    0 => s.insp_rail_top_v,
                    1 => s.insp_rail_top_g,
                    2 => s.insp_rail_bot_v,
                    _ => s.insp_rail_bot_g,
                };
                format!("Protoboard • {rname}")
            }
        }
        BoardKind::FuenteDC => {
            if pref.port_idx < 4 {
                "5V DC • +5V (Vcc)".to_string()
            } else {
                "5V DC • GND (-)".to_string()
            }
        }
        BoardKind::Interruptores => {
            if pref.port_idx == 24 {
                format!("{} • Vcc", s.board_switches)
            } else if pref.port_idx == 25 {
                format!("{} • GND", s.board_switches)
            } else {
                let ch = pref.port_idx / 3;
                let lbl = board.channel_labels[ch].trim();
                if lbl.is_empty() {
                    format!("{} • #{ch}", s.board_switches)
                } else {
                    format!("{} • {lbl}", s.board_switches)
                }
            }
        }
        BoardKind::Pulsadores => {
            if pref.port_idx == 24 {
                format!("{} • Vcc", s.board_pushbuttons)
            } else if pref.port_idx == 25 {
                format!("{} • GND", s.board_pushbuttons)
            } else {
                let ch = pref.port_idx / 3;
                let lbl = board.channel_labels[ch].trim();
                if lbl.is_empty() {
                    format!("{} • #{ch}", s.board_pushbuttons)
                } else {
                    format!("{} • {lbl}", s.board_pushbuttons)
                }
            }
        }
        BoardKind::Leds => {
            if pref.port_idx == 8 {
                format!("{} • GND", s.board_leds)
            } else {
                let ch = pref.port_idx;
                let lbl = board.channel_labels[ch].trim();
                if lbl.is_empty() {
                    format!("{} • LED {ch}", s.board_leds)
                } else {
                    format!("{} • LED ({lbl})", s.board_leds)
                }
            }
        }
        BoardKind::Temporizadores => {
            if pref.port_idx == 12 {
                format!("{} • Vcc", s.board_timer)
            } else if pref.port_idx == 13 {
                format!("{} • GND", s.board_timer)
            } else {
                let hz = ["10 Hz", "5 Hz", "2 Hz", "1 Hz"][pref.port_idx / 3];
                format!("{} • {}", s.board_timer, hz)
            }
        }
        BoardKind::SieteSegmentos => {
            if pref.port_idx == 32 {
                format!("{} • Vcc", s.board_seven_seg)
            } else {
                let digit = pref.port_idx / 8 + 1;
                let seg = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'p'][pref.port_idx % 8];
                format!("{} • D{digit}.{seg}", s.board_seven_seg)
            }
        }
        BoardKind::Pla => "PLA".to_string(),
    };

    let ntype = net_type_label(port.net_type, lang);
    let st = logic_state_label(port.state, lang);
    let mut out = format!(
        "{location}\n{}: #{} ({ntype})  •  {}: {st}",
        s.insp_net, port.net_id, s.insp_state
    );

    if let Some((chip_idx, pin, ptype)) = ws.chip_pin_on_proto_strip(pref) {
        let spec = ws.chips[chip_idx].spec();
        out.push_str(&format!(
            "\n{} • {} {} ({})",
            spec.silkscreen(),
            s.insp_pin,
            pin,
            net_type_label(ptype, lang)
        ));
    }
    Some(out)
}

fn format_chip_tooltip(ws: &Workspace, chip_idx: usize, lang: Language) -> String {
    let s = i18n::tr(lang);
    let chip = &ws.chips[chip_idx];
    let spec = chip.spec();
    let desc = i18n::chip_menu_label(chip.menu_id, lang).unwrap_or(spec.menu_label);
    let mut out = format!("{} ({} pins)\n{desc}", spec.silkscreen(), chip.num_pins);
    if ws.power_on && chip.protoboard_id != -1 {
        let pwr = if ws.is_chip_powered(chip_idx) {
            s.insp_powered
        } else {
            s.insp_unpowered
        };
        out.push_str(&format!("\n{pwr}"));
    }
    out
}

pub fn net_type_label(ty: PortType, lang: Language) -> &'static str {
    let s = i18n::tr(lang);
    match ty {
        PortType::Input => s.net_type_input,
        PortType::Output => s.net_type_output,
        PortType::Vcc => s.net_type_vcc,
        PortType::Gnd => s.net_type_gnd,
        PortType::Floating => s.net_type_floating,
        PortType::NoConnect => s.net_type_nc,
    }
}

fn logic_state_label(st: LogicState, lang: Language) -> &'static str {
    let s = i18n::tr(lang);
    match st {
        LogicState::High => s.state_high,
        LogicState::Low => s.state_low,
        LogicState::HighZ => s.state_highz,
    }
}

fn handle_mouse(
    ui: &Ui,
    response: &egui::Response,
    ws: &mut Workspace,
    mode: &mut InteractionMode,
    canvas_pt: Option<(i32, i32)>,
    pointer_pos: Option<egui::Pos2>,
    events: &mut CanvasEvents,
) {
    let (left_pressed, left_released, right_pressed) = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_released(),
            i.pointer.secondary_pressed(),
        )
    });

    let press_inside = response.hovered() || response.is_pointer_button_down_on();

    match mode.clone() {
        InteractionMode::Idle => {
            let Some((cx, cy)) = canvas_pt else {
                return;
            };
            if left_pressed && press_inside {
                if !ws.power_on {
                    // 1. Hit-test DC Power Switch (board[0], only if not occluded by another board)
                    if ws.topmost_board_idx_at(cx, cy) == Some(0)
                        && ws.boards[0].input_control_at(cx, cy).is_some()
                    {
                        if ws.toggle_power() {
                            events.oscillation_alert = true;
                        }
                        return;
                    }
                    // 2. Hit-test any Chip body (chips render above boards)
                    for idx in (0..ws.chips.len()).rev() {
                        if ws.chips[idx].hit_test(cx, cy) {
                            events.clicked_chip = Some(idx);
                            let snapshot = ws.clone();
                            let ox = cx - ws.chips[idx].x;
                            let oy = cy - ws.chips[idx].y;
                            ws.unmount_chip(idx);
                            *mode = InteractionMode::DraggingChip {
                                chip_idx: idx,
                                offset_x: ox,
                                offset_y: oy,
                                snapshot,
                            };
                            return;
                        }
                    }
                    // 3. Hit-test topmost Board drag handle
                    if let Some(b) = ws.topmost_board_at(cx, cy) {
                        if b.hit_drag_handle(cx, cy) {
                            let bid = b.id;
                            let snapshot = ws.clone();
                            *mode = InteractionMode::DraggingBoard {
                                board_id: bid,
                                last_x: cx,
                                last_y: cy,
                                moved: false,
                                snapshot,
                            };
                            return;
                        }
                    }
                    // 4. Hit-test any unoccupied port on the topmost Board -> start CreatingWire
                    if let Some(pref) = ws.port_at(cx, cy) {
                        if let Some(board) = ws.board_by_id(pref.board_id) {
                            if !board.ports[pref.port_idx].occupied {
                                let snapshot = ws.clone();
                                let start = board.port_center(pref.port_idx);
                                let cable = Cable::start_new(
                                    start,
                                    pref.board_id,
                                    pref.port_idx,
                                    ws.active_wire_color,
                                );
                                *mode = InteractionMode::CreatingWire { cable, snapshot };
                                return;
                            } else {
                                events.wire_rejected = Some(ConnectRejectReason::PortOccupied);
                                return;
                            }
                        }
                    }
                    // 5. Hit-test existing Wire editable interior segment
                    for idx in (0..ws.wires.len()).rev() {
                        if let Some(seg) = ws.wires[idx].hit_test_interior(cx, cy) {
                            let snapshot = ws.clone();
                            *mode = InteractionMode::ReshapingWire {
                                wire_idx: idx,
                                seg_idx: seg,
                                moved: false,
                                snapshot,
                            };
                            return;
                        }
                    }
                    // 6. Hit-test TableroPLA switch/fuse (only if topmost)
                    if let Some(bidx) = ws.topmost_board_idx_at(cx, cy) {
                        let b = &mut ws.boards[bidx];
                        if b.kind == BoardKind::Pla {
                            let lx = cx - b.x;
                            let ly = cy - b.y;
                            if let Some(pla) = &mut b.pla {
                                if pla.click_local(lx, ly) {
                                    return;
                                }
                            }
                        }
                    }
                    // 7. Safe-Zone Chassis Drag on topmost Board (away from terminals & controls)
                    if let Some(b) = ws.topmost_board_at(cx, cy) {
                        if b.can_drag_at(cx, cy) {
                            let bid = b.id;
                            let snapshot = ws.clone();
                            *mode = InteractionMode::DraggingBoard {
                                board_id: bid,
                                last_x: cx,
                                last_y: cy,
                                moved: false,
                                snapshot,
                            };
                        }
                    }
                } else {
                    // LBUTTONDOWN (powerOn == 1)
                    // Chips render above all boards; clicking one selects it in the IC Diagram window
                    for idx in (0..ws.chips.len()).rev() {
                        if ws.chips[idx].hit_test(cx, cy) {
                            events.clicked_chip = Some(idx);
                            return;
                        }
                    }
                    // Only the topmost visible board covering (cx, cy) receives input
                    if let Some(bidx) = ws.topmost_board_idx_at(cx, cy) {
                        match ws.boards[bidx].kind {
                            BoardKind::FuenteDC => {
                                if bidx == 0
                                    && ws.boards[0].input_control_at(cx, cy).is_some()
                                    && ws.toggle_power()
                                {
                                    events.oscillation_alert = true;
                                }
                            }
                            BoardKind::Interruptores => {
                                if let Some(sw_idx) = ws.boards[bidx].input_control_at(cx, cy) {
                                    ws.boards[bidx].switches[sw_idx] =
                                        !ws.boards[bidx].switches[sw_idx];
                                    if ws.run_simulation() {
                                        events.oscillation_alert = true;
                                    }
                                }
                            }
                            BoardKind::Pulsadores => {
                                if let Some(btn_idx) = ws.boards[bidx].input_control_at(cx, cy) {
                                    let bid = ws.boards[bidx].id;
                                    ws.boards[bidx].switches[btn_idx] = true;
                                    if ws.run_simulation() {
                                        events.oscillation_alert = true;
                                    }
                                    *mode = InteractionMode::HoldingPushbutton {
                                        board_id: bid,
                                        button_idx: btn_idx,
                                    };
                                }
                            }
                            BoardKind::Pla => {
                                let b = &mut ws.boards[bidx];
                                let lx = cx - b.x;
                                let ly = cy - b.y;
                                if let Some(pla) = &mut b.pla {
                                    if pla.click_local(lx, ly) {}
                                }
                            }
                            _ => {}
                        }
                    }
                }
            } else if right_pressed && press_inside {
                // RBUTTONDOWN: keep fast 1-click delete on chips & wires when power OFF;
                // right-clicking any removable or renameable board opens a clean context menu.
                if !ws.power_on {
                    for idx in (0..ws.chips.len()).rev() {
                        if ws.chips[idx].hit_test(cx, cy) {
                            events.undo_snapshot = Some(ws.clone());
                            ws.remove_chip(idx);
                            events.modified = true;
                            return;
                        }
                    }
                    for idx in (0..ws.wires.len()).rev() {
                        if ws.wires[idx].hit_test_interior(cx, cy).is_some() {
                            events.undo_snapshot = Some(ws.clone());
                            ws.remove_wire(idx);
                            events.modified = true;
                            return;
                        }
                    }
                }
                if let Some(idx) = ws.topmost_board_idx_at(cx, cy) {
                    let b = &ws.boards[idx];
                    let has_actions = idx >= 1 || b.has_renameable_channels();
                    if has_actions {
                        if let Some(screen_pos) = pointer_pos {
                            events.board_context_menu = Some(BoardContextRequest {
                                board_id: b.id,
                                channel_hint: b.channel_at(cx, cy),
                                screen_pos,
                            });
                        }
                    }
                }
            }
        }
        InteractionMode::DraggingChip {
            chip_idx,
            offset_x,
            offset_y,
            snapshot,
        } => {
            if let Some((cx, cy)) = canvas_pt {
                if let Some(chip) = ws.chips.get_mut(chip_idx) {
                    let (w, h) = chip.package_size();
                    chip.x = (cx - offset_x).clamp(0, CANVAS_WIDTH - w);
                    chip.y = (cy - offset_y).clamp(0, CANVAS_HEIGHT - h);
                }
            }
            if left_released {
                if chip_idx < ws.chips.len() {
                    match ws.try_mount_chip_checked(chip_idx) {
                        Ok(()) => {
                            events.undo_snapshot = Some(snapshot);
                            events.modified = true;
                        }
                        Err(reason) => {
                            if reason != ChipMountRejectReason::OutsideProtoboard {
                                events.chip_rejected = Some(reason);
                            }
                            if snapshot.chips.get(chip_idx).map(|c| c.protoboard_id) != Some(-1) {
                                events.undo_snapshot = Some(snapshot);
                                events.modified = true;
                            }
                        }
                    }
                }
                *mode = InteractionMode::Idle;
            }
        }
        InteractionMode::DraggingBoard {
            board_id,
            last_x,
            last_y,
            mut moved,
            snapshot,
        } => {
            if let Some((cx, cy)) = canvas_pt {
                let dx = cx - last_x;
                let dy = cy - last_y;
                if dx != 0 || dy != 0 {
                    ws.move_board(board_id, dx, dy);
                    events.modified = true;
                    moved = true;
                    *mode = InteractionMode::DraggingBoard {
                        board_id,
                        last_x: cx,
                        last_y: cy,
                        moved,
                        snapshot: snapshot.clone(),
                    };
                }
            }
            if left_released {
                if moved {
                    events.undo_snapshot = Some(snapshot);
                }
                *mode = InteractionMode::Idle;
            }
        }
        InteractionMode::CreatingWire {
            mut cable,
            snapshot,
        } => {
            if let Some((cx, cy)) = canvas_pt {
                cable.update_creation((cx, cy));
            }
            if left_released {
                if let Some((cx, cy)) = canvas_pt {
                    if let Some(target_port) = ws.port_at(cx, cy) {
                        // Ignore releasing directly on the exact same starting hole (cancel)
                        let same_hole = cable.board_id_a == target_port.board_id
                            && cable.port_idx_a == Some(target_port.port_idx);
                        if !same_hole {
                            let wire_col = cable.color;
                            match ws.connect_wire_checked(cable, target_port) {
                                Ok(()) => {
                                    events.undo_snapshot = Some(snapshot);
                                    events.wire_created_color = Some(wire_col);
                                    events.modified = true;
                                }
                                Err(reason) => {
                                    events.wire_rejected = Some(reason);
                                }
                            }
                        }
                    }
                }
                *mode = InteractionMode::Idle;
            } else {
                *mode = InteractionMode::CreatingWire { cable, snapshot };
            }
        }
        InteractionMode::ReshapingWire {
            wire_idx,
            seg_idx,
            mut moved,
            snapshot,
        } => {
            if let Some((cx, cy)) = canvas_pt {
                if let Some(wire) = ws.wires.get_mut(wire_idx) {
                    let before = wire.v;
                    wire.reshape_segment(seg_idx, (cx, cy));
                    if wire.v != before {
                        events.modified = true;
                        moved = true;
                        *mode = InteractionMode::ReshapingWire {
                            wire_idx,
                            seg_idx,
                            moved,
                            snapshot: snapshot.clone(),
                        };
                    }
                }
            }
            if left_released {
                if moved {
                    events.undo_snapshot = Some(snapshot);
                }
                *mode = InteractionMode::Idle;
            }
        }
        InteractionMode::HoldingPushbutton {
            board_id,
            button_idx,
        } => {
            if left_released {
                if let Some(b) = ws.board_by_id_mut(board_id) {
                    b.switches[button_idx] = false;
                }
                if ws.run_simulation() {
                    events.oscillation_alert = true;
                }
                *mode = InteractionMode::Idle;
            }
        }
    }
}

/// Assign 1-based `#1`, `#2`, ... ordinals only for chip part numbers that appear more than once
/// on the workspace, ordered left-to-right to match the Cross Reference table.
fn compute_duplicate_chip_ordinals(ws: &Workspace) -> Vec<Option<usize>> {
    use std::collections::HashMap;
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for c in &ws.chips {
        *counts.entry(c.menu_id).or_insert(0) += 1;
    }
    let mut order: Vec<usize> = (0..ws.chips.len()).collect();
    order.sort_by_key(|&i| {
        let c = &ws.chips[i];
        (
            c.protoboard_id,
            c.mounted_col.unwrap_or(usize::MAX),
            c.x,
            c.y,
        )
    });
    let mut seen: HashMap<i32, usize> = HashMap::new();
    let mut out = vec![None; ws.chips.len()];
    for idx in order {
        let mid = ws.chips[idx].menu_id;
        if counts.get(&mid).copied().unwrap_or(0) > 1 {
            let n = seen.entry(mid).or_insert(0);
            *n += 1;
            out[idx] = Some(*n);
        }
    }
    out
}
