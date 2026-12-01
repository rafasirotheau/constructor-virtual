use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Stroke, Vec2};

use crate::chips::ChipInstance;
use crate::i18n::{self, Language};
use crate::model::board::{Board, BoardKind, PlaState};
use crate::model::wire::Cable;
use crate::model::{LogicState, Port, PortType};

/// Canvas-to-screen coordinate transform supporting smooth zoom.
#[derive(Debug, Clone, Copy)]
pub struct CanvasTransform {
    pub origin: Pos2,
    pub zoom: f32,
}

impl CanvasTransform {
    pub fn new(origin: Pos2, zoom: f32) -> Self {
        Self { origin, zoom }
    }

    #[inline]
    pub fn s(self, v: f32) -> f32 {
        v * self.zoom
    }

    #[inline]
    pub fn pt(self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.origin.x + x * self.zoom, self.origin.y + y * self.zoom)
    }

    #[inline]
    pub fn rect_size(self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.pt(x, y), Vec2::new(w * self.zoom, h * self.zoom))
    }

    #[inline]
    pub fn rect_mm(self, x1: f32, y1: f32, x2: f32, y2: f32) -> Rect {
        Rect::from_min_max(self.pt(x1, y1), self.pt(x2, y2))
    }

    #[inline]
    pub fn stroke(self, w: f32, col: Color32) -> Stroke {
        Stroke::new((w * self.zoom).max(0.75), col)
    }

    #[inline]
    pub fn font_mono(self, size: f32) -> FontId {
        FontId::monospace((size * self.zoom).max(6.0))
    }

    #[inline]
    pub fn font_prop(self, size: f32) -> FontId {
        FontId::proportional((size * self.zoom).max(6.0))
    }
}

/// Draw clean-room workbench canvas background (`2000 × 1500` canvas px).
pub fn draw_background(painter: &Painter, tf: CanvasTransform, width: f32, height: f32) {
    let bg_rect = tf.rect_size(0.0, 0.0, width, height);
    painter.rect_filled(bg_rect, 0.0, Color32::from_rgb(208, 214, 204));

    let grid_color = Color32::from_rgb(196, 202, 192);
    let grid_stroke = tf.stroke(1.0, grid_color);
    let mut x = 0.0;
    while x <= width {
        painter.line_segment([tf.pt(x, 0.0), tf.pt(x, height)], grid_stroke);
        x += 26.0;
    }
    let mut y = 0.0;
    while y <= height {
        painter.line_segment([tf.pt(0.0, y), tf.pt(width, y)], grid_stroke);
        y += 26.0;
    }
}

/// Draw a board (`Tablero::Dibuja`).
pub fn draw_board(painter: &Painter, tf: CanvasTransform, board: &Board, lang: Language) {
    if !board.visible {
        return;
    }
    let btf = CanvasTransform::new(tf.pt(board.x as f32, board.y as f32), tf.zoom);
    let rect = btf.rect_size(0.0, 0.0, board.width as f32, board.height as f32);

    match board.kind {
        BoardKind::Protoboard => draw_protoboard(painter, btf, rect, board),
        BoardKind::Interruptores => draw_switches_board(painter, btf, rect, board),
        BoardKind::Pulsadores => draw_pushbuttons_board(painter, btf, rect, board),
        BoardKind::Leds => draw_leds_board(painter, btf, rect, board),
        BoardKind::FuenteDC => draw_dc_supply(painter, btf, rect, board),
        BoardKind::Temporizadores => draw_timer_board(painter, btf, rect, board),
        BoardKind::SieteSegmentos => draw_seven_seg_board(painter, btf, rect, board),
        BoardKind::Pla => draw_pla_board(painter, btf, rect, board, lang),
    }
}

fn draw_handle(painter: &Painter, tf: CanvasTransform, x1: f32, y1: f32, x2: f32, y2: f32) {
    let rect = tf.rect_mm(x1, y1, x2, y2);
    painter.rect_filled(rect, tf.s(2.0), Color32::from_rgb(140, 146, 152));
    painter.rect_stroke(
        rect,
        tf.s(2.0),
        tf.stroke(1.0, Color32::from_rgb(65, 70, 75)),
    );
}

fn draw_hole(painter: &Painter, tf: CanvasTransform, port: &Port, border: Option<Color32>) {
    let r = tf.rect_mm(
        port.hitbox.x1 as f32,
        port.hitbox.y1 as f32,
        port.hitbox.x2 as f32 + 1.0,
        port.hitbox.y2 as f32 + 1.0,
    );
    let inner_col = if port.occupied {
        Color32::from_rgb(50, 50, 55)
    } else {
        Color32::from_rgb(24, 24, 28)
    };
    painter.rect_filled(r, tf.s(1.0), inner_col);
    let stroke_col = border.unwrap_or(Color32::from_rgb(115, 115, 110));
    painter.rect_stroke(r, tf.s(1.0), tf.stroke(1.0, stroke_col));
}

