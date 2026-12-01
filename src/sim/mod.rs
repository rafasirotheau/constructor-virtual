use std::collections::HashMap;

use crate::chips::ChipInstance;
use crate::debug_log;
use crate::model::board::{Board, BoardKind};
use crate::model::wire::Cable;
use crate::model::{ColorRef, LogicState, PortRef, PortType};

pub const CANVAS_WIDTH: i32 = 2000;
pub const CANVAS_HEIGHT: i32 = 1500;

/// Why a wire connection between two ports was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectRejectReason {
    MissingPort,
    PortOccupied,
    SameNet,
    DriverContention(PortType, PortType),
}

/// Why a chip insertion over a protoboard channel was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipMountRejectReason {
    OutsideProtoboard,
    PortOccupied,
    DriverConflict,
}

/// Simulation workspace holding all boards, wires, chips, and electrical state.
#[derive(Debug, Clone)]
pub struct Workspace {
    pub boards: Vec<Board>,
    pub wires: Vec<Cable>,
    pub chips: Vec<ChipInstance>,
    pub power_on: bool,
    pub active_wire_color: ColorRef,
    pub next_board_id: i32,
    pub next_nodo_base: i32,
}

impl Default for Workspace {
    fn default() -> Self {
        let mut ws = Self {
            boards: Vec::new(),
            wires: Vec::new(),
            chips: Vec::new(),
            power_on: false,
            active_wire_color: ColorRef::DEFAULT_BLUE,
            next_board_id: 0,
            next_nodo_base: 0,
        };
        ws.initialize_default();
        ws
    }
}

impl Workspace {
    /// Clear workspace (`LimpiaMesa`) and re-initialize default DC supply + hidden timer (`InicializaMesa`).
    pub fn initialize_default(&mut self) {
        self.boards.clear();
        self.wires.clear();
        self.chips.clear();
        self.power_on = false;

        // Board 0: DC Power Supply at (10, 175), ID 0, NodoBase 0
        let dc = Board::new(0, BoardKind::FuenteDC, 10, 175, 0);
        // Board 1: Hidden Timer at (80, 400), ID 1, NodoBase 2
        let mut timer = Board::new(1, BoardKind::Temporizadores, 80, 400, 2);
        timer.visible = false;

        self.boards.push(dc);
        self.boards.push(timer);
        self.next_board_id = 2;
        self.next_nodo_base = 8; // 2 + 6
        self.rebuild_netlist();
        self.run_simulation();
    }

    pub fn board_index_by_id(&self, board_id: i32) -> Option<usize> {
        self.boards.iter().position(|b| b.id == board_id)
    }

    pub fn board_by_id(&self, board_id: i32) -> Option<&Board> {
        self.boards.iter().find(|b| b.id == board_id)
    }

    pub fn board_by_id_mut(&mut self, board_id: i32) -> Option<&mut Board> {
        self.boards.iter_mut().find(|b| b.id == board_id)
    }

    pub fn timer_visible(&self) -> bool {
        self.boards
            .get(1)
            .map(|b| b.kind == BoardKind::Temporizadores && b.visible)
            .unwrap_or(false)
    }

    /// Find spawn coordinates starting at `(100, 100)` stepping by `(+10, +10)` while occupied (`EncuentraUbicacion`).
    pub fn find_spawn_location(&self) -> (i32, i32) {
        let mut x = 100;
        let mut y = 100;
        loop {
            let clash = self
                .boards
                .iter()
                .any(|b| b.visible && b.x == x && b.y == y);
            if !clash {
                return (x, y);
            }
            x += 10;
            y += 10;
        }
    }

    /// Add a user-requested board from menu `Tableros` / `Tutoriales`.
    pub fn add_board(&mut self, kind: BoardKind) -> i32 {
        if kind == BoardKind::Temporizadores {
            if let Some(timer) = self.boards.get_mut(1) {
                timer.visible = true;
                timer.x = 100;
                timer.y = 400;
                return timer.id;
            }
        }
        let (x, y) = if kind == BoardKind::Pla {
            (0, 0)
        } else {
            self.find_spawn_location()
        };
        let id = self.next_board_id;
        let nodo_base = self.next_nodo_base;
        self.next_board_id += 1;
        self.next_nodo_base += kind.net_count();
        self.boards.push(Board::new(id, kind, x, y, nodo_base));
        self.rebuild_netlist();
        id
    }

