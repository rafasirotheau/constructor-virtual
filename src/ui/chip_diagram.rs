use std::f32::consts::PI;

use egui::{
    Align2, Color32, Context, FontId, Painter, Pos2, Rect, Rounding, Sense, Stroke, Vec2, Window,
};

use crate::chips::pinouts::{pinout_info, GateKind, InternalGate};
use crate::i18n::{self, Language};
use crate::model::{LogicState, PortType};
use crate::sim::Workspace;

/// Render the movable bottom-left floating window displaying the DIP pinout & internal gate
/// schematic, with a dropdown to pick among all ICs currently in the workspace.
/// Returns `false` if the user closed the window via its `×` button.
pub fn show_chip_diagram_window(
    ctx: &Context,
    ws: &Workspace,
    selected_chip: &mut usize,
    hovered_chip_pin: Option<(usize, usize)>,
    lang: Language,
) -> bool {
    let s = i18n::tr(lang);

    if !ws.chips.is_empty() && *selected_chip >= ws.chips.len() {
        *selected_chip = ws.chips.len() - 1;
    }

    let screen = ctx.screen_rect();
    let default_pos = Pos2::new(12.0, (screen.max.y - 295.0).max(80.0));

    let mut open = true;
    Window::new(s.diagram_title)
        .id(egui::Id::new("chip_internal_diagram_window"))
        .open(&mut open)
        .default_pos(default_pos)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            if ws.chips.is_empty() {
                ui.add_space(6.0);
                ui.label(s.diagram_no_ics);
                ui.add_space(6.0);
                return;
            }

            let chip_option_label = |idx: usize| -> String {
                let c = &ws.chips[idx];
                let sp = c.spec();
                if let Some(col) = c.mounted_col {
                    format!(
                        "#{} — {} ({} {})",
                        idx + 1,
                        sp.silkscreen(),
                        s.insp_col,
                        col + 1
                    )
                } else {
                    format!(
                        "#{} — {} ({})",
                        idx + 1,
                        sp.silkscreen(),
                        s.diagram_unmounted
                    )
                }
            };

            let current_text = chip_option_label(*selected_chip);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(s.diagram_select_ic).strong());
                egui::ComboBox::from_id_salt("chip_diagram_selector")
                    .selected_text(current_text)
                    .width(230.0)
                    .show_ui(ui, |ui| {
                        for idx in 0..ws.chips.len() {
                            let lbl = chip_option_label(idx);
                            ui.selectable_value(selected_chip, idx, lbl);
                        }
                    });
            });

            let chip_idx = *selected_chip;
            let chip = &ws.chips[chip_idx];
            let spec = chip.spec();
            let Some(info) = pinout_info(chip.menu_id) else {
                return;
            };
            let desc = i18n::chip_menu_label(chip.menu_id, lang).unwrap_or(spec.menu_label);

            ui.add_space(2.0);
            ui.label(egui::RichText::new(desc).size(11.5).italics());
            ui.add_space(4.0);

            let half = chip.num_pins / 2;
            let pitch = if half >= 10 { 32.0_f32 } else { 38.0_f32 };
            let canvas_w = (half as f32) * pitch + 48.0;
            let canvas_h = if info.gates.is_empty() {
                165.0_f32
            } else {
                190.0_f32
            };

            let (rect, _resp) =
                ui.allocate_exact_size(Vec2::new(canvas_w, canvas_h), Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(252, 252, 250));
            painter.rect_stroke(
                rect,
                Rounding::same(4.0),
                Stroke::new(1.0_f32, Color32::from_rgb(180, 184, 190)),
            );

            let highlight_pin = hovered_chip_pin
                .filter(|&(hc, _)| hc == chip_idx)
                .map(|(_, pin)| pin);
            let live_states = read_live_pin_states(ws, chip_idx);

            draw_dip_datasheet(
                &painter,
                rect,
                chip.num_pins,
                spec.pinout,
                info.pins,
                info.gates,
                spec.silkscreen().as_str(),
                pitch,
                highlight_pin,
                &live_states,
                ws.power_on,
            );
        });

    open
}