fn draw_protoboard(painter: &Painter, tf: CanvasTransform, rect: Rect, board: &Board) {
    painter.rect_filled(
        rect,
        Rounding::same(tf.s(4.0)),
        Color32::from_rgb(242, 238, 224),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(tf.s(4.0)),
        tf.stroke(1.5, Color32::from_rgb(130, 126, 112)),
    );

    // Upper & lower red/blue power rail lines
    painter.line_segment(
        [tf.pt(44.0, 6.0), tf.pt(834.0, 6.0)],
        tf.stroke(2.0, Color32::from_rgb(210, 40, 40)),
    );
    painter.line_segment(
        [tf.pt(44.0, 36.0), tf.pt(834.0, 36.0)],
        tf.stroke(2.0, Color32::from_rgb(35, 85, 210)),
    );
    painter.line_segment(
        [tf.pt(44.0, 239.0), tf.pt(834.0, 239.0)],
        tf.stroke(2.0, Color32::from_rgb(210, 40, 40)),
    );
    painter.line_segment(
        [tf.pt(44.0, 270.0), tf.pt(834.0, 270.0)],
        tf.stroke(2.0, Color32::from_rgb(35, 85, 210)),
    );

    // Center DIP channel trench
    let trench = tf.rect_mm(16.0, 127.0, board.width as f32 - 16.0, 148.0);
    painter.rect_filled(trench, tf.s(2.0), Color32::from_rgb(220, 215, 200));
    painter.rect_stroke(
        trench,
        tf.s(2.0),
        tf.stroke(1.0, Color32::from_rgb(175, 170, 155)),
    );

    // Left and right drag handles
    draw_handle(painter, tf, 2.0, 131.0, 13.0, 144.0);
    draw_handle(painter, tf, 863.0, 131.0, 875.0, 144.0);

    // Row labels A..E and F..J
    let font = tf.font_mono(9.5);
    let label_col = Color32::from_rgb(90, 90, 82);
    for (r, ch) in ['A', 'B', 'C', 'D', 'E'].iter().enumerate() {
        let y = 66.0 + 13.0 * r as f32;
        painter.text(
            tf.pt(12.0, y),
            Align2::CENTER_CENTER,
            ch.to_string(),
            font.clone(),
            label_col,
        );
        painter.text(
            tf.pt(864.0, y),
            Align2::CENTER_CENTER,
            ch.to_string(),
            font.clone(),
            label_col,
        );
    }
    for (r, ch) in ['F', 'G', 'H', 'I', 'J'].iter().enumerate() {
        let y = 157.0 + 13.0 * r as f32;
        painter.text(
            tf.pt(12.0, y),
            Align2::CENTER_CENTER,
            ch.to_string(),
            font.clone(),
            label_col,
        );
        painter.text(
            tf.pt(864.0, y),
            Align2::CENTER_CENTER,
            ch.to_string(),
            font.clone(),
            label_col,
        );
    }

    // Column markers 1, 5, 10, ..., 60
    let col_font = tf.font_mono(8.0);
    for col in [1usize, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60] {
        let cx = 27.0 + 13.0 * (col - 1) as f32;
        painter.text(
            tf.pt(cx, 52.0),
            Align2::CENTER_CENTER,
            col.to_string(),
            col_font.clone(),
            label_col,
        );
        painter.text(
            tf.pt(cx, 224.0),
            Align2::CENTER_CENTER,
            col.to_string(),
            col_font.clone(),
            label_col,
        );
    }

    for p in &board.ports {
        draw_hole(painter, tf, p, None);
    }
}

fn draw_module_chassis(painter: &Painter, tf: CanvasTransform, rect: Rect) {
    painter.rect_filled(
        rect,
        Rounding::same(tf.s(3.0)),
        Color32::from_rgb(222, 224, 226),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(tf.s(3.0)),
        tf.stroke(1.5, Color32::from_rgb(90, 95, 102)),
    );
}

fn draw_dc_supply(painter: &Painter, tf: CanvasTransform, rect: Rect, board: &Board) {
    painter.rect_filled(
        rect,
        Rounding::same(tf.s(4.0)),
        Color32::from_rgb(198, 204, 210),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(tf.s(4.0)),
        tf.stroke(1.5, Color32::from_rgb(70, 76, 82)),
    );

    draw_handle(painter, tf, 1.0, 52.0, 10.0, 69.0);

    painter.text(
        tf.pt(28.0, 18.0),
        Align2::CENTER_CENTER,
        "5V DC",
        tf.font_prop(10.0),
        Color32::from_rgb(40, 44, 48),
    );

    let led_center = tf.pt(31.0, 42.0);
    if board.power_on {
        painter.circle_filled(
            led_center,
            tf.s(8.0),
            Color32::from_rgba_unmultiplied(255, 50, 50, 70),
        );
        painter.circle_filled(led_center, tf.s(5.5), Color32::from_rgb(255, 35, 35));
    } else {
        painter.circle_filled(led_center, tf.s(5.5), Color32::from_rgb(105, 35, 35));
    }
    painter.circle_stroke(
        led_center,
        tf.s(5.5),
        tf.stroke(1.0, Color32::from_rgb(50, 50, 50)),
    );

    let sw_rect = tf.rect_size(24.0, 62.0, 15.0, 28.0);
    painter.rect_filled(sw_rect, tf.s(2.0), Color32::from_rgb(55, 58, 62));
    painter.rect_stroke(sw_rect, tf.s(2.0), tf.stroke(1.0, Color32::BLACK));
    let knob = if board.power_on {
        tf.rect_size(26.0, 64.0, 11.0, 12.0)
    } else {
        tf.rect_size(26.0, 76.0, 11.0, 12.0)
    };
    painter.rect_filled(
        knob,
        tf.s(1.5),
        if board.power_on {
            Color32::from_rgb(215, 55, 55)
        } else {
            Color32::from_rgb(140, 142, 146)
        },
    );
    painter.text(
        tf.pt(31.0, 98.0),
        Align2::CENTER_CENTER,
        if board.power_on { "ON" } else { "OFF" },
        tf.font_mono(9.0),
        Color32::from_rgb(35, 35, 35),
    );

    for (idx, p) in board.ports.iter().enumerate() {
        let border = if idx < 4 {
            Some(Color32::from_rgb(210, 35, 35))
        } else {
            Some(Color32::BLACK)
        };
        draw_hole(painter, tf, p, border);
    }
    painter.text(
        tf.pt(49.0, 14.0),
        Align2::CENTER_CENTER,
        "+",
        tf.font_mono(10.0),
        Color32::from_rgb(200, 30, 30),
    );
    painter.text(
        tf.pt(49.0, 74.0),
        Align2::CENTER_CENTER,
        "-",
        tf.font_mono(10.0),
        Color32::BLACK,
    );
}