    /// Spawn a new unmounted TTL chip at holding area `(20, 40)`.
    pub fn add_chip(&mut self, menu_id: i32) -> Option<usize> {
        let chip = ChipInstance::new(menu_id)?;
        self.chips.push(chip);
        Some(self.chips.len() - 1)
    }

    /// Toggle master DC power switch (board 0). Returns `true` if simulation hit 1000-iteration limit.
    pub fn toggle_power(&mut self) -> bool {
        self.power_on = !self.power_on;
        if let Some(dc) = self.boards.get_mut(0) {
            dc.power_on = self.power_on;
        }
        if self.power_on {
            // Reset all chips via EstadoInicial() on 0 -> 1 transition
            for chip in &mut self.chips {
                chip.reset_power_on();
            }
        }
        self.run_simulation()
    }

    /// Advance timer board on 47ms tick when powered and visible.
    /// Returns `Some(oscillation_hit)` if simulation ran, `None` if timer is inactive.
    pub fn tick_timer(&mut self) -> Option<bool> {
        if !self.power_on || !self.timer_visible() {
            return None;
        }
        if let Some(timer) = self.boards.get_mut(1) {
            if timer.is_powered() {
                timer.step_timer();
                return Some(self.run_simulation());
            }
        }
        None
    }

    /// Returns the index of the topmost (front-most) visible board containing `(cx, cy)`.
    pub fn topmost_board_idx_at(&self, cx: i32, cy: i32) -> Option<usize> {
        self.boards
            .iter()
            .enumerate()
            .rev()
            .find(|(_, b)| b.contains_point(cx, cy))
            .map(|(idx, _)| idx)
    }

    /// Returns the topmost (front-most) visible board containing `(cx, cy)`.
    pub fn topmost_board_at(&self, cx: i32, cy: i32) -> Option<&Board> {
        self.topmost_board_idx_at(cx, cy)
            .map(|idx| &self.boards[idx])
    }

    /// Hit-test a port on the topmost visible board covering `(cx, cy)`.
    /// Foreground boards occlude ports on any board underneath them.
    pub fn port_at(&self, cx: i32, cy: i32) -> Option<PortRef> {
        let board = self.topmost_board_at(cx, cy)?;
        board.port_at(cx, cy).map(|port_idx| PortRef {
            board_id: board.id,
            port_idx,
        })
    }

    /// Short-circuit & bus-contention validation (`PuedeConectarPuertos`) with diagnostic reason.
    pub fn check_connect_ports(&self, a: PortRef, b: PortRef) -> Result<(), ConnectRejectReason> {
        let Some(ba) = self.board_by_id(a.board_id) else {
            return Err(ConnectRejectReason::MissingPort);
        };
        let Some(bb) = self.board_by_id(b.board_id) else {
            return Err(ConnectRejectReason::MissingPort);
        };
        let Some(pa) = ba.ports.get(a.port_idx) else {
            return Err(ConnectRejectReason::MissingPort);
        };
        let Some(pb) = bb.ports.get(b.port_idx) else {
            return Err(ConnectRejectReason::MissingPort);
        };
        if pa.occupied || pb.occupied {
            debug_log::log_line(
                "WIRE",
                &format!(
                    "Rejected connect ({}:{} occ={}) <-> ({}:{} occ={}): port occupied",
                    a.board_id, a.port_idx, pa.occupied, b.board_id, b.port_idx, pb.occupied
                ),
            );
            return Err(ConnectRejectReason::PortOccupied);
        }
        if pa.net_id == pb.net_id {
            debug_log::log_line(
                "WIRE",
                &format!(
                    "Rejected connect ({}:{}) <-> ({}:{}): already same net {}",
                    a.board_id, a.port_idx, b.board_id, b.port_idx, pa.net_id
                ),
            );
            return Err(ConnectRejectReason::SameNet);
        }
        if pa.net_type.is_driver() && pb.net_type.is_driver() {
            debug_log::log_line(
                "WIRE",
                &format!(
                    "Rejected connect ({}:{} net={} type={:?}) <-> ({}:{} net={} type={:?}): driver contention",
                    a.board_id, a.port_idx, pa.net_id, pa.net_type,
                    b.board_id, b.port_idx, pb.net_id, pb.net_type
                ),
            );
            return Err(ConnectRejectReason::DriverContention(
                pa.net_type,
                pb.net_type,
            ));
        }
        Ok(())
    }

