use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::chips::ChipInstance;
use crate::debug_log;
use crate::model::board::{Board, BoardKind};
use crate::model::wire::Cable;
use crate::model::ColorRef;
use crate::sim::Workspace;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    IoError,
    WrongVersion,
    ParseError,
}

/// Serialize a `Workspace` into exact Version `0.9.7` plain ASCII `.txt` format (`CLONE_SPEC.md` §7.1).
pub fn serialize_workspace(ws: &Workspace) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Version 0.9.7");

    // 1. Boards section
    let _ = writeln!(out, "{}", ws.boards.len());
    for b in &ws.boards {
        let _ = writeln!(
            out,
            " {} {} {} {} {} {} {}",
            b.kind.type_id(),
            b.x,
            b.y,
            b.width,
            b.height,
            b.nodo_base,
            b.id
        );
    }

    // 2. Timer visibility
    let timer_vis = if ws.timer_visible() { 1 } else { 0 };
    let _ = writeln!(out, " {}", timer_vis);

    // 3. Wires section (preserves literal `0 <board_id_A> 0 <board_id_B>` format quirk)
    let _ = writeln!(out, "{}", ws.wires.len());
    for w in &ws.wires {
        let _ = writeln!(
            out,
            " {} {} {} {} {} {} {} {} {} {} {} {} {} {} 0 {} 0 {}",
            w.color.0,
            w.width,
            w.v[0].0,
            w.v[0].1,
            w.v[1].0,
            w.v[1].1,
            w.v[2].0,
            w.v[2].1,
            w.v[3].0,
            w.v[3].1,
            w.v[4].0,
            w.v[4].1,
            w.v[5].0,
            w.v[5].1,
            w.board_id_a,
            w.board_id_b
        );
    }

    // 4. Chips section (10 tokens per chip)
    let _ = writeln!(out, "{}", ws.chips.len());
    for c in &ws.chips {
        let has_label = if c.has_label { 1 } else { 0 };
        let _ = writeln!(
            out,
            " {} {} {} {} {} {} {} {} {} {}",
            c.menu_id,
            has_label,
            c.num_pins,
            c.x,
            c.y,
            c.pin_offset_x,
            c.pin_offset_y,
            c.cell_center_x,
            c.cell_center_y,
            c.protoboard_id
        );
    }

    out
}

/// Save workspace to path.
pub fn save_to_file(ws: &Workspace, path: &Path) -> std::io::Result<()> {
    let text = serialize_workspace(ws);
    fs::write(path, text)
}

/// Load workspace from path.
pub fn load_from_file(path: &Path) -> Result<Workspace, LoadError> {
    let text = fs::read_to_string(path).map_err(|_| LoadError::IoError)?;
    parse_workspace(&text)
}