fn draw_switches_board(painter: &Painter, tf: CanvasTransform, rect: Rect, board: &Board) {
    draw_module_chassis(painter, tf, rect);
    draw_handle(painter, tf, 0.0, 33.0, 6.0, 47.0);
    draw_handle(painter, tf, 199.0, 33.0, 206.0, 47.0);

    painter.text(
        tf.pt(28.0, 11.0),
        Align2::LEFT_CENTER,
        "Vcc",
        tf.font_mono(8.5),
        Color32::from_rgb(190, 30, 30),
    );
    painter.text(
        tf.pt(28.0, 69.0),
        Align2::LEFT_CENTER,
        "Gnd",
        tf.font_mono(8.5),
        Color32::BLACK,
    );

    for (idx, p) in board.ports.iter().enumerate() {
        let border = if idx == 24 {
            Some(Color32::from_rgb(200, 35, 35))
        } else if idx == 25 {
            Some(Color32::BLACK)
        } else {
            None
        };
        draw_hole(painter, tf, p, border);
    }

    // 8 latching toggle switches with crisp 0/1 indicator embedded right inside the rocker knob
    for i in 0..8 {
        let sx = 48.0 + 19.0 * i as f32;
        let sy = 45.0;
        let sw_rect = tf.rect_size(sx, sy, 15.0, 24.0);
        painter.rect_filled(sw_rect, tf.s(2.0), Color32::from_rgb(56, 60, 66));
        painter.rect_stroke(sw_rect, tf.s(2.0), tf.stroke(1.0, Color32::BLACK));
        let is_high = board.switches[i];
        let knob_y = if is_high { sy + 1.5 } else { sy + 12.0 };
        let knob = tf.rect_size(sx + 2.0, knob_y, 11.0, 10.5);
        painter.rect_filled(
            knob,
            tf.s(1.5),
            if is_high {
                Color32::from_rgb(72, 198, 92)
            } else {
                Color32::from_rgb(192, 195, 200)
            },
        );
        painter.text(
            knob.center(),
            Align2::CENTER_CENTER,
            if is_high { "1" } else { "0" },
            tf.font_mono(8.0),
            Color32::from_rgb(18, 20, 22),
        );
        let lbl = board.channel_labels[i].trim();
        if !lbl.is_empty() {
            painter.text(
                tf.pt(sx + 7.5, 75.0),
                Align2::CENTER_CENTER,
                lbl,
                tf.font_mono(7.8),
                Color32::from_rgb(15, 55, 95),
            );
        }
    }
}

fn draw_pushbuttons_board(painter: &Painter, tf: CanvasTransform, rect: Rect, board: &Board) {
    draw_module_chassis(painter, tf, rect);
    draw_handle(painter, tf, 0.0, 33.0, 6.0, 47.0);
    draw_handle(painter, tf, 199.0, 33.0, 206.0, 47.0);

    painter.text(
        tf.pt(28.0, 11.0),
        Align2::LEFT_CENTER,
        "Vcc",
        tf.font_mono(8.5),
        Color32::from_rgb(190, 30, 30),
    );
    painter.text(
        tf.pt(28.0, 69.0),
        Align2::LEFT_CENTER,
        "Gnd",
        tf.font_mono(8.5),
        Color32::BLACK,
    );

    for (idx, p) in board.ports.iter().enumerate() {
        let border = if idx == 24 {
            Some(Color32::from_rgb(200, 35, 35))
        } else if idx == 25 {
            Some(Color32::BLACK)
        } else {
            None
        };
        draw_hole(painter, tf, p, border);
    }

    for i in 0..8 {
        let sx = 48.0 + 19.0 * i as f32;
        let sy = 45.0;
        let sw_rect = tf.rect_size(sx, sy, 15.0, 24.0);
        painter.rect_filled(sw_rect, tf.s(2.0), Color32::from_rgb(175, 178, 182));
        painter.rect_stroke(
            sw_rect,
            tf.s(2.0),
            tf.stroke(1.0, Color32::from_rgb(75, 78, 82)),
        );
        let pressed = board.switches[i];
        let center = tf.pt(sx + 7.5, sy + 12.0);
        painter.circle_filled(
            center,
            tf.s(if pressed { 4.6 } else { 5.5 }),
            if pressed {
                Color32::from_rgb(240, 60, 60)
            } else {
                Color32::from_rgb(195, 45, 45)
            },
        );
        painter.circle_stroke(
            center,
            tf.s(5.5),
            tf.stroke(1.0, Color32::from_rgb(70, 20, 20)),
        );
        let lbl = board.channel_labels[i].trim();
        if !lbl.is_empty() {
            painter.text(
                tf.pt(sx + 7.5, 75.0),
                Align2::CENTER_CENTER,
                lbl,
                tf.font_mono(7.8),
                Color32::from_rgb(15, 55, 95),
            );
        }
    }
}