    pub fn can_connect_ports(&self, a: PortRef, b: PortRef) -> bool {
        self.check_connect_ports(a, b).is_ok()
    }

    /// Commit a new wire connecting `a` and `b` if valid, returning detailed rejection reason on failure.
    pub fn connect_wire_checked(
        &mut self,
        mut cable: Cable,
        b: PortRef,
    ) -> Result<(), ConnectRejectReason> {
        let Some(port_idx_a) = cable.port_idx_a else {
            return Err(ConnectRejectReason::MissingPort);
        };
        let a = PortRef {
            board_id: cable.board_id_a,
            port_idx: port_idx_a,
        };
        self.check_connect_ports(a, b)?;
        let end_center = self
            .board_by_id(b.board_id)
            .unwrap()
            .port_center(b.port_idx);
        cable.update_creation(end_center);
        cable.board_id_b = b.board_id;
        cable.port_idx_b = Some(b.port_idx);
        self.wires.push(cable);
        self.rebuild_netlist();
        self.run_simulation();
        Ok(())
    }

    /// Commit a new wire connecting `a` and `b` if valid.
    pub fn connect_wire(&mut self, cable: Cable, b: PortRef) -> bool {
        self.connect_wire_checked(cable, b).is_ok()
    }

    /// Delete wire at `wire_idx` and cleanly rebuild netlist (`DesconectaPuertos`).
    pub fn remove_wire(&mut self, wire_idx: usize) {
        if wire_idx < self.wires.len() {
            self.wires.remove(wire_idx);
            self.rebuild_netlist();
            self.run_simulation();
        }
    }

    /// Compute the protoboard port indices for each 1-indexed pin of a chip mounted at column `col`.
    /// Bottom row (pins 1..=N/2): lower vertical strip row 0 (`F`), columns `col..col+N/2`.
    /// Top row (pins N down to N/2+1): upper vertical strip row 4 (`E`), columns `col..col+N/2`.
    pub fn chip_pin_port_indices(num_pins: usize, col: usize) -> Vec<(usize, usize)> {
        let half = num_pins / 2;
        let mut out = Vec::with_capacity(num_pins);
        for i in 0..half {
            // Pin 1 + i -> lower row 0 (F), col + i
            out.push((1 + i, Board::protoboard_lower_port(col + i, 0)));
            // Pin N - i -> upper row 4 (E), col + i
            out.push((num_pins - i, Board::protoboard_upper_port(col + i, 4)));
        }
        out
    }

    /// Compute snapped top-left canvas `(x, y)` of a chip mounted on `proto` at `col`.
    /// Matches original 0.9.7 binary geometry: `x = proto.x + pin1.cx - 6`, `y = proto.y + pinN.cy` (= 118).
    pub fn snapped_chip_pos(proto: &Board, num_pins: usize, col: usize) -> (i32, i32) {
        let _ = num_pins;
        let pin1_port = &proto.ports[Board::protoboard_lower_port(col, 0)];
        let pin_n_port = &proto.ports[Board::protoboard_upper_port(col, 4)];
        let x = proto.x + pin1_port.cx - 6;
        let y = proto.y + pin_n_port.cy;
        (x, y)
    }

