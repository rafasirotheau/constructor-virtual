use crate::model::{IntRect, LogicState, Port, PortType};

/// Board type IDs matching `CLONE_SPEC.md` §5.2 & §7.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardKind {
    Protoboard = 0,
    Interruptores = 1,
    Pulsadores = 2,
    Leds = 3,
    FuenteDC = 4,
    Temporizadores = 5,
    SieteSegmentos = 6,
    Pla = 8,
}

impl BoardKind {
    pub fn from_type_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::Protoboard),
            1 => Some(Self::Interruptores),
            2 => Some(Self::Pulsadores),
            3 => Some(Self::Leds),
            4 => Some(Self::FuenteDC),
            5 => Some(Self::Temporizadores),
            6 => Some(Self::SieteSegmentos),
            8 => Some(Self::Pla),
            _ => None,
        }
    }

    pub fn type_id(self) -> i32 {
        self as i32
    }

    pub fn net_count(self) -> i32 {
        match self {
            Self::Protoboard => 132,
            Self::Interruptores => 10,
            Self::Pulsadores => 10,
            Self::Leds => 9,
            Self::FuenteDC => 2,
            Self::Temporizadores => 6,
            Self::SieteSegmentos => 33,
            Self::Pla => 0,
        }
    }

    pub fn default_size(self) -> (i32, i32) {
        match self {
            Self::Protoboard => (877, 276),
            Self::Interruptores => (206, 81),
            Self::Pulsadores => (206, 81),
            Self::Leds => (203, 58),
            Self::FuenteDC => (77, 128),
            Self::Temporizadores => (206, 81),
            Self::SieteSegmentos => (462, 138),
            Self::Pla => (550, 570),
        }
    }
}

/// Interactive state for `TableroPLA` (4×8×4 Programmable Logic Array).
#[derive(Debug, Clone)]
pub struct PlaState {
    /// 4 input toggle switches A, B, C, D.
    pub inputs: [bool; 4],
    /// 8×8 programmable AND fuse matrix: `fuse_and[line_i][prod_j]`.
    /// `line_i`: 0=A, 1=!A, 2=B, 3=!B, 4=C, 5=!C, 6=D, 7=!D.
    pub fuse_and: [[bool; 8]; 8],
    /// 4×8 programmable OR fuse matrix: `fuse_or[out_k][prod_j]`.
    pub fuse_or: [[bool; 8]; 4],
    /// Computed 8 product terms P0..P7.
    pub products: [bool; 8],
    /// Computed 4 outputs W, X, Y, Z.
    pub outputs: [bool; 4],
}

impl Default for PlaState {
    fn default() -> Self {
        let mut s = Self {
            inputs: [false; 4],
            fuse_and: [[false; 8]; 8],
            fuse_or: [[false; 8]; 4],
            products: [false; 8],
            outputs: [false; 4],
        };
        s.recompute();
        s
    }
}

impl PlaState {
    /// Compute PLA lines, product terms, and outputs per spec §5.2:
    /// `P[j] = AND_{i=0..7} (fuseAND[i][j] ? line[i] : 1)`
    /// `Out[k] = OR_{j=0..7} (fuseOR[k][j] AND P[j])`
    pub fn recompute(&mut self) {
        let lines = self.input_lines();
        for j in 0..8 {
            let mut p = true;
            for i in 0..8 {
                if self.fuse_and[i][j] && !lines[i] {
                    p = false;
                    break;
                }
            }
            self.products[j] = p;
        }
        for k in 0..4 {
            let mut out = false;
            for j in 0..8 {
                if self.fuse_or[k][j] && self.products[j] {
                    out = true;
                    break;
                }
            }
            self.outputs[k] = out;
        }
    }

    pub fn input_lines(&self) -> [bool; 8] {
        [
            self.inputs[0],
            !self.inputs[0],
            self.inputs[1],
            !self.inputs[1],
            self.inputs[2],
            !self.inputs[2],
            self.inputs[3],
            !self.inputs[3],
        ]
    }

    /// Local X coordinates of the 8 vertical input lines (`A, !A, B, !B, C, !C, D, !D`).
    pub fn and_line_x(i: usize) -> i32 {
        let pair = (i / 2) as i32;
        let is_inv = (i % 2) as i32;
        44 + pair * 50 + is_inv * 22
    }