fn draw_leds_board(painter: &Painter, tf: CanvasTransform, rect: Rect, board: &Board) {
    draw_module_chassis(painter, tf, rect);
    draw_handle(painter, tf, 98.0, 0.0, 111.0, 6.0);

    painter.text(
        tf.pt(11.0, 24.0),
        Align2::CENTER_CENTER,
        "Gnd",
        tf.font_mono(8.5),
        Color32::BLACK,
    );

    for (idx, p) in board.ports.iter().enumerate() {
        let border = if idx == 8 { Some(Color32::BLACK) } else { None };
        draw_hole(painter, tf, p, border);
    }

    for i in 0..8 {
        let lit = board.is_led_lit(i);
        let center = tf.pt(46.0 + 20.0 * i as f32, 24.5);
        if lit {
            painter.circle_filled(
                center,
                tf.s(9.5),
                Color32::from_rgba_unmultiplied(255, 40, 40, 80),
            );
            painter.circle_filled(center, tf.s(6.5), Color32::from_rgb(255, 30, 30));
            painter.circle_filled(
                tf.pt(44.0 + 20.0 * i as f32, 22.5),
                tf.s(2.0),
                Color32::from_rgb(255, 185, 185),
            );
        } else {
            painter.circle_filled(center, tf.s(6.5), Color32::from_rgb(105, 40, 40));
        }
        painter.circle_stroke(
            center,
            tf.s(6.5),
            tf.stroke(1.0, Color32::from_rgb(55, 30, 30)),
        );
        let lbl = board.channel_labels[i].trim();
        if !lbl.is_empty() {
            painter.text(
                tf.pt(46.0 + 20.0 * i as f32, 10.5),
                Align2::CENTER_CENTER,
                lbl,
                tf.font_mono(8.2),
                Color32::from_rgb(130, 48, 5),
            );
        }
    }
}

fn draw_timer_board(painter: &Painter, tf: CanvasTransform, rect: Rect, board: &Board) {
    draw_module_chassis(painter, tf, rect);
    draw_handle(painter, tf, 0.0, 33.0, 6.0, 47.0);
    draw_handle(painter, tf, 199.0, 33.0, 206.0, 47.0);

    painter.text(
        tf.pt(28.0, 11.0),
        Align2::LEFT_CENTER,
        "Vcc",
        tf.font_mono(8.5),
        Color32::from_rgb(190, 30, 30),
    );
    painter.text(
        tf.pt(28.0, 69.0),
        Align2::LEFT_CENTER,
        "Gnd",
        tf.font_mono(8.5),
        Color32::BLACK,
    );

    for (idx, p) in board.ports.iter().enumerate() {
        let border = if idx == 12 {
            Some(Color32::from_rgb(200, 35, 35))
        } else if idx == 13 {
            Some(Color32::BLACK)
        } else {
            None
        };
        draw_hole(painter, tf, p, border);
    }

    let labels = ["10 Hz", "5 Hz", "2 Hz", "1 Hz"];
    let powered = board.is_powered();
    for (c, lbl) in labels.iter().enumerate() {
        let cx = 59.0 + 38.0 * c as f32;
        painter.text(
            tf.pt(cx, 54.0),
            Align2::CENTER_CENTER,
            *lbl,
            tf.font_mono(9.5),
            Color32::from_rgb(30, 35, 45),
        );
        let active = powered && board.timer_outputs[c];
        let led_pos = tf.pt(cx, 68.0);
        painter.circle_filled(
            led_pos,
            tf.s(4.5),
            if active {
                Color32::from_rgb(255, 40, 40)
            } else {
                Color32::from_rgb(95, 40, 40)
            },
        );
        painter.circle_stroke(
            led_pos,
            tf.s(4.5),
            tf.stroke(1.0, Color32::from_rgb(55, 55, 55)),
        );
    }
}