    /// Check if `chip` can be inserted onto `proto` at starting column `col` (`PuedeInsertarComponente`).
    pub fn check_insert_chip(
        &self,
        chip: &ChipInstance,
        proto: &Board,
        col: usize,
    ) -> Result<(), ChipMountRejectReason> {
        if proto.kind != BoardKind::Protoboard || !proto.visible {
            return Err(ChipMountRejectReason::OutsideProtoboard);
        }
        let half = chip.num_pins / 2;
        if col + half > 64 {
            return Err(ChipMountRejectReason::OutsideProtoboard);
        }
        let spec = chip.spec();
        let mut output_nets = Vec::new();
        for (pin, port_idx) in Self::chip_pin_port_indices(chip.num_pins, col) {
            let port = &proto.ports[port_idx];
            if port.occupied {
                return Err(ChipMountRejectReason::PortOccupied);
            }
            let ptype = spec.pin_type(pin);
            if ptype == PortType::Output {
                if port.net_type.is_driver() {
                    return Err(ChipMountRejectReason::DriverConflict);
                }
                if output_nets.contains(&port.net_id) {
                    return Err(ChipMountRejectReason::DriverConflict);
                }
                output_nets.push(port.net_id);
            }
        }
        Ok(())
    }

    pub fn can_insert_chip(&self, chip: &ChipInstance, proto: &Board, col: usize) -> bool {
        self.check_insert_chip(chip, proto, col).is_ok()
    }

    /// Attempt to snap and mount chip `chip_idx` at its current `(x, y)` onto any Protoboard.
    /// Returns `Ok(())` on mount, or `Err(reason)` after returning the chip to `(20, 40)`.
    pub fn try_mount_chip_checked(&mut self, chip_idx: usize) -> Result<(), ChipMountRejectReason> {
        let chip = self.chips[chip_idx].clone();
        let (w, h) = chip.package_size();
        let center_x = chip.x + w / 2;
        let center_y = chip.y + h / 2;

        let mut target: Option<(i32, usize, (i32, i32))> = None;
        let mut last_reason = ChipMountRejectReason::OutsideProtoboard;

        for board in self.boards.iter().rev() {
            if board.kind != BoardKind::Protoboard || !board.visible {
                continue;
            }
            let lx = center_x - board.x;
            let ly = center_y - board.y;
            if lx < 0 || lx > board.width || !(85..=185).contains(&ly) {
                continue;
            }
            let pin1_target_x = chip.x + 6 - board.x;
            let col_f = ((pin1_target_x - 27) as f32 / 13.0).round();
            let half = chip.num_pins / 2;
            let max_col = (64 - half) as i32;
            let col_i = (col_f as i32).clamp(0, max_col);
            let col = col_i as usize;

            match self.check_insert_chip(&chip, board, col) {
                Ok(()) => {
                    let snapped = Self::snapped_chip_pos(board, chip.num_pins, col);
                    target = Some((board.id, col, snapped));
                    break;
                }
                Err(r) => {
                    last_reason = r;
                }
            }
        }

        if let Some((proto_id, col, (sx, sy))) = target {
            let c = &mut self.chips[chip_idx];
            c.protoboard_id = proto_id;
            c.mounted_col = Some(col);
            c.x = sx;
            c.y = sy;
            self.rebuild_netlist();
            self.run_simulation();
            Ok(())
        } else {
            let c = &mut self.chips[chip_idx];
            c.protoboard_id = -1;
            c.mounted_col = None;
            c.x = 20;
            c.y = 40;
            self.rebuild_netlist();
            self.run_simulation();
            Err(last_reason)
        }
    }

    pub fn try_mount_chip_at_current_pos(&mut self, chip_idx: usize) -> bool {
        self.try_mount_chip_checked(chip_idx).is_ok()
    }

    /// Inspect whether a mounted chip has a pin on the same protoboard vertical strip as `pref`.
    /// Returns `(chip_index, pin_1based, pin_type)` if found.
    pub fn chip_pin_on_proto_strip(&self, pref: PortRef) -> Option<(usize, usize, PortType)> {
        let board = self.board_by_id(pref.board_id)?;
        if board.kind != BoardKind::Protoboard || pref.port_idx >= 640 {
            return None;
        }
        let is_lower = pref.port_idx >= 320;
        let col = if is_lower {
            (pref.port_idx - 320) / 5
        } else {
            pref.port_idx / 5
        };
        for (chip_idx, chip) in self.chips.iter().enumerate() {
            if chip.protoboard_id != pref.board_id {
                continue;
            }
            let Some(start_col) = chip.mounted_col else {
                continue;
            };
            let half = chip.num_pins / 2;
            if col >= start_col && col < start_col + half {
                let offset = col - start_col;
                let pin = if is_lower {
                    1 + offset
                } else {
                    chip.num_pins - offset
                };
                return Some((chip_idx, pin, chip.spec().pin_type(pin)));
            }
        }
        None
    }