    /// Local Y coordinates of the 8 horizontal product lines `P0..P7`.
    pub fn product_line_y(j: usize) -> i32 {
        70 + (j as i32) * 44
    }

    /// Local X coordinates of the 4 vertical OR output lines `W, X, Y, Z`.
    pub fn or_line_x(k: usize) -> i32 {
        343 + (k as i32) * 50
    }

    /// Handle left-click in board-local coordinates `(lx, ly)` (`TableroPLA::ClickIzquierdo`).
    /// Returns true if a switch or fuse was toggled.
    pub fn click_local(&mut self, lx: i32, ly: i32) -> bool {
        // 1. Check 4 input toggle switches at x = 37 + 50k, y = 500 (size ~20x32)
        for k in 0..4 {
            let sx = 37 + (k as i32) * 50;
            let sy = 500;
            if lx >= sx && lx <= sx + 22 && ly >= sy && ly <= sy + 36 {
                self.inputs[k] = !self.inputs[k];
                self.recompute();
                return true;
            }
        }

        // 2. Check AND plane fuses: dx² + dy² <= 24 (0x18)
        for i in 0..8 {
            let fx = Self::and_line_x(i);
            for j in 0..8 {
                let fy = Self::product_line_y(j);
                let dx = lx - fx;
                let dy = ly - fy;
                if dx * dx + dy * dy <= 24 {
                    self.fuse_and[i][j] = !self.fuse_and[i][j];
                    self.recompute();
                    return true;
                }
            }
        }

        // 3. Check OR plane fuses: dx² + dy² <= 24 (0x18)
        for k in 0..4 {
            let fx = Self::or_line_x(k);
            for j in 0..8 {
                let fy = Self::product_line_y(j);
                let dx = lx - fx;
                let dy = ly - fy;
                if dx * dx + dy * dy <= 24 {
                    self.fuse_or[k][j] = !self.fuse_or[k][j];
                    self.recompute();
                    return true;
                }
            }
        }

        false
    }
}

/// Interactive board (`Tablero`).
#[derive(Debug, Clone)]
pub struct Board {
    pub id: i32,
    pub kind: BoardKind,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub nodo_base: i32,
    pub ports: Vec<Port>,

    // Kind-specific state:
    /// For Interruptores & Pulsadores: 8 switch/button states (false = LOW/'0', true = HIGH/'1').
    pub switches: [bool; 8],
    /// Custom user-editable labels for the 8 channels on Interruptores, Pulsadores, and Leds.
    pub channel_labels: [String; 8],
    /// For FuenteDC: master power switch state.
    pub power_on: bool,
    /// For Temporizadores: visibility flag (starts hidden) & tick state.
    pub visible: bool,
    pub timer_tick: u32,
    pub timer_outputs: [bool; 4],
    /// For PLA: 4×8×4 fuse matrices & switches.
    pub pla: Option<PlaState>,
}

impl Board {
    pub fn new(id: i32, kind: BoardKind, x: i32, y: i32, nodo_base: i32) -> Self {
        let (width, height) = kind.default_size();
        let ports = Self::build_ports(kind, nodo_base);
        let visible = kind != BoardKind::Temporizadores;
        let pla = if kind == BoardKind::Pla {
            Some(PlaState::default())
        } else {
            None
        };
        let channel_labels = Self::default_channel_labels(kind);

        Self {
            id,
            kind,
            x,
            y,
            width,
            height,
            nodo_base,
            ports,
            switches: [false; 8],
            channel_labels,
            power_on: false,
            visible,
            timer_tick: 0,
            timer_outputs: [false; 4],
            pla,
        }
    }

    pub fn default_channel_labels(kind: BoardKind) -> [String; 8] {
        // Digital electronics bit order: MSB on the left (7) down to LSB on the right (0).
        match kind {
            BoardKind::Interruptores => std::array::from_fn(|i| format!("E{}", 7 - i)),
            BoardKind::Pulsadores => std::array::from_fn(|i| format!("P{}", 7 - i)),
            BoardKind::Leds => std::array::from_fn(|i| format!("{}", 7 - i)),
            _ => std::array::from_fn(|_| String::new()),
        }
    }