fn draw_seven_seg_board(painter: &Painter, tf: CanvasTransform, rect: Rect, board: &Board) {
    draw_module_chassis(painter, tf, rect);
    draw_handle(painter, tf, 232.0, 0.0, 246.0, 7.0);

    painter.text(
        tf.pt(16.0, 14.0),
        Align2::CENTER_CENTER,
        "Vcc",
        tf.font_mono(8.5),
        Color32::from_rgb(190, 30, 30),
    );

    let seg_names = ["a", "b", "c", "d", "e", "f", "g", "p"];
    for d in 0..4 {
        let base_port = d * 8;
        let dx = 36.0 + (d as f32) * 104.0;
        let dy = 14.0;
        let disp_rect = tf.rect_size(dx, dy, 92.0, 92.0);
        painter.rect_filled(disp_rect, tf.s(3.0), Color32::from_rgb(28, 30, 34));
        painter.rect_stroke(
            disp_rect,
            tf.s(3.0),
            tf.stroke(1.0, Color32::from_rgb(80, 84, 90)),
        );

        let lit_col = Color32::from_rgb(255, 0, 0);
        let off_col = Color32::from_rgb(64, 52, 52);

        let seg_color = |offset: usize| {
            if board.is_segment_lit(base_port + offset) {
                lit_col
            } else {
                off_col
            }
        };

        let x_l = dx + 18.0;
        let x_r = dx + 60.0;
        let y_t = dy + 12.0;
        let y_m = dy + 44.0;
        let y_b = dy + 76.0;
        let thick = 7.0;

        painter.rect_filled(
            tf.rect_mm(x_l + 6.0, y_t, x_r - 2.0, y_t + thick),
            tf.s(2.0),
            seg_color(0),
        );
        painter.rect_filled(
            tf.rect_mm(x_r - 2.0, y_t + 5.0, x_r + thick - 2.0, y_m),
            tf.s(2.0),
            seg_color(1),
        );
        painter.rect_filled(
            tf.rect_mm(x_r - 2.0, y_m + 5.0, x_r + thick - 2.0, y_b),
            tf.s(2.0),
            seg_color(2),
        );
        painter.rect_filled(
            tf.rect_mm(x_l + 6.0, y_b, x_r - 2.0, y_b + thick),
            tf.s(2.0),
            seg_color(3),
        );
        painter.rect_filled(
            tf.rect_mm(x_l, y_m + 5.0, x_l + thick, y_b),
            tf.s(2.0),
            seg_color(4),
        );
        painter.rect_filled(
            tf.rect_mm(x_l, y_t + 5.0, x_l + thick, y_m),
            tf.s(2.0),
            seg_color(5),
        );
        painter.rect_filled(
            tf.rect_mm(x_l + 6.0, y_m, x_r - 2.0, y_m + thick),
            tf.s(2.0),
            seg_color(6),
        );
        painter.circle_filled(tf.pt(dx + 76.0, y_b + 3.0), tf.s(4.2), seg_color(7));

        for (s, seg_name) in seg_names.iter().enumerate() {
            let pidx = base_port + s;
            let px = board.ports[pidx].cx as f32;
            painter.text(
                tf.pt(px, 112.0),
                Align2::CENTER_CENTER,
                *seg_name,
                tf.font_mono(8.0),
                Color32::from_rgb(45, 45, 50),
            );
        }
    }

    for (idx, p) in board.ports.iter().enumerate() {
        let border = if idx == 32 {
            Some(Color32::from_rgb(200, 35, 35))
        } else {
            None
        };
        draw_hole(painter, tf, p, border);
    }
}