fn read_live_pin_states(ws: &Workspace, chip_idx: usize) -> [Option<LogicState>; 25] {
    let mut out = [None; 25];
    let Some(chip) = ws.chips.get(chip_idx) else {
        return out;
    };
    let Some(col) = chip.mounted_col else {
        return out;
    };
    let Some(proto) = ws.board_by_id(chip.protoboard_id) else {
        return out;
    };
    for (pin, port_idx) in Workspace::chip_pin_port_indices(chip.num_pins, col) {
        if let Some(p) = proto.ports.get(port_idx) {
            out[pin] = Some(p.state);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn draw_dip_datasheet(
    painter: &Painter,
    rect: Rect,
    num_pins: usize,
    pinout_types: &str,
    pin_names: &[&str],
    gates: &[InternalGate],
    part_title: &str,
    pitch: f32,
    highlight_pin: Option<usize>,
    live_states: &[Option<LogicState>; 25],
    power_on: bool,
) {
    let half = num_pins / 2;
    let ink = Color32::from_rgb(30, 32, 36);
    let body_stroke = Stroke::new(1.5_f32, ink);

    let pin_w = (pitch * 0.62).min(24.0);
    let pin_h = 18.0_f32;
    let body_left = rect.min.x + 14.0;
    let body_right = rect.max.x - 14.0;
    let body_top = rect.min.y + 36.0;
    let body_bottom = rect.max.y - 36.0;
    let body_rect = Rect::from_min_max(
        Pos2::new(body_left, body_top),
        Pos2::new(body_right, body_bottom),
    );

    // Pin column centers left-to-right (symmetrically centered inside DIP body)
    let span_w = ((half - 1) as f32) * pitch;
    let first_col_x = body_rect.center().x - span_w * 0.5;
    let col_x = |col: usize| first_col_x + (col as f32) * pitch;

    // Helper: 1-based pin -> (x_center, is_top, y_inner_edge)
    let pin_anchor = |pin: usize| -> (f32, bool, f32) {
        if pin <= half {
            (col_x(pin - 1), false, body_bottom)
        } else {
            (col_x(num_pins - pin), true, body_top)
        }
    };

    // Draw DIP body outline
    painter.rect_filled(body_rect, 0.0, Color32::WHITE);
    painter.rect_stroke(body_rect, 0.0, body_stroke);

    // Draw left semicircular orientation notch
    let notch_r = 9.0_f32;
    let notch_c = Pos2::new(body_left, body_rect.center().y);
    let mut arc_pts = Vec::with_capacity(17);
    for step in 0..=16 {
        let ang = -PI * 0.5 + (step as f32 / 16.0) * PI;
        arc_pts.push(Pos2::new(
            notch_c.x + ang.cos() * notch_r,
            notch_c.y + ang.sin() * notch_r,
        ));
    }
    // Erase left border inside notch and draw arc
    painter.line_segment(
        [
            Pos2::new(body_left, notch_c.y - notch_r + 1.0),
            Pos2::new(body_left, notch_c.y + notch_r - 1.0),
        ],
        Stroke::new(2.5_f32, Color32::from_rgb(252, 252, 250)),
    );
    for seg in arc_pts.windows(2) {
        painter.line_segment([seg[0], seg[1]], body_stroke);
    }

    // Draw pin boxes (1..=half bottom, num_pins..=half+1 top)
    let num_font = FontId::monospace(10.5);
    let label_font = FontId::monospace(if half >= 10 { 8.5 } else { 9.5 });

    for pin in 1..=num_pins {
        let (cx, is_top, edge_y) = pin_anchor(pin);
        let box_rect = if is_top {
            Rect::from_min_max(
                Pos2::new(cx - pin_w * 0.5, edge_y - pin_h),
                Pos2::new(cx + pin_w * 0.5, edge_y),
            )
        } else {
            Rect::from_min_max(
                Pos2::new(cx - pin_w * 0.5, edge_y),
                Pos2::new(cx + pin_w * 0.5, edge_y + pin_h),
            )
        };

        let ptype = PortType::from_char(pinout_types.as_bytes()[pin - 1] as char);
        let name = pin_names[pin - 1];
        let is_vcc = ptype == PortType::Vcc || name == "VCC";
        let is_gnd = ptype == PortType::Gnd || name == "GND";
        let is_highlighted = highlight_pin == Some(pin);

        let fill = if is_highlighted {
            Color32::from_rgb(165, 240, 255)
        } else if is_vcc {
            Color32::from_rgb(255, 224, 224)
        } else if is_gnd {
            Color32::from_rgb(225, 232, 242)
        } else if ptype == PortType::Output {
            Color32::from_rgb(226, 246, 230)
        } else if ptype == PortType::NoConnect {
            Color32::from_rgb(238, 238, 238)
        } else {
            Color32::WHITE
        };

        painter.rect_filled(box_rect, 0.0, fill);
        let box_stroke = if is_highlighted {
            Stroke::new(2.0_f32, Color32::from_rgb(0, 145, 200))
        } else {
            Stroke::new(1.2_f32, ink)
        };
        painter.rect_stroke(box_rect, 0.0, box_stroke);

        painter.text(
            box_rect.center(),
            Align2::CENTER_CENTER,
            pin.to_string(),
            num_font.clone(),
            ink,
        );

        // Live logic indicator dot on outer edge when powered ON
        if power_on {
            if let Some(st) = live_states[pin] {
                let dot_y = if is_top {
                    box_rect.min.y - 5.0
                } else {
                    box_rect.max.y + 5.0
                };
                let dot_col = match st {
                    LogicState::High => Color32::from_rgb(35, 190, 65),
                    LogicState::Low => Color32::from_rgb(220, 145, 20),
                    LogicState::HighZ => Color32::from_rgb(160, 165, 175),
                };
                if !is_vcc && !is_gnd {
                    painter.circle_filled(Pos2::new(cx, dot_y), 3.0, dot_col);
                }
            }
        }

        // External VCC / GND labels outside pin boxes (just like datasheet image!)
        if is_vcc || is_gnd {
            let ext_y = if is_top {
                box_rect.min.y - 9.0
            } else {
                box_rect.max.y + 9.0
            };
            let col = if is_vcc {
                Color32::from_rgb(190, 25, 25)
            } else {
                ink
            };
            painter.text(
                Pos2::new(cx, ext_y),
                Align2::CENTER_CENTER,
                name,
                FontId::proportional(10.5),
                col,
            );
        } else if gates.is_empty() {
            // For MSI/sequential/counter/memory ICs, draw pin name cleanly inside body aligned with pin
            let inner_y = if is_top { edge_y + 13.0 } else { edge_y - 13.0 };
            let name_col = if ptype == PortType::Output {
                Color32::from_rgb(20, 110, 45)
            } else if ptype == PortType::NoConnect {
                Color32::from_rgb(140, 140, 145)
            } else {
                ink
            };
            painter.text(
                Pos2::new(cx, inner_y),
                Align2::CENTER_CENTER,
                name,
                label_font.clone(),
                name_col,
            );
        }
    }

    if !gates.is_empty() {
        draw_internal_gates(painter, body_rect, gates, &pin_anchor, ink);
    } else {
        // Center part label inside MSI DIP body
        painter.text(
            body_rect.center(),
            Align2::CENTER_CENTER,
            part_title,
            FontId::monospace(14.0),
            Color32::from_rgb(115, 120, 128),
        );
    }
}

fn draw_internal_gates(
    painter: &Painter,
    body_rect: Rect,
    gates: &[InternalGate],
    pin_anchor: &dyn Fn(usize) -> (f32, bool, f32),
    ink: Color32,
) {
    let wire_stroke = Stroke::new(1.3_f32, ink);

    // Group gates into top-row, bottom-row, or center (single/cross-row gates)
    let top_y = body_rect.min.y + body_rect.height() * 0.28;
    let bot_y = body_rect.min.y + body_rect.height() * 0.72;
    let mid_y = body_rect.center().y;

    for (g_idx, gate) in gates.iter().enumerate() {
        let mut all_pins: Vec<usize> = gate.inputs.to_vec();
        all_pins.push(gate.output);

        let all_top = all_pins.iter().all(|&p| pin_anchor(p).1);
        let all_bot = all_pins.iter().all(|&p| !pin_anchor(p).1);

        let min_x = all_pins
            .iter()
            .map(|&p| pin_anchor(p).0)
            .fold(f32::INFINITY, f32::min);
        let max_x = all_pins
            .iter()
            .map(|&p| pin_anchor(p).0)
            .fold(f32::NEG_INFINITY, f32::max);

        let (out_x, _out_top, out_edge_y) = pin_anchor(gate.output);
        let avg_in_x = gate.inputs.iter().map(|&p| pin_anchor(p).0).sum::<f32>()
            / (gate.inputs.len().max(1) as f32);

        // Determine gate orientation (facing right if output is right of inputs, else facing left)
        let facing_right = out_x >= avg_in_x;

        let gate_w = match gate.kind {
            GateKind::Not => 16.0_f32,
            GateKind::Aoi => 36.0_f32,
            _ if gate.inputs.len() >= 5 => 32.0_f32,
            _ => 24.0_f32,
        };
        let gate_h = match gate.kind {
            GateKind::Not => 16.0_f32,
            _ if gate.inputs.len() >= 5 => 34.0_f32,
            _ => 22.0_f32,
        };

        let gate_cy = if gates.len() == 1 {
            mid_y
        } else if all_top {
            top_y
        } else if all_bot {
            bot_y
        } else {
            // Cross-row gate (e.g. 7410/7411/7427 gate 1 or 7451/74260)
            if g_idx % 2 == 0 {
                top_y + 10.0
            } else {
                bot_y - 10.0
            }
        };

        let mut gate_cx = if gates.len() == 1 {
            body_rect.center().x + 12.0
        } else {
            (min_x + max_x) * 0.5
        };
        // Keep gate safely inside body margins
        gate_cx = gate_cx.clamp(
            body_rect.min.x + gate_w * 0.5 + 16.0,
            body_rect.max.x - gate_w * 0.5 - 12.0,
        );

        let gate_rect =
            Rect::from_center_size(Pos2::new(gate_cx, gate_cy), Vec2::new(gate_w, gate_h));
        let (in_x, out_tip_x) = draw_gate_symbol(painter, gate_rect, gate.kind, facing_right, ink);

        // Route output wire from gate tip to output pin
        let out_y = gate_rect.center().y;
        painter.line_segment(
            [Pos2::new(out_tip_x, out_y), Pos2::new(out_x, out_y)],
            wire_stroke,
        );
        painter.line_segment(
            [Pos2::new(out_x, out_y), Pos2::new(out_x, out_edge_y)],
            wire_stroke,
        );

        // Route each input wire cleanly to evenly spaced terminals along the gate input edge
        let n_in = gate.inputs.len();
        for (idx, &in_pin) in gate.inputs.iter().enumerate() {
            let (px, is_top, edge_y) = pin_anchor(in_pin);
            let frac = if n_in == 1 {
                0.5
            } else {
                0.15 + 0.70 * (idx as f32 / (n_in - 1) as f32)
            };
            let term_y = gate_rect.min.y + frac * gate_rect.height();

            // Approach stub in front of gate input
            let stub_x = if facing_right {
                (in_x - 7.0 - (idx as f32) * 3.0).max(body_rect.min.x + 12.0)
            } else {
                (in_x + 7.0 + (idx as f32) * 3.0).min(body_rect.max.x - 10.0)
            };

            // If pin is already on the input side of the gate, route directly L-shaped; else dogleg nicely
            let pin_on_input_side = if facing_right {
                px <= in_x - 3.0
            } else {
                px >= in_x + 3.0
            };
            if pin_on_input_side {
                painter.line_segment([Pos2::new(px, edge_y), Pos2::new(px, term_y)], wire_stroke);
                painter.line_segment(
                    [Pos2::new(px, term_y), Pos2::new(in_x, term_y)],
                    wire_stroke,
                );
            } else {
                let lane_y = if is_top {
                    body_rect.min.y + 6.0 + (idx as f32) * 3.0
                } else {
                    body_rect.max.y - 6.0 - (idx as f32) * 3.0
                };
                painter.line_segment([Pos2::new(px, edge_y), Pos2::new(px, lane_y)], wire_stroke);
                painter.line_segment(
                    [Pos2::new(px, lane_y), Pos2::new(stub_x, lane_y)],
                    wire_stroke,
                );
                painter.line_segment(
                    [Pos2::new(stub_x, lane_y), Pos2::new(stub_x, term_y)],
                    wire_stroke,
                );
                painter.line_segment(
                    [Pos2::new(stub_x, term_y), Pos2::new(in_x, term_y)],
                    wire_stroke,
                );
            }
        }
    }
}

/// Draw an IEEE/ANSI logic gate symbol inside `r`, returning `(input_edge_x, output_tip_x)`.
fn draw_gate_symbol(
    painter: &Painter,
    r: Rect,
    kind: GateKind,
    facing_right: bool,
    ink: Color32,
) -> (f32, f32) {
    let st = Stroke::new(1.5_f32, ink);
    let bubble_r = 3.0_f32;
    let dir = if facing_right { 1.0_f32 } else { -1.0_f32 };
    let x_in = if facing_right { r.min.x } else { r.max.x };
    let x_out_body = if facing_right { r.max.x } else { r.min.x };

    match kind {
        GateKind::Not => {
            let tip_x = x_out_body - dir * (bubble_r * 2.0);
            let pts = [
                Pos2::new(x_in, r.min.y),
                Pos2::new(tip_x, r.center().y),
                Pos2::new(x_in, r.max.y),
                Pos2::new(x_in, r.min.y),
            ];
            for seg in pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], st);
            }
            let bc = Pos2::new(tip_x + dir * bubble_r, r.center().y);
            painter.circle_filled(bc, bubble_r, Color32::WHITE);
            painter.circle_stroke(bc, bubble_r, st);
            (x_in, x_out_body)
        }
        GateKind::And | GateKind::Nand => {
            let has_bubble = kind == GateKind::Nand;
            let body_end = if has_bubble {
                x_out_body - dir * (bubble_r * 2.0)
            } else {
                x_out_body
            };
            let arc_r = r.height() * 0.5;
            let arc_cx = body_end - dir * arc_r;

            // Back vertical + top/bottom horizontal lines
            painter.line_segment([Pos2::new(x_in, r.min.y), Pos2::new(x_in, r.max.y)], st);
            painter.line_segment([Pos2::new(x_in, r.min.y), Pos2::new(arc_cx, r.min.y)], st);
            painter.line_segment([Pos2::new(x_in, r.max.y), Pos2::new(arc_cx, r.max.y)], st);

            // Semicircular front
            let mut pts = Vec::with_capacity(17);
            for i in 0..=16 {
                let ang = -PI * 0.5 + (i as f32 / 16.0) * PI;
                pts.push(Pos2::new(
                    arc_cx + dir * ang.cos() * arc_r,
                    r.center().y + ang.sin() * arc_r,
                ));
            }
            for seg in pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], st);
            }

            if has_bubble {
                let bc = Pos2::new(body_end + dir * bubble_r, r.center().y);
                painter.circle_filled(bc, bubble_r, Color32::WHITE);
                painter.circle_stroke(bc, bubble_r, st);
            }
            (x_in, x_out_body)
        }
        GateKind::Or | GateKind::Nor | GateKind::Xor => {
            let has_bubble = kind == GateKind::Nor;
            let is_xor = kind == GateKind::Xor;
            let body_end = if has_bubble {
                x_out_body - dir * (bubble_r * 2.0)
            } else {
                x_out_body
            };
            let back_x = if is_xor { x_in + dir * 3.5 } else { x_in };
            let curve_depth = 4.5_f32;

            // Concave back arc
            let draw_back_curve = |bx: f32| {
                let mut pts = Vec::with_capacity(13);
                for i in 0..=12 {
                    let t = i as f32 / 12.0;
                    let y = r.min.y + t * r.height();
                    let bulge = (1.0 - (2.0 * t - 1.0).powi(2)) * curve_depth;
                    pts.push(Pos2::new(bx + dir * bulge, y));
                }
                for seg in pts.windows(2) {
                    painter.line_segment([seg[0], seg[1]], st);
                }
            };
            draw_back_curve(back_x);
            if is_xor {
                draw_back_curve(x_in);
            }

            // Curved upper & lower front meeting at pointed tip (body_end, center.y)
            let span = (body_end - back_x).abs();
            let mut top_pts = Vec::with_capacity(13);
            let mut bot_pts = Vec::with_capacity(13);
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let x = back_x + dir * t * span;
                let dy = (1.0 - t * t) * (r.height() * 0.5);
                top_pts.push(Pos2::new(x, r.center().y - dy));
                bot_pts.push(Pos2::new(x, r.center().y + dy));
            }
            for seg in top_pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], st);
            }
            for seg in bot_pts.windows(2) {
                painter.line_segment([seg[0], seg[1]], st);
            }

            if has_bubble {
                let bc = Pos2::new(body_end + dir * bubble_r, r.center().y);
                painter.circle_filled(bc, bubble_r, Color32::WHITE);
                painter.circle_stroke(bc, bubble_r, st);
            }
            (x_in + dir * 2.0, x_out_body)
        }
        GateKind::Aoi => {
            // Compact AOI box symbol with bubble
            let body_end = x_out_body - dir * (bubble_r * 2.0);
            let box_r = Rect::from_min_max(
                Pos2::new(x_in.min(body_end), r.min.y),
                Pos2::new(x_in.max(body_end), r.max.y),
            );
            painter.rect_filled(box_r, 2.0, Color32::WHITE);
            painter.rect_stroke(box_r, 2.0, st);
            painter.text(
                box_r.center(),
                Align2::CENTER_CENTER,
                "AOI",
                FontId::monospace(8.5),
                ink,
            );
            let bc = Pos2::new(body_end + dir * bubble_r, r.center().y);
            painter.circle_filled(bc, bubble_r, Color32::WHITE);
            painter.circle_stroke(bc, bubble_r, st);
            (x_in, x_out_body)
        }
    }
}
