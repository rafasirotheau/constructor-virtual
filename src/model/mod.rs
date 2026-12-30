pub mod board;
pub mod wire;

use egui::Color32;

/// Win32 COLORREF (0x00BBGGRR) helper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorRef(pub u32);

impl ColorRef {
    /// Default active wire color: Blue RGB(0, 0, 255) -> 0x00FF0000 (16711680).
    pub const DEFAULT_BLUE: Self = Self(0x00FF_0000);

    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
    }

    pub fn to_rgb(self) -> (u8, u8, u8) {
        let r = (self.0 & 0xFF) as u8;
        let g = ((self.0 >> 8) & 0xFF) as u8;
        let b = ((self.0 >> 16) & 0xFF) as u8;
        (r, g, b)
    }

    pub fn to_color32(self) -> Color32 {
        let (r, g, b) = self.to_rgb();
        Color32::from_rgb(r, g, b)
    }
}

/// Electrical port / net type codes matching spec ASCII bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortType {
    /// 'E' (0x45): Input (passive sink)
    Input,
    /// 'S' (0x53): Driven signal output
    Output,
    /// 'V' (0x56): +5V DC Power rail (Vcc)
    Vcc,
    /// 'G' (0x47): Ground rail (GND)
    Gnd,
    /// 'F' (0x46): Floating / neutral passive hole
    Floating,
    /// 'N' (0x4E): No-connect (NC) chip pin
    NoConnect,
}

impl PortType {
    pub fn from_char(c: char) -> Self {
        match c {
            'E' => Self::Input,
            'S' => Self::Output,
            'V' => Self::Vcc,
            'G' => Self::Gnd,
            'N' => Self::NoConnect,
            // 'F' and anything unrecognized
            _ => Self::Floating,
        }
    }

    /// Driving types that cannot be shorted together ({'S', 'V', 'G'}).
    pub fn is_driver(self) -> bool {
        matches!(self, Self::Output | Self::Vcc | Self::Gnd)
    }
}

/// Logic value codes matching spec ASCII bytes ('0', '1', 'Z').
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicState {
    Low,
    High,
    HighZ,
}

impl LogicState {
    pub fn from_bool(b: bool) -> Self {
        if b {
            Self::High
        } else {
            Self::Low
        }
    }

    /// TTL floating inputs ('Z') evaluate as logic 1 (true) via `estado != '0'`.
    pub fn as_ttl_bool(self) -> bool {
        self != Self::Low
    }
}

/// Axis-aligned integer rectangle in board-local coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntRect {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

impl IntRect {
    pub const fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    /// Inclusive hit test: x in [x1, x2], y in [y1, y2].
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x1 && x <= self.x2 && y >= self.y1 && y <= self.y2
    }
}

/// A single connectable hole (`Puerto`) on a board.
#[derive(Debug, Clone)]
pub struct Port {
    /// Local hitbox rectangle relative to board (x, y).
    pub hitbox: IntRect,
    /// Local wire snap center relative to board (x, y).
    pub cx: i32,
    pub cy: i32,
    /// Local net offset within this board (0..net_count).
    pub local_net: i32,
    /// Static port type of this hole on the board.
    pub base_type: PortType,
    /// Dynamic net ID assigned during netlist propagation.
    pub net_id: i32,
    /// Dynamic resolved net type of this port's electrical net.
    pub net_type: PortType,
    /// Current logic state on this port.
    pub state: LogicState,
    /// Occupied by a wire endpoint or a mounted chip pin.
    pub occupied: bool,
}

impl Port {
    pub fn new(
        hitbox: IntRect,
        cx: i32,
        cy: i32,
        local_net: i32,
        base_type: PortType,
        nodo_base: i32,
    ) -> Self {
        Self {
            hitbox,
            cx,
            cy,
            local_net,
            base_type,
            net_id: nodo_base + local_net,
            net_type: base_type,
            state: LogicState::HighZ,
            occupied: false,
        }
    }

    /// True when this port sits on a live +5V rail (`'1'`, `'V'`).
    pub fn is_live_vcc(&self) -> bool {
        self.state == LogicState::High && self.net_type == PortType::Vcc
    }

    /// True when this port sits on a live ground rail (`'0'`, `'G'`).
    pub fn is_live_gnd(&self) -> bool {
        self.state == LogicState::Low && self.net_type == PortType::Gnd
    }
}

/// Address of a specific port on a specific board (by board_id and port index).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PortRef {
    pub board_id: i32,
    pub port_idx: usize,
}