fn draw_pla_board(
    painter: &Painter,
    tf: CanvasTransform,
    rect: Rect,
    board: &Board,
    lang: Language,
) {
    let s = i18n::tr(lang);
    painter.rect_filled(
        rect,
        Rounding::same(tf.s(2.0)),
        Color32::from_rgb(248, 248, 244),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(tf.s(2.0)),
        tf.stroke(1.5, Color32::BLACK),
    );

    painter.circle_filled(tf.pt(8.0, 8.0), tf.s(6.0), Color32::from_rgb(130, 140, 155));
    painter.circle_stroke(tf.pt(8.0, 8.0), tf.s(6.0), tf.stroke(1.0, Color32::BLACK));

    painter.text(
        tf.pt(275.0, 20.0),
        Align2::CENTER_CENTER,
        s.pla_title,
        tf.font_prop(14.0),
        Color32::BLACK,
    );
    painter.text(
        tf.pt(125.0, 42.0),
        Align2::CENTER_CENTER,
        s.pla_and_matrix,
        tf.font_prop(11.0),
        Color32::from_rgb(60, 60, 60),
    );
    painter.text(
        tf.pt(418.0, 42.0),
        Align2::CENTER_CENTER,
        s.pla_or_matrix,
        tf.font_prop(11.0),
        Color32::from_rgb(60, 60, 60),
    );

    let Some(pla) = &board.pla else {
        return;
    };
    let lines = pla.input_lines();
    let active_wire = Color32::from_rgb(210, 35, 35);
    let inactive_wire = Color32::from_rgb(55, 60, 70);

    for (i, &active) in lines.iter().enumerate() {
        let lx = PlaState::and_line_x(i) as f32;
        let col = if active { active_wire } else { inactive_wire };
        painter.line_segment([tf.pt(lx, 56.0), tf.pt(lx, 455.0)], tf.stroke(1.6, col));
    }

    for (j, &prod) in pla.products.iter().enumerate() {
        let ly = PlaState::product_line_y(j) as f32;
        painter.line_segment(
            [tf.pt(34.0, ly), tf.pt(260.0, ly)],
            tf.stroke(1.5, Color32::from_rgb(70, 75, 85)),
        );
        let gate_rect = tf.rect_size(260.0, ly - 10.0, 26.0, 20.0);
        let r = Rounding {
            nw: 0.0,
            sw: 0.0,
            ne: tf.s(10.0),
            se: tf.s(10.0),
        };
        painter.rect_filled(gate_rect, r, Color32::from_rgb(228, 232, 240));
        painter.rect_stroke(gate_rect, r, tf.stroke(1.2, Color32::BLACK));
        painter.text(
            gate_rect.center(),
            Align2::CENTER_CENTER,
            format!("P{}", j),
            tf.font_mono(8.5),
            Color32::BLACK,
        );

        let pcol = if prod { active_wire } else { inactive_wire };
        painter.line_segment([tf.pt(286.0, ly), tf.pt(515.0, ly)], tf.stroke(1.6, pcol));
    }

    let out_names = ["W", "X", "Y", "Z"];
    for k in 0..4 {
        let ox = PlaState::or_line_x(k) as f32;
        let ocol = if pla.outputs[k] {
            active_wire
        } else {
            inactive_wire
        };
        painter.line_segment(
            [tf.pt(ox, 56.0), tf.pt(ox, 445.0)],
            tf.stroke(1.6, Color32::from_rgb(70, 75, 85)),
        );
        let or_rect = tf.rect_size(ox - 12.0, 445.0, 24.0, 26.0);
        let r = Rounding {
            nw: tf.s(2.0),
            ne: tf.s(2.0),
            sw: tf.s(10.0),
            se: tf.s(10.0),
        };
        painter.rect_filled(or_rect, r, Color32::from_rgb(228, 232, 240));
        painter.rect_stroke(or_rect, r, tf.stroke(1.2, Color32::BLACK));
        painter.text(
            or_rect.center(),
            Align2::CENTER_CENTER,
            "OR",
            tf.font_mono(8.0),
            Color32::BLACK,
        );

        painter.line_segment([tf.pt(ox, 471.0), tf.pt(ox, 506.0)], tf.stroke(2.0, ocol));

        let led_c = tf.pt(343.0 + 50.0 * k as f32, 518.0);
        if pla.outputs[k] {
            painter.circle_filled(
                led_c,
                tf.s(12.0),
                Color32::from_rgba_unmultiplied(255, 40, 40, 75),
            );
            painter.circle_filled(led_c, tf.s(8.5), Color32::from_rgb(255, 30, 30));
        } else {
            painter.circle_filled(led_c, tf.s(8.5), Color32::from_rgb(100, 40, 40));
        }
        painter.circle_stroke(led_c, tf.s(8.5), tf.stroke(1.2, Color32::BLACK));
        painter.text(
            tf.pt(343.0 + 50.0 * k as f32, 544.0),
            Align2::CENTER_CENTER,
            out_names[k],
            tf.font_prop(13.0),
            Color32::BLACK,
        );
    }

    for (i, col_fuses) in pla.fuse_and.iter().enumerate() {
        let fx = PlaState::and_line_x(i) as f32;
        for (j, &intact) in col_fuses.iter().enumerate() {
            let fy = PlaState::product_line_y(j) as f32;
            if intact {
                painter.circle_filled(tf.pt(fx, fy), tf.s(4.5), Color32::BLACK);
            } else {
                painter.circle_stroke(
                    tf.pt(fx, fy),
                    tf.s(3.0),
                    tf.stroke(0.8, Color32::from_rgb(175, 175, 175)),
                );
            }
        }
    }

    for (k, col_fuses) in pla.fuse_or.iter().enumerate() {
        let fx = PlaState::or_line_x(k) as f32;
        for (j, &intact) in col_fuses.iter().enumerate() {
            let fy = PlaState::product_line_y(j) as f32;
            if intact {
                painter.circle_filled(tf.pt(fx, fy), tf.s(4.5), Color32::BLACK);
            } else {
                painter.circle_stroke(
                    tf.pt(fx, fy),
                    tf.s(3.0),
                    tf.stroke(0.8, Color32::from_rgb(175, 175, 175)),
                );
            }
        }
    }

    let in_names = ["A", "B", "C", "D"];
    for k in 0..4 {
        let sx = 37.0 + 50.0 * k as f32;
        let sy = 500.0;
        let x_true = PlaState::and_line_x(k * 2) as f32;
        let x_inv = PlaState::and_line_x(k * 2 + 1) as f32;

        let col_true = if pla.inputs[k] {
            active_wire
        } else {
            inactive_wire
        };
        painter.line_segment(
            [tf.pt(x_true, 455.0), tf.pt(x_true, sy)],
            tf.stroke(1.6, col_true),
        );
        painter.line_segment(
            [tf.pt(x_true, 478.0), tf.pt(x_inv, 478.0)],
            tf.stroke(1.6, col_true),
        );
        painter.line_segment(
            [tf.pt(x_inv, 478.0), tf.pt(x_inv, 455.0)],
            tf.stroke(
                1.6,
                if !pla.inputs[k] {
                    active_wire
                } else {
                    inactive_wire
                },
            ),
        );
        painter.circle_filled(tf.pt(x_inv, 462.0), tf.s(4.0), Color32::WHITE);
        painter.circle_stroke(
            tf.pt(x_inv, 462.0),
            tf.s(4.0),
            tf.stroke(1.2, Color32::BLACK),
        );

        let sw_rect = tf.rect_size(sx, sy, 18.0, 32.0);
        painter.rect_filled(sw_rect, tf.s(2.0), Color32::from_rgb(65, 68, 74));
        painter.rect_stroke(sw_rect, tf.s(2.0), tf.stroke(1.0, Color32::BLACK));
        let knob_y = if pla.inputs[k] { sy + 2.0 } else { sy + 16.0 };
        painter.rect_filled(
            tf.rect_size(sx + 2.0, knob_y, 14.0, 14.0),
            tf.s(1.5),
            if pla.inputs[k] {
                Color32::from_rgb(75, 195, 90)
            } else {
                Color32::from_rgb(175, 178, 182)
            },
        );
        painter.text(
            tf.pt(sx + 9.0, 544.0),
            Align2::CENTER_CENTER,
            format!("{} ({})", in_names[k], if pla.inputs[k] { 1 } else { 0 }),
            tf.font_prop(12.0),
            Color32::BLACK,
        );
    }
}