    /// Returns whether a mounted chip currently satisfies its Vcc/GND power rails.
    pub fn is_chip_powered(&self, chip_idx: usize) -> bool {
        if !self.power_on {
            return false;
        }
        let Some(chip) = self.chips.get(chip_idx) else {
            return false;
        };
        let Some(col) = chip.mounted_col else {
            return false;
        };
        let Some(proto) = self.board_by_id(chip.protoboard_id) else {
            return false;
        };
        let spec = chip.spec();
        for (pin, port_idx) in Self::chip_pin_port_indices(chip.num_pins, col) {
            let port = &proto.ports[port_idx];
            match spec.pin_type(pin) {
                PortType::Vcc => {
                    if !(port.net_type == PortType::Vcc && port.state == LogicState::High) {
                        return false;
                    }
                }
                PortType::Gnd
                    if !(port.net_type == PortType::Gnd && port.state == LogicState::Low) =>
                {
                    return false;
                }
                _ => {}
            }
        }
        true
    }

    /// Unmount chip `chip_idx` from its protoboard (called when starting to drag or deleting a chip).
    pub fn unmount_chip(&mut self, chip_idx: usize) {
        if let Some(c) = self.chips.get_mut(chip_idx) {
            if c.protoboard_id != -1 {
                c.protoboard_id = -1;
                c.mounted_col = None;
                self.rebuild_netlist();
                self.run_simulation();
            }
        }
    }

    /// Remove chip `chip_idx` completely.
    pub fn remove_chip(&mut self, chip_idx: usize) {
        if chip_idx < self.chips.len() {
            self.chips.remove(chip_idx);
            self.rebuild_netlist();
            self.run_simulation();
        }
    }

    /// Move board `board_id` by `(dx, dy)`, updating attached wire endpoints and mounted chips.
    pub fn move_board(&mut self, board_id: i32, dx: i32, dy: i32) {
        if dx == 0 && dy == 0 {
            return;
        }
        let Some(idx) = self.board_index_by_id(board_id) else {
            return;
        };
        let b = &mut self.boards[idx];
        let new_x = (b.x + dx).clamp(0, (CANVAS_WIDTH - b.width).max(0));
        let new_y = (b.y + dy).clamp(0, (CANVAS_HEIGHT - b.height).max(0));
        let actual_dx = new_x - b.x;
        let actual_dy = new_y - b.y;
        if actual_dx == 0 && actual_dy == 0 {
            return;
        }
        b.x = new_x;
        b.y = new_y;
        let is_proto = b.kind == BoardKind::Protoboard;

        for wire in &mut self.wires {
            wire.shift_for_board(board_id, actual_dx, actual_dy);
        }
        if is_proto {
            for chip in &mut self.chips {
                if chip.protoboard_id == board_id {
                    chip.x += actual_dx;
                    chip.y += actual_dy;
                }
            }
        }
    }