/// Parse a Version `0.9.7` `.txt` circuit file into a `Workspace` (`CLONE_SPEC.md` §7.1).
pub fn parse_workspace(content: &str) -> Result<Workspace, LoadError> {
    let mut tokens = content.split_whitespace();

    // Header: two tokens; tok1 ignored, tok2 must equal "0.9.7"
    let _tok1 = tokens.next().ok_or(LoadError::WrongVersion)?;
    let tok2 = tokens.next().ok_or(LoadError::WrongVersion)?;
    if tok2 != "0.9.7" {
        return Err(LoadError::WrongVersion);
    }

    let next_i32 = |it: &mut std::str::SplitWhitespace<'_>| -> Result<i32, LoadError> {
        it.next()
            .ok_or(LoadError::ParseError)?
            .parse::<i32>()
            .map_err(|_| LoadError::ParseError)
    };
    let next_u32 = |it: &mut std::str::SplitWhitespace<'_>| -> Result<u32, LoadError> {
        it.next()
            .ok_or(LoadError::ParseError)?
            .parse::<u32>()
            .map_err(|_| LoadError::ParseError)
    };
    let next_usize = |it: &mut std::str::SplitWhitespace<'_>| -> Result<usize, LoadError> {
        it.next()
            .ok_or(LoadError::ParseError)?
            .parse::<usize>()
            .map_err(|_| LoadError::ParseError)
    };

    let board_count = next_usize(&mut tokens)?;
    let mut boards = Vec::with_capacity(board_count);
    let mut max_board_id = -1;
    let mut max_nodo_end = 0;

    for _ in 0..board_count {
        let type_id = next_i32(&mut tokens)?;
        let x = next_i32(&mut tokens)?;
        let y = next_i32(&mut tokens)?;
        let width = next_i32(&mut tokens)?;
        let height = next_i32(&mut tokens)?;
        let nodo_base = next_i32(&mut tokens)?;
        let board_id = next_i32(&mut tokens)?;

        if let Some(kind) = BoardKind::from_type_id(type_id) {
            let mut board = Board::new(board_id, kind, x, y, nodo_base);
            if width > 0 && height > 0 {
                board.width = width;
                board.height = height;
            }
            max_board_id = max_board_id.max(board_id);
            max_nodo_end = max_nodo_end.max(nodo_base + kind.net_count());
            boards.push(board);
        }
    }

    // Timer visibility
    let timer_vis = next_i32(&mut tokens)?;
    if let Some(timer) = boards
        .iter_mut()
        .find(|b| b.kind == BoardKind::Temporizadores)
    {
        timer.visible = timer_vis != 0;
    }

    // Wires
    let wire_count = next_usize(&mut tokens)?;
    let mut wires = Vec::with_capacity(wire_count);
    for _ in 0..wire_count {
        let color = ColorRef(next_u32(&mut tokens)?);
        let width = next_i32(&mut tokens)?;
        let mut v = [(0i32, 0i32); 6];
        for pt in &mut v {
            pt.0 = next_i32(&mut tokens)?;
            pt.1 = next_i32(&mut tokens)?;
        }
        // Format quirk: read board_id_A twice (discarding first 0), board_id_B twice (discarding first 0)
        let _discard_a = next_i32(&mut tokens)?;
        let board_id_a = next_i32(&mut tokens)?;
        let _discard_b = next_i32(&mut tokens)?;
        let board_id_b = next_i32(&mut tokens)?;

        let mut cable = Cable::from_serialized(color, width, v, board_id_a, board_id_b);
        cable.port_idx_a = resolve_port_near(&boards, board_id_a, v[0].0, v[0].1);
        cable.port_idx_b = resolve_port_near(&boards, board_id_b, v[5].0, v[5].1);
        if cable.port_idx_a.is_none() || cable.port_idx_b.is_none() {
            debug_log::log_line(
                "LOAD",
                &format!(
                    "Unresolved wire endpoint: A=({}: {},{})->{:?}, B=({}: {},{})->{:?}",
                    board_id_a,
                    v[0].0,
                    v[0].1,
                    cable.port_idx_a,
                    board_id_b,
                    v[5].0,
                    v[5].1,
                    cable.port_idx_b
                ),
            );
        }
        wires.push(cable);
    }

    // Chips
    let chip_count = next_usize(&mut tokens)?;
    let mut chips = Vec::with_capacity(chip_count);
    for _ in 0..chip_count {
        let menu_id = next_i32(&mut tokens)?;
        let has_label = next_i32(&mut tokens)? != 0;
        let _num_pins = next_usize(&mut tokens)?;
        let x = next_i32(&mut tokens)?;
        let y = next_i32(&mut tokens)?;
        let pin_offset_x = next_i32(&mut tokens)?;
        let pin_offset_y = next_i32(&mut tokens)?;
        let cell_center_x = next_i32(&mut tokens)?;
        let cell_center_y = next_i32(&mut tokens)?;
        let protoboard_id = next_i32(&mut tokens)?;

        if let Some(mut chip) = ChipInstance::new(menu_id) {
            chip.has_label = has_label;
            chip.x = x;
            chip.y = y;
            chip.pin_offset_x = pin_offset_x;
            chip.pin_offset_y = pin_offset_y;
            chip.cell_center_x = cell_center_x;
            chip.cell_center_y = cell_center_y;
            chip.protoboard_id = protoboard_id;

            if protoboard_id != -1 {
                if let Some(proto) = boards
                    .iter()
                    .find(|b| b.id == protoboard_id && b.kind == BoardKind::Protoboard)
                {
                    let pin1_target_x = x + 6 - proto.x;
                    let col_f = ((pin1_target_x - 27) as f32 / 13.0).round();
                    let max_col = (64 - chip.num_pins / 2) as i32;
                    chip.mounted_col = Some((col_f as i32).clamp(0, max_col) as usize);
                }
            }
            chips.push(chip);
        }
    }

    let mut ws = Workspace {
        boards,
        wires,
        chips,
        power_on: false,
        active_wire_color: ColorRef::DEFAULT_BLUE,
        next_board_id: (max_board_id + 1).max(2),
        next_nodo_base: max_nodo_end.max(8),
    };
    ws.rebuild_netlist();
    ws.run_simulation();
    Ok(ws)
}

fn resolve_port_near(boards: &[Board], board_id: i32, cx: i32, cy: i32) -> Option<usize> {
    let board = boards.iter().find(|b| b.id == board_id)?;
    if let Some(idx) = board.port_at(cx, cy) {
        return Some(idx);
    }
    // Nearest port fallback within 6px (less than half of 13px hole pitch, prevents cross-row aliasing)
    let mut best: Option<(usize, i32)> = None;
    for (idx, p) in board.ports.iter().enumerate() {
        let px = board.x + p.cx;
        let py = board.y + p.cy;
        let d2 = (px - cx) * (px - cx) + (py - cy) * (py - cy);
        if d2 <= 36 && best.is_none_or(|(_, bd2)| d2 < bd2) {
            best = Some((idx, d2));
        }
    }
    best.map(|(i, _)| i)
}