/// Draw a DIP TTL IC (`Componente::Dibuja`) with crisp silkscreen, corner pin numbers,
/// and optional duplicate instance tag (e.g. `#1`, `#2`).
pub fn draw_chip(
    painter: &Painter,
    tf: CanvasTransform,
    chip: &ChipInstance,
    duplicate_ordinal: Option<usize>,
) {
    let spec = chip.spec();
    let (w, h) = spec.package_size();
    let ctf = CanvasTransform::new(tf.pt(chip.x as f32, chip.y as f32), tf.zoom);
    let half = chip.num_pins / 2;

    let leg_col = Color32::from_rgb(198, 202, 206);
    let leg_stroke = ctf.stroke(1.0, Color32::from_rgb(90, 94, 98));
    for i in 0..half {
        let px = 3.0 + (i as f32) * 13.0;
        let top_leg = ctf.rect_size(px, -2.0, 6.0, 7.0);
        painter.rect_filled(top_leg, ctf.s(0.5), leg_col);
        painter.rect_stroke(top_leg, ctf.s(0.5), leg_stroke);
        let bot_leg = ctf.rect_size(px, h as f32 - 5.0, 6.0, 7.0);
        painter.rect_filled(bot_leg, ctf.s(0.5), leg_col);
        painter.rect_stroke(bot_leg, ctf.s(0.5), leg_stroke);

        let top_pin = chip.num_pins - i;
        let bot_pin = 1 + i;
        if spec.pin_type(top_pin) == PortType::Vcc {
            painter.circle_filled(
                ctf.pt(px + 3.0, 7.5),
                ctf.s(1.6),
                Color32::from_rgb(220, 65, 65),
            );
        }
        if spec.pin_type(bot_pin) == PortType::Gnd {
            painter.circle_filled(
                ctf.pt(px + 3.0, h as f32 - 7.5),
                ctf.s(1.6),
                Color32::from_rgb(135, 140, 148),
            );
        }
    }

    // DIP package body
    let body = ctf.rect_size(0.0, 5.0, w as f32, h as f32 - 10.0);
    painter.rect_filled(
        body,
        Rounding::same(ctf.s(2.0)),
        Color32::from_rgb(38, 40, 44),
    );
    painter.rect_stroke(
        body,
        Rounding::same(ctf.s(2.0)),
        ctf.stroke(1.0, Color32::from_rgb(18, 18, 20)),
    );

    // Pin-1 orientation notch
    let notch_center = ctf.pt(1.0, h as f32 * 0.5);
    painter.circle_filled(notch_center, ctf.s(5.5), Color32::from_rgb(68, 70, 74));
    painter.circle_stroke(
        notch_center,
        ctf.s(5.5),
        ctf.stroke(1.0, Color32::from_rgb(24, 24, 28)),
    );
    // Pin-1 dot
    painter.circle_filled(
        ctf.pt(8.0, h as f32 - 10.0),
        ctf.s(2.0),
        Color32::from_rgb(175, 178, 182),
    );

    // Brighter corner pin numbers (1, N/2, N/2+1, N) for quick visual orientation
    let pin_font = ctf.font_mono(7.8);
    let pin_col = Color32::from_rgb(168, 173, 182);
    painter.text(
        ctf.pt(15.0, h as f32 - 10.5),
        Align2::LEFT_CENTER,
        "1",
        pin_font.clone(),
        pin_col,
    );
    painter.text(
        ctf.pt(w as f32 - 4.0, h as f32 - 10.5),
        Align2::RIGHT_CENTER,
        half.to_string(),
        pin_font.clone(),
        pin_col,
    );
    painter.text(
        ctf.pt(w as f32 - 4.0, 10.5),
        Align2::RIGHT_CENTER,
        (half + 1).to_string(),
        pin_font.clone(),
        pin_col,
    );
    painter.text(
        ctf.pt(8.0, 10.5),
        Align2::LEFT_CENTER,
        chip.num_pins.to_string(),
        pin_font,
        pin_col,
    );

    // Bright readable silkscreen text + optional duplicate ordinal badge (#1, #2)
    if chip.has_label {
        let label = match duplicate_ordinal {
            Some(n) => format!("{} #{n}", spec.silkscreen()),
            None => spec.silkscreen(),
        };
        painter.text(
            ctf.pt(20.0, 15.5),
            Align2::LEFT_TOP,
            label,
            ctf.font_mono(11.5),
            Color32::from_rgb(200, 204, 210),
        );
    }
}

