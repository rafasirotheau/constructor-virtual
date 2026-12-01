pub mod catalog;
pub mod combinational;
pub mod counters;
pub mod gates;
pub mod pinouts;
pub mod sequential;

use crate::model::PortType;

/// Static metadata for a 74LSxx TTL IC.
#[derive(Debug, Clone, Copy)]
pub struct ChipSpec {
    pub menu_id: i32,
    pub part_name: &'static str,
    pub menu_label: &'static str,
    pub num_pins: usize,
    /// 1-indexed pinout string of length `num_pins` (char 0 = Pin 1 .. char N-1 = Pin N).
    pub pinout: &'static str,
}

impl ChipSpec {
    /// Silkscreen text drawn on the chip body per spec §6.1:
    /// `"74LS0%d"` if menu_id <= 7009 else `"74LS%d"` (passing `menu_id - 7000`).
    pub fn silkscreen(&self) -> String {
        let num = self.menu_id - 7000;
        if self.menu_id <= 7009 {
            format!("74LS0{}", num)
        } else {
            format!("74LS{}", num)
        }
    }

    pub fn pin_type(&self, pin_1based: usize) -> PortType {
        let ch = self.pinout.as_bytes()[pin_1based - 1] as char;
        PortType::from_char(ch)
    }

    /// Standard DIP package visual dimensions based on pin count (13px pin pitch).
    /// Straddles Row E (cy=118) to Row F (cy=157): height 44px spanning 39px pin-to-pin.
    pub fn package_size(&self) -> (i32, i32) {
        let cols = (self.num_pins / 2) as i32;
        let width = cols * 13;
        let height = 44;
        (width, height)
    }
}

/// Live instance of a TTL IC (`Componente`) on the workspace canvas.
#[derive(Debug, Clone)]
pub struct ChipInstance {
    pub menu_id: i32,
    pub has_label: bool,
    pub num_pins: usize,
    /// Top-left canvas coordinates.
    pub x: i32,
    pub y: i32,
    /// Saved pin offset (`Desplazamiento`) for serialization parity.
    pub pin_offset_x: i32,
    pub pin_offset_y: i32,
    /// Saved cell center (`CentroDeCasilla`) for serialization parity.
    pub cell_center_x: i32,
    pub cell_center_y: i32,
    /// Host Protoboard board_id, or `-1` if unmounted (in holding area `(20, 40)`).
    pub protoboard_id: i32,
    /// Starting column `0..=(64 - num_pins/2)` when mounted on a Protoboard.
    pub mounted_col: Option<usize>,
    /// Internal state array (matches `bool s[40]` style for edge detectors, flip-flops, registers, RAM).
    pub state: [bool; 48],
    /// Last computed pin values (`1..=num_pins` stored at index `1..=num_pins`).
    pub pin_values: [bool; 25],
    /// Whether the most recent `evaluate` produced a change on any `'S'` output pin.
    pub changed: bool,
}

impl ChipInstance {
    pub fn new(menu_id: i32) -> Option<Self> {
        let spec = catalog::find_spec(menu_id)?;
        let mut inst = Self {
            menu_id,
            has_label: true,
            num_pins: spec.num_pins,
            x: 20,
            y: 40,
            pin_offset_x: 0,
            pin_offset_y: 0,
            cell_center_x: 0,
            cell_center_y: 0,
            protoboard_id: -1,
            mounted_col: None,
            state: [false; 48],
            pin_values: [false; 25],
            changed: false,
        };
        inst.reset_power_on();
        Some(inst)
    }

    pub fn spec(&self) -> &'static ChipSpec {
        catalog::find_spec(self.menu_id).expect("valid menu_id")
    }

    pub fn package_size(&self) -> (i32, i32) {
        self.spec().package_size()
    }

    pub fn hit_test(&self, cx: i32, cy: i32) -> bool {
        let (w, h) = self.package_size();
        cx >= self.x && cx <= self.x + w && cy >= self.y && cy <= self.y + h
    }

    /// Power-ON reset (`CircuitoElectronico::EstadoInicial`) matching spec §6.2 #3.
    pub fn reset_power_on(&mut self) {
        self.state = [false; 48];
        self.pin_values = [false; 25];
        self.changed = false;

        match self.menu_id {
            // 7473: sets s[8]=0, s[9]=1, s[12]=1, s[13]=0 (Q=0, !Q=1 for both JK FFs)
            7073 => {
                self.pin_values[8] = true; // 2!Q = 1
                self.pin_values[9] = false; // 2Q = 0
                self.pin_values[12] = false; // 1Q = 0
                self.pin_values[13] = true; // 1!Q = 1
                self.state[8] = false;
                self.state[9] = true;
                self.state[12] = true;
                self.state[13] = false;
            }
            // 74190, 74191, 74194: sets previous clock tracker s[17] = 1
            7190 | 7191 | 7194 => {
                self.state[17] = true;
            }
            // 7475 (no-op), 7490, 7492, 7493, 7495, 74160..74163, 74165, 74168, 74169, 74170, 74195
            // already cleared to false above.
            _ => {}
        }
    }

    /// Evaluate chip digital logic given 1-indexed pin booleans `p[1..=N]`.
    pub fn evaluate_logic(&mut self, p: &mut [bool; 25]) {
        match self.menu_id {
            // Basic gates (18 chips)
            7000 | 7002 | 7004 | 7008 | 7010 | 7011 | 7020 | 7021 | 7027 | 7030 | 7032 | 7051
            | 7054 | 7055 | 7086 | 7133 | 7260 | 7386 => gates::eval(self.menu_id, p),

            // Combinational + Memory (23 chips)
            7042 | 7047 | 7083 | 7085 | 7137 | 7138 | 7139 | 7147 | 7148 | 7151 | 7153 | 7155
            | 7157 | 7158 | 7170 | 7181 | 7247 | 7280 | 7283 | 7298 | 7352 | 7398 | 7399 => {
                combinational::eval(self.menu_id, p, &mut self.state)
            }

            // Flip-flops, latches, registers, shift registers (26 chips)
            7073 | 7074 | 7075 | 7076 | 7077 | 7095 | 7107 | 7109 | 7112 | 7113 | 7114 | 7164
            | 7165 | 7166 | 7174 | 7175 | 7194 | 7195 | 7256 | 7259 | 7273 | 7279 | 7375 | 7377
            | 7378 | 7379 => sequential::eval(self.menu_id, p, &mut self.state),

            // Asynchronous & synchronous counters (21 chips)
            7090 | 7092 | 7093 | 7160 | 7161 | 7162 | 7163 | 7168 | 7169 | 7190 | 7191 | 7192
            | 7193 | 7196 | 7197 | 7290 | 7293 | 7390 | 7393 | 7490 | 7669 => {
                counters::eval(self.menu_id, p, &mut self.state)
            }

            _ => {}
        }
    }
}