    /// Rebuild electrical netlist (`net_id`, `net_type`, `occupied`) cleanly from all boards, wires, and mounted chips.
    pub fn rebuild_netlist(&mut self) {
        // 1. Reset every board port to its base net_id and base_type, and unoccupied.
        for board in &mut self.boards {
            board.reset_nets_to_base();
            for p in &mut board.ports {
                p.occupied = false;
            }
        }

        // Union-Find over base net IDs
        let mut parent: HashMap<i32, i32> = HashMap::new();
        for board in &self.boards {
            for p in &board.ports {
                parent.entry(p.net_id).or_insert(p.net_id);
            }
        }

        fn find(parent: &mut HashMap<i32, i32>, x: i32) -> i32 {
            let p = *parent.get(&x).unwrap_or(&x);
            if p == x {
                x
            } else {
                let r = find(parent, p);
                parent.insert(x, r);
                r
            }
        }

        fn union(parent: &mut HashMap<i32, i32>, a: i32, b: i32) {
            let ra = find(parent, a);
            let rb = find(parent, b);
            if ra != rb {
                let (lo, hi) = if ra < rb { (ra, rb) } else { (rb, ra) };
                parent.insert(hi, lo);
            }
        }

        // 2. Apply all wires: mark endpoints occupied and union their nets.
        let wire_pairs: Vec<(i32, usize, i32, usize)> = self
            .wires
            .iter()
            .filter_map(|w| Some((w.board_id_a, w.port_idx_a?, w.board_id_b, w.port_idx_b?)))
            .collect();

        for (bid_a, pidx_a, bid_b, pidx_b) in wire_pairs {
            let net_a = self
                .board_by_id_mut(bid_a)
                .and_then(|b| b.ports.get_mut(pidx_a))
                .map(|p| {
                    p.occupied = true;
                    p.net_id
                });
            let net_b = self
                .board_by_id_mut(bid_b)
                .and_then(|b| b.ports.get_mut(pidx_b))
                .map(|p| {
                    p.occupied = true;
                    p.net_id
                });
            if let (Some(na), Some(nb)) = (net_a, net_b) {
                union(&mut parent, na, nb);
            }
        }

        // 3. Apply mounted chips: mark pin holes occupied and collect chip-driven 'S' nets.
        let mut chip_drivers: Vec<i32> = Vec::new();
        for chip in &self.chips {
            if chip.protoboard_id == -1 {
                continue;
            }
            let Some(col) = chip.mounted_col else {
                continue;
            };
            let spec = chip.spec();
            if let Some(proto) = self.boards.iter_mut().find(|b| b.id == chip.protoboard_id) {
                if proto.kind != BoardKind::Protoboard {
                    continue;
                }
                for (pin, port_idx) in Self::chip_pin_port_indices(chip.num_pins, col) {
                    if let Some(port) = proto.ports.get_mut(port_idx) {
                        port.occupied = true;
                        if spec.pin_type(pin) == PortType::Output {
                            chip_drivers.push(port.net_id);
                        }
                    }
                }
            }
        }

        // 4. Resolve final net_id and winning net_type per root net.
        let mut root_type: HashMap<i32, PortType> = HashMap::new();
        for board in &mut self.boards {
            for p in &mut board.ports {
                let root = find(&mut parent, p.net_id);
                p.net_id = root;
                let entry = root_type.entry(root).or_insert(PortType::Floating);
                *entry = merge_port_type(*entry, p.base_type);
            }
        }
        for net in chip_drivers {
            let root = find(&mut parent, net);
            let entry = root_type.entry(root).or_insert(PortType::Floating);
            *entry = merge_port_type(*entry, PortType::Output);
        }

        for board in &mut self.boards {
            for p in &mut board.ports {
                if let Some(&ty) = root_type.get(&p.net_id) {
                    p.net_type = ty;
                }
            }
        }
    }