/// Draw an orthogonal chamfered wire (`Cable::Dibuja`).
pub fn draw_cable(painter: &Painter, tf: CanvasTransform, cable: &Cable) {
    let pts: Vec<Pos2> = cable
        .chamfered_points()
        .into_iter()
        .map(|(x, y)| tf.pt(x, y))
        .collect();
    if pts.len() < 2 {
        return;
    }
    let outer_w = (cable.width.max(3) as f32) * tf.zoom;
    let inner_w = ((cable.width.max(3) as f32 - 2.0).max(1.5)) * tf.zoom;
    let color = cable.color.to_color32();

    // Give black & very dark wires a subtle light-gray outer outline so they stay visible
    // when crossing dark terminal holes or other black wires.
    let (r, g, b) = (color.r(), color.g(), color.b());
    let luma = 0.299 * (r as f32) + 0.587 * (g as f32) + 0.114 * (b as f32);
    let is_very_dark = luma < 50.0 && r.max(g).max(b) < 110;
    let outer_col = if is_very_dark {
        Color32::from_rgb(152, 158, 166)
    } else {
        Color32::BLACK
    };

    for seg in pts.windows(2) {
        painter.line_segment([seg[0], seg[1]], Stroke::new(outer_w, outer_col));
    }
    for seg in pts.windows(2) {
        painter.line_segment([seg[0], seg[1]], Stroke::new(inner_w, color));
    }
    if let (Some(&first), Some(&last)) = (pts.first(), pts.last()) {
        // Metallic ferrule ring around every wire termination for crisp contrast against dark holes
        let ferrule_ring = Color32::from_rgb(224, 228, 232);
        for endpoint in [first, last] {
            painter.circle_filled(endpoint, outer_w * 0.5, outer_col);
            painter.circle_filled(endpoint, inner_w * 0.5, color);
            painter.circle_stroke(endpoint, outer_w * 0.5, tf.stroke(1.1, ferrule_ring));
        }
    }
}

/// Highlight an editable interior wire segment (`seg_idx` in 1..=3) on hover.
pub fn draw_wire_segment_highlight(
    painter: &Painter,
    tf: CanvasTransform,
    cable: &Cable,
    seg_idx: usize,
) {
    if !(1..=3).contains(&seg_idx) {
        return;
    }
    let a = tf.pt(cable.v[seg_idx].0 as f32, cable.v[seg_idx].1 as f32);
    let b = tf.pt(cable.v[seg_idx + 1].0 as f32, cable.v[seg_idx + 1].1 as f32);
    painter.line_segment(
        [a, b],
        Stroke::new(tf.s(9.5), Color32::from_rgba_unmultiplied(0, 215, 255, 130)),
    );
}

/// Highlight all holes on `board` sharing `net_id` (called per-board so foreground boards naturally occlude background highlights).
pub fn draw_board_net_highlight(
    painter: &Painter,
    tf: CanvasTransform,
    board: &Board,
    net_id: i32,
) {
    if !board.visible {
        return;
    }
    let btf = CanvasTransform::new(tf.pt(board.x as f32, board.y as f32), tf.zoom);
    for p in &board.ports {
        if p.net_id != net_id {
            continue;
        }
        let glow_col = match (p.net_type, p.state) {
            (PortType::Vcc, _) => Color32::from_rgba_unmultiplied(255, 70, 70, 210),
            (PortType::Gnd, _) => Color32::from_rgba_unmultiplied(80, 175, 255, 210),
            (_, LogicState::High) => Color32::from_rgba_unmultiplied(60, 235, 110, 220),
            (_, LogicState::Low) => Color32::from_rgba_unmultiplied(255, 195, 45, 220),
            (_, LogicState::HighZ) => Color32::from_rgba_unmultiplied(90, 210, 255, 200),
        };
        let r = btf
            .rect_mm(
                p.hitbox.x1 as f32,
                p.hitbox.y1 as f32,
                p.hitbox.x2 as f32 + 1.0,
                p.hitbox.y2 as f32 + 1.0,
            )
            .expand(tf.s(1.5));
        painter.rect_stroke(r, tf.s(2.0), Stroke::new(tf.s(2.0).max(1.5), glow_col));
    }
}

/// Subtle glow on a hovered board drag notch so users can grab boards effortlessly.
pub fn draw_board_drag_handle_highlight(painter: &Painter, tf: CanvasTransform, board: &Board) {
    if !board.visible {
        return;
    }
    let btf = CanvasTransform::new(tf.pt(board.x as f32, board.y as f32), tf.zoom);
    let rects: &[(f32, f32, f32, f32)] = match board.kind {
        BoardKind::Protoboard => &[(2.0, 132.0, 12.0, 143.0), (864.0, 132.0, 874.0, 143.0)],
        BoardKind::Interruptores | BoardKind::Pulsadores | BoardKind::Temporizadores => {
            &[(0.0, 33.0, 6.0, 47.0), (199.0, 33.0, 206.0, 47.0)]
        }
        BoardKind::Leds => &[(98.0, 0.0, 111.0, 6.0)],
        BoardKind::FuenteDC => &[(1.0, 52.0, 9.0, 68.0)],
        BoardKind::SieteSegmentos => &[(232.0, 0.0, 246.0, 6.0)],
        BoardKind::Pla => &[(0.0, 0.0, 15.0, 15.0)],
    };
    let glow = Color32::from_rgb(56, 189, 248);
    for &(x1, y1, x2, y2) in rects {
        let r = btf.rect_mm(x1, y1, x2, y2).expand(tf.s(1.2));
        painter.rect_filled(
            r,
            tf.s(2.5),
            Color32::from_rgba_unmultiplied(56, 189, 248, 85),
        );
        painter.rect_stroke(r, tf.s(2.5), Stroke::new(tf.s(1.6).max(1.2), glow));
    }
}