    /// Hit-test channel index (0..8) for renaming switches, pushbuttons, or LEDs.
    pub fn channel_at(&self, cx: i32, cy: i32) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let lx = cx - self.x;
        let ly = cy - self.y;
        match self.kind {
            BoardKind::Interruptores | BoardKind::Pulsadores => {
                if ly >= 42 && ly <= self.height {
                    for i in 0..8 {
                        let x0 = 46 + 19 * (i as i32);
                        let x1 = 64 + 19 * (i as i32);
                        if lx >= x0 && lx <= x1 {
                            return Some(i);
                        }
                    }
                }
                None
            }
            BoardKind::Leds => {
                if (8..=36).contains(&ly) {
                    for i in 0..8 {
                        let x0 = 37 + 20 * (i as i32);
                        let x1 = 55 + 20 * (i as i32);
                        if lx >= x0 && lx <= x1 {
                            return Some(i);
                        }
                    }
                }
                None
            }
            _ => None,
        }
    }

    fn build_ports(kind: BoardKind, nodo_base: i32) -> Vec<Port> {
        let mut ports = Vec::new();
        match kind {
            BoardKind::Protoboard => {
                // 880 ports, 132 nets (exact 0.9.7 binary pixel centers, 13px pitch, 9x9 hitboxes):
                // Upper 64x5 strips (rows A..E, nets 0..63):
                //   col c in 0..64, row r in 0..5 -> cx = 27 + 13*c, cy = 66 + 13*r (66, 79, 92, 105, 118)
                // Lower 64x5 strips (rows F..J, nets 64..127):
                //   col c in 0..64, row r in 0..5 -> cx = 27 + 13*c, cy = 157 + 13*r (157, 170, 183, 196, 209)
                // Upper 2 rails (60 holes each, nets 128..129):
                //   i in 0..60 -> cx = 53 + 13*i, cy = 14 (net 128), cy = 27 (net 129)
                // Lower 2 rails (60 holes each, nets 130..131):
                //   i in 0..60 -> cx = 53 + 13*i, cy = 248 (net 130), cy = 261 (net 131)
                for c in 0..64 {
                    for r in 0..5 {
                        let cx = 27 + 13 * c;
                        let cy = 66 + 13 * r;
                        ports.push(Port::new(
                            IntRect::new(cx - 4, cy - 4, cx + 4, cy + 4),
                            cx,
                            cy,
                            c,
                            PortType::Floating,
                            nodo_base,
                        ));
                    }
                }
                for c in 0..64 {
                    for r in 0..5 {
                        let cx = 27 + 13 * c;
                        let cy = 157 + 13 * r;
                        ports.push(Port::new(
                            IntRect::new(cx - 4, cy - 4, cx + 4, cy + 4),
                            cx,
                            cy,
                            64 + c,
                            PortType::Floating,
                            nodo_base,
                        ));
                    }
                }
                for (rail_idx, &cy) in [14, 27, 248, 261].iter().enumerate() {
                    let net = 128 + rail_idx as i32;
                    for i in 0..60 {
                        let cx = 53 + 13 * i;
                        ports.push(Port::new(
                            IntRect::new(cx - 4, cy - 4, cx + 4, cy + 4),
                            cx,
                            cy,
                            net,
                            PortType::Floating,
                            nodo_base,
                        ));
                    }
                }
            }
            BoardKind::Interruptores => {
                // 8 switches x 3 tied 'S' holes (ports 0..23, nets 0..7)
                // x = 52 + 19*i, y = 7 + 13*r, r=0..2, 9x9 hitbox
                for i in 0..8 {
                    for r in 0..3 {
                        let hx = 52 + 19 * i;
                        let hy = 7 + 13 * r;
                        ports.push(Port::new(
                            IntRect::new(hx, hy, hx + 8, hy + 8),
                            hx + 4,
                            hy + 4,
                            i,
                            PortType::Output,
                            nodo_base,
                        ));
                    }
                }
                // Port 24: Vcc at x in (10, 19], y in (6, 15], center (15, 11), net 8
                ports.push(Port::new(
                    IntRect::new(11, 7, 19, 15),
                    15,
                    11,
                    8,
                    PortType::Floating,
                    nodo_base,
                ));
                // Port 25: GND at x in (10, 19], y in (64, 73], center (15, 69), net 9
                ports.push(Port::new(
                    IntRect::new(11, 65, 19, 73),
                    15,
                    69,
                    9,
                    PortType::Floating,
                    nodo_base,
                ));
            }
            BoardKind::Pulsadores => {
                // Same layout, 10x10 hitbox for output holes
                for i in 0..8 {
                    for r in 0..3 {
                        let hx = 52 + 19 * i;
                        let hy = 7 + 13 * r;
                        ports.push(Port::new(
                            IntRect::new(hx, hy, hx + 9, hy + 9),
                            hx + 4,
                            hy + 4,
                            i,
                            PortType::Output,
                            nodo_base,
                        ));
                    }
                }
                // Port 24: Vcc
                ports.push(Port::new(
                    IntRect::new(11, 7, 19, 15),
                    15,
                    11,
                    8,
                    PortType::Floating,
                    nodo_base,
                ));
                // Port 25: GND
                ports.push(Port::new(
                    IntRect::new(11, 65, 19, 73),
                    15,
                    69,
                    9,
                    PortType::Floating,
                    nodo_base,
                ));
            }
            BoardKind::Leds => {
                // 8 LEDs: x in [42+20i, 51+20i], y in [40, 48], center (46+20i, 44), type 'E'
                for i in 0..8 {
                    ports.push(Port::new(
                        IntRect::new(42 + 20 * i, 40, 51 + 20 * i, 48),
                        46 + 20 * i,
                        44,
                        i,
                        PortType::Input,
                        nodo_base,
                    ));
                }
                // Port 8: Common GND, type 'F', x in (6, 15], y in (32, 41], center (11, 37)
                ports.push(Port::new(
                    IntRect::new(7, 33, 15, 41),
                    11,
                    37,
                    8,
                    PortType::Floating,
                    nodo_base,
                ));
            }
            BoardKind::FuenteDC => {
                // Ports 0..3: Vcc ('V', net 0), x=57, y=10+13r
                for r in 0..4 {
                    let hx = 57;
                    let hy = 10 + 13 * r;
                    ports.push(Port::new(
                        IntRect::new(hx, hy, hx + 8, hy + 8),
                        hx + 4,
                        hy + 4,
                        0,
                        PortType::Vcc,
                        nodo_base,
                    ));
                }
                // Ports 4..7: GND ('G', net 1), x=57, y=70+13r
                for r in 0..4 {
                    let hx = 57;
                    let hy = 70 + 13 * r;
                    ports.push(Port::new(
                        IntRect::new(hx, hy, hx + 8, hy + 8),
                        hx + 4,
                        hy + 4,
                        1,
                        PortType::Gnd,
                        nodo_base,
                    ));
                }
            }
            BoardKind::Temporizadores => {
                // 4 clock channels c=0..3 (10Hz, 5Hz, 2Hz, 1Hz), 3 tied 'S' holes each
                // x = 55 + 38c, y = 7 + 13r, 9x9 hitbox
                for c in 0..4 {
                    for r in 0..3 {
                        let hx = 55 + 38 * c;
                        let hy = 7 + 13 * r;
                        ports.push(Port::new(
                            IntRect::new(hx, hy, hx + 8, hy + 8),
                            hx + 4,
                            hy + 4,
                            c,
                            PortType::Output,
                            nodo_base,
                        ));
                    }
                }
                // Port 12: Vcc (15, 11), net 4
                ports.push(Port::new(
                    IntRect::new(11, 7, 19, 15),
                    15,
                    11,
                    4,
                    PortType::Floating,
                    nodo_base,
                ));
                // Port 13: GND (15, 69), net 5
                ports.push(Port::new(
                    IntRect::new(11, 65, 19, 73),
                    15,
                    69,
                    5,
                    PortType::Floating,
                    nodo_base,
                ));
            }
            BoardKind::SieteSegmentos => {
                // 32 segment ports i=0..31 (a,b,c,d,e,f,g,p x 4), pitch 13px
                // x in [33+13i, 42+13i], y in [119, 127], center (37+13i, 123), type 'E'
                for i in 0..32 {
                    ports.push(Port::new(
                        IntRect::new(33 + 13 * i, 119, 42 + 13 * i, 127),
                        37 + 13 * i,
                        123,
                        i,
                        PortType::Input,
                        nodo_base,
                    ));
                }
                // Port 32: Common VCC ('F'), x in (11, 20], y in (22, 31], center (16, 27), net 32
                ports.push(Port::new(
                    IntRect::new(12, 23, 20, 31),
                    16,
                    27,
                    32,
                    PortType::Floating,
                    nodo_base,
                ));
            }
            BoardKind::Pla => {
                // 0 ports, 0 nets
            }
        }
        ports
    }

    /// Protoboard port index helper:
    /// upper row `r` (0..5, A..E) at column `col` (0..64) -> `col * 5 + r`
    /// lower row `r` (0..5, F..J) at column `col` (0..64) -> `320 + col * 5 + r`
    pub fn protoboard_upper_port(col: usize, row: usize) -> usize {
        col * 5 + row
    }

    pub fn protoboard_lower_port(col: usize, row: usize) -> usize {
        320 + col * 5 + row
    }

    /// Returns true if `(cx, cy)` lies inside this visible board's bounding rectangle.
    pub fn contains_point(&self, cx: i32, cy: i32) -> bool {
        self.visible
            && cx >= self.x
            && cx <= self.x + self.width
            && cy >= self.y
            && cy <= self.y + self.height
    }

    /// Returns true if this board supports custom channel naming (`E7..E0`, `P7..P0`, `7..0`).
    pub fn has_renameable_channels(&self) -> bool {
        matches!(
            self.kind,
            BoardKind::Interruptores | BoardKind::Pulsadores | BoardKind::Leds
        )
    }

    /// Safe-zone chassis drag hit-test: returns true when `(cx, cy)` is on this board's
    /// drag handle OR on open plastic chassis safely clear of terminals and interactive controls.
    /// The 4px safety margin around every terminal hitbox prevents accidental board drags
    /// when a user narrowly misses a hole while starting a wire.
    pub fn can_drag_at(&self, cx: i32, cy: i32) -> bool {
        if !self.contains_point(cx, cy) {
            return false;
        }
        if self.hit_drag_handle(cx, cy) {
            return true;
        }
        let lx = cx - self.x;
        let ly = cy - self.y;
        if self.kind == BoardKind::Pla {
            return lx <= 15 || ly <= 20 || lx >= self.width - 15 || ly >= self.height - 12;
        }
        if self.input_control_at(cx, cy).is_some() {
            return false;
        }
        const PORT_SAFETY_MARGIN: i32 = 4;
        for p in &self.ports {
            if lx >= p.hitbox.x1 - PORT_SAFETY_MARGIN
                && lx <= p.hitbox.x2 + PORT_SAFETY_MARGIN
                && ly >= p.hitbox.y1 - PORT_SAFETY_MARGIN
                && ly <= p.hitbox.y2 + PORT_SAFETY_MARGIN
            {
                return false;
            }
        }
        true
    }

    /// Hit-test board drag handle (`Tablero::MarcadorEn`) in canvas coordinates `(cx, cy)`.
    pub fn hit_drag_handle(&self, cx: i32, cy: i32) -> bool {
        if !self.visible {
            return false;
        }
        let lx = cx - self.x;
        let ly = cy - self.y;
        match self.kind {
            BoardKind::Protoboard => {
                (130..=145).contains(&ly) && ((0..=13).contains(&lx) || (862..=877).contains(&lx))
            }
            BoardKind::Interruptores | BoardKind::Pulsadores | BoardKind::Temporizadores => {
                (31..=49).contains(&ly) && ((0..=8).contains(&lx) || (197..=206).contains(&lx))
            }
            BoardKind::Leds => (0..=8).contains(&ly) && (96..=113).contains(&lx),
            BoardKind::FuenteDC => (0..=11).contains(&lx) && (50..=69).contains(&ly),
            BoardKind::SieteSegmentos => (0..=8).contains(&ly) && (230..=247).contains(&lx),
            BoardKind::Pla => (0..=15).contains(&lx) && (0..=15).contains(&ly),
        }
    }

    /// Hit-test any port (`Tablero::PuertoEn`) in canvas coordinates `(cx, cy)`.
    pub fn port_at(&self, cx: i32, cy: i32) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let lx = cx - self.x;
        let ly = cy - self.y;
        for (idx, p) in self.ports.iter().enumerate() {
            if p.hitbox.contains(lx, ly) {
                return Some(idx);
            }
        }
        None
    }

    /// Canvas center of port `idx`.
    pub fn port_center(&self, idx: usize) -> (i32, i32) {
        let p = &self.ports[idx];
        (self.x + p.cx, self.y + p.cy)
    }

    /// Hit-test interactive switch/button (`EntradaEn`) in canvas coordinates `(cx, cy)`.
    /// Returns switch index (`0` for DC supply, `0..7` for Interruptores/Pulsadores).
    pub fn input_control_at(&self, cx: i32, cy: i32) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let lx = cx - self.x;
        let ly = cy - self.y;
        match self.kind {
            BoardKind::FuenteDC => {
                if lx > 23 && lx <= 38 && ly > 61 && ly <= 89 {
                    Some(0)
                } else {
                    None
                }
            }
            BoardKind::Interruptores | BoardKind::Pulsadores => {
                if (45..=70).contains(&ly) {
                    for i in 0..8 {
                        let x0 = 48 + 19 * (i as i32);
                        let x1 = 63 + 19 * (i as i32);
                        if lx >= x0 && lx < x1 {
                            return Some(i);
                        }
                    }
                }
                None
            }
            _ => None,
        }
    }

    /// Returns true if no port on this board is occupied (`Tablero::EstaLimpio`).
    pub fn is_clean(&self) -> bool {
        self.ports.iter().all(|p| !p.occupied)
    }

    /// Reset all port net IDs and net types to base values prior to netlist rebuild.
    pub fn reset_nets_to_base(&mut self) {
        for p in &mut self.ports {
            p.net_id = self.nodo_base + p.local_net;
            p.net_type = p.base_type;
        }
    }

    /// Returns whether this peripheral board has valid Vcc (`'1','V'`) and GND (`'0','G'`).
    pub fn is_powered(&self) -> bool {
        match self.kind {
            BoardKind::Interruptores | BoardKind::Pulsadores => {
                let vcc = &self.ports[24];
                let gnd = &self.ports[25];
                vcc.state == LogicState::High
                    && vcc.net_type == PortType::Vcc
                    && gnd.state == LogicState::Low
                    && gnd.net_type == PortType::Gnd
            }
            BoardKind::Temporizadores => {
                let vcc = &self.ports[12];
                let gnd = &self.ports[13];
                vcc.state == LogicState::High
                    && vcc.net_type == PortType::Vcc
                    && gnd.state == LogicState::Low
                    && gnd.net_type == PortType::Gnd
            }
            BoardKind::FuenteDC => self.power_on,
            _ => false,
        }
    }

    /// LED `i` lit check (`TableroDeLeds`): port 8 == ('0','G') AND port i == '1'.
    pub fn is_led_lit(&self, i: usize) -> bool {
        if self.kind != BoardKind::Leds || i >= 8 {
            return false;
        }
        let gnd = &self.ports[8];
        gnd.state == LogicState::Low
            && gnd.net_type == PortType::Gnd
            && self.ports[i].state == LogicState::High
    }

    /// 7-segment `seg_port_idx` (0..32) lit check (`TableroDeSieteSegmentos`):
    /// port 32 == ('1','V') AND segment port == '0' (active-LOW common-anode).
    pub fn is_segment_lit(&self, seg_port_idx: usize) -> bool {
        if self.kind != BoardKind::SieteSegmentos || seg_port_idx >= 32 {
            return false;
        }
        let vcc = &self.ports[32];
        vcc.state == LogicState::High
            && vcc.net_type == PortType::Vcc
            && self.ports[seg_port_idx].state == LogicState::Low
    }

    /// Advance timer board on 47ms tick (`TableroDeTemporizadores::Conmuta`).
    pub fn step_timer(&mut self) {
        if self.kind != BoardKind::Temporizadores {
            return;
        }
        let t = self.timer_tick;
        // Ch0 toggles every 1 tick (~10.64 Hz)
        self.timer_outputs[0] = !self.timer_outputs[0];
        // Ch1 toggles when t % 2 == 0 (~5.32 Hz)
        if t.is_multiple_of(2) {
            self.timer_outputs[1] = !self.timer_outputs[1];
        }
        // Ch2 toggles when t % 5 == 0 (~2.13 Hz)
        if t.is_multiple_of(5) {
            self.timer_outputs[2] = !self.timer_outputs[2];
        }
        // Ch3 toggles when t % 10 == 0 (~1.06 Hz)
        if t.is_multiple_of(10) {
            self.timer_outputs[3] = !self.timer_outputs[3];
        }
        self.timer_tick = (t + 1) % 20;
    }
}