    /// Run electrical simulation relaxation loop (`EjecutaFunciones`).
    /// Returns `true` iff the 1000-iteration oscillation limit was reached.
    pub fn run_simulation(&mut self) -> bool {
        // 1. Reset all port logic states to HighZ
        for board in &mut self.boards {
            for p in &mut board.ports {
                p.state = LogicState::HighZ;
            }
        }

        let mut net_states: HashMap<i32, LogicState> = HashMap::new();

        // 2. Transmit DC power supply (board 0)
        if let Some(dc) = self.boards.first() {
            if self.power_on {
                net_states.insert(dc.ports[0].net_id, LogicState::High); // Vcc
                net_states.insert(dc.ports[4].net_id, LogicState::Low); // GND
            }
        }
        self.apply_net_states(&net_states);

        // 3. Transmit input boards (Interruptores, Pulsadores, Temporizadores)
        for board in &self.boards {
            if !board.visible {
                continue;
            }
            match board.kind {
                BoardKind::Interruptores | BoardKind::Pulsadores => {
                    if self.power_on && board.is_powered() {
                        for i in 0..8 {
                            let net = board.ports[i * 3].net_id;
                            net_states.insert(net, LogicState::from_bool(board.switches[i]));
                        }
                    }
                }
                BoardKind::Temporizadores if self.power_on && board.is_powered() => {
                    for c in 0..4 {
                        let net = board.ports[c * 3].net_id;
                        net_states.insert(net, LogicState::from_bool(board.timer_outputs[c]));
                    }
                }
                _ => {}
            }
        }
        self.apply_net_states(&net_states);

        // 4. Iterative relaxation over mounted TTL chips (max 1000 iterations)
        const MAX_ITERATIONS: usize = 1000;
        for _iter in 0..MAX_ITERATIONS {
            let mut any_changed = false;
            let mut pending_updates: Vec<(i32, LogicState)> = Vec::new();

            for chip_idx in 0..self.chips.len() {
                let proto_id = self.chips[chip_idx].protoboard_id;
                let Some(col) = self.chips[chip_idx].mounted_col else {
                    continue;
                };
                if proto_id == -1 {
                    continue;
                }
                let Some(proto_idx) = self.board_index_by_id(proto_id) else {
                    continue;
                };
                if self.boards[proto_idx].kind != BoardKind::Protoboard {
                    continue;
                }

                let num_pins = self.chips[chip_idx].num_pins;
                let spec = self.chips[chip_idx].spec();
                let pin_map = Self::chip_pin_port_indices(num_pins, col);

                // Check Vcc ('V') and GND ('G') rail requirements
                let mut rails_ok = true;
                let mut pins_in = [true; 25];

                for &(pin, port_idx) in &pin_map {
                    let port = &self.boards[proto_idx].ports[port_idx];
                    match spec.pin_type(pin) {
                        PortType::Vcc => {
                            if !(port.net_type == PortType::Vcc && port.state == LogicState::High) {
                                rails_ok = false;
                            }
                        }
                        PortType::Gnd
                            if !(port.net_type == PortType::Gnd
                                && port.state == LogicState::Low) =>
                        {
                            rails_ok = false;
                        }
                        _ => {}
                    }
                    pins_in[pin] = port.state.as_ttl_bool();
                }

                let chip = &mut self.chips[chip_idx];
                chip.changed = false;

                if !rails_ok {
                    // Unpowered chip forces all 'S' outputs to '0'
                    for &(pin, port_idx) in &pin_map {
                        if spec.pin_type(pin) == PortType::Output {
                            let port = &self.boards[proto_idx].ports[port_idx];
                            if port.state != LogicState::Low || chip.pin_values[pin] {
                                chip.pin_values[pin] = false;
                                chip.changed = true;
                                any_changed = true;
                            }
                            pending_updates.push((port.net_id, LogicState::Low));
                        }
                    }
                } else {
                    chip.evaluate_logic(&mut pins_in);
                    for &(pin, port_idx) in &pin_map {
                        if spec.pin_type(pin) == PortType::Output {
                            let new_b = pins_in[pin];
                            let new_state = LogicState::from_bool(new_b);
                            let port = &self.boards[proto_idx].ports[port_idx];
                            if port.state != new_state {
                                chip.changed = true;
                                any_changed = true;
                            }
                            chip.pin_values[pin] = new_b;
                            pending_updates.push((port.net_id, new_state));
                        }
                    }
                }
            }

            // Transmit all chip outputs onto their nets
            for (net_id, state) in pending_updates {
                net_states.insert(net_id, state);
            }
            self.apply_net_states(&net_states);

            if !any_changed {
                return false;
            }
        }

        true
    }

    fn apply_net_states(&mut self, net_states: &HashMap<i32, LogicState>) {
        for board in &mut self.boards {
            for p in &mut board.ports {
                if let Some(&st) = net_states.get(&p.net_id) {
                    p.state = st;
                }
            }
        }
    }
}

fn merge_port_type(a: PortType, b: PortType) -> PortType {
    fn rank(t: PortType) -> u8 {
        match t {
            PortType::Vcc => 5,
            PortType::Gnd => 4,
            PortType::Output => 3,
            PortType::Input => 2,
            PortType::Floating => 1,
            PortType::NoConnect => 0,
        }
    }
    if rank(b) > rank(a) {
        b
    } else {
        a
    }
}
