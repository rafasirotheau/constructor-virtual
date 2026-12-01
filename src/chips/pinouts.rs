/// Gate symbol kind for internal schematic diagrams of basic gate ICs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateKind {
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Not,
    Aoi,
}

/// One internal gate inside a basic-gate DIP IC, referencing 1-indexed pins.
#[derive(Debug, Clone, Copy)]
pub struct InternalGate {
    pub kind: GateKind,
    pub inputs: &'static [usize],
    pub output: usize,
}

/// Complete pinout + internal schematic descriptor for a TTL 74LSxx IC.
#[derive(Debug, Clone, Copy)]
pub struct ChipPinoutInfo {
    /// 1-indexed pin labels (`len == spec.num_pins`, index 0 = Pin 1).
    pub pins: &'static [&'static str],
    /// Internal logic gates (non-empty for the 18 basic gate ICs).
    pub gates: &'static [InternalGate],
}

/// Return exact pin names (matching simulator evaluation in `gates.rs`, `combinational.rs`,
/// `sequential.rs`, and `counters.rs`) plus internal gates for all 88 TTL chips.
pub fn pinout_info(menu_id: i32) -> Option<ChipPinoutInfo> {
    use GateKind::*;
    macro_rules! info {
        ($pins:expr) => {
            Some(ChipPinoutInfo {
                pins: $pins,
                gates: &[],
            })
        };
        ($pins:expr, $gates:expr) => {
            Some(ChipPinoutInfo {
                pins: $pins,
                gates: $gates,
            })
        };
    }

    match menu_id {
        // --- 18 Basic Gates (with full internal gate schematics) ---
        7000 => info!(
            &[
                "1A", "1B", "1Y", "2A", "2B", "2Y", "GND", "3Y", "3A", "3B", "4Y", "4A", "4B",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Nand,
                    inputs: &[1, 2],
                    output: 3
                },
                InternalGate {
                    kind: Nand,
                    inputs: &[4, 5],
                    output: 6
                },
                InternalGate {
                    kind: Nand,
                    inputs: &[9, 10],
                    output: 8
                },
                InternalGate {
                    kind: Nand,
                    inputs: &[12, 13],
                    output: 11
                },
            ]
        ),
        7002 => info!(
            &[
                "1Y", "1A", "1B", "2Y", "2A", "2B", "GND", "3A", "3B", "3Y", "4A", "4B", "4Y",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Nor,
                    inputs: &[2, 3],
                    output: 1
                },
                InternalGate {
                    kind: Nor,
                    inputs: &[5, 6],
                    output: 4
                },
                InternalGate {
                    kind: Nor,
                    inputs: &[8, 9],
                    output: 10
                },
                InternalGate {
                    kind: Nor,
                    inputs: &[11, 12],
                    output: 13
                },
            ]
        ),
        7004 => info!(
            &[
                "1A", "1Y", "2A", "2Y", "3A", "3Y", "GND", "4Y", "4A", "5Y", "5A", "6Y", "6A",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Not,
                    inputs: &[1],
                    output: 2
                },
                InternalGate {
                    kind: Not,
                    inputs: &[3],
                    output: 4
                },
                InternalGate {
                    kind: Not,
                    inputs: &[5],
                    output: 6
                },
                InternalGate {
                    kind: Not,
                    inputs: &[9],
                    output: 8
                },
                InternalGate {
                    kind: Not,
                    inputs: &[11],
                    output: 10
                },
                InternalGate {
                    kind: Not,
                    inputs: &[13],
                    output: 12
                },
            ]
        ),
        7008 => info!(
            &[
                "1A", "1B", "1Y", "2A", "2B", "2Y", "GND", "3Y", "3A", "3B", "4Y", "4A", "4B",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: And,
                    inputs: &[1, 2],
                    output: 3
                },
                InternalGate {
                    kind: And,
                    inputs: &[4, 5],
                    output: 6
                },
                InternalGate {
                    kind: And,
                    inputs: &[9, 10],
                    output: 8
                },
                InternalGate {
                    kind: And,
                    inputs: &[12, 13],
                    output: 11
                },
            ]
        ),
        7010 => info!(
            &[
                "1A", "1B", "2A", "2B", "2C", "2Y", "GND", "3Y", "3A", "3B", "3C", "1Y", "1C",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Nand,
                    inputs: &[1, 2, 13],
                    output: 12
                },
                InternalGate {
                    kind: Nand,
                    inputs: &[3, 4, 5],
                    output: 6
                },
                InternalGate {
                    kind: Nand,
                    inputs: &[9, 10, 11],
                    output: 8
                },
            ]
        ),
        7011 => info!(
            &[
                "1A", "1B", "2A", "2B", "2C", "2Y", "GND", "3Y", "3A", "3B", "3C", "1Y", "1C",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: And,
                    inputs: &[1, 2, 13],
                    output: 12
                },
                InternalGate {
                    kind: And,
                    inputs: &[3, 4, 5],
                    output: 6
                },
                InternalGate {
                    kind: And,
                    inputs: &[9, 10, 11],
                    output: 8
                },
            ]
        ),
        7020 => info!(
            &[
                "1A", "1B", "NC", "1C", "1D", "1Y", "GND", "2Y", "2A", "2B", "NC", "2C", "2D",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Nand,
                    inputs: &[1, 2, 4, 5],
                    output: 6
                },
                InternalGate {
                    kind: Nand,
                    inputs: &[9, 10, 12, 13],
                    output: 8
                },
            ]
        ),
        7021 => info!(
            &[
                "1A", "1B", "NC", "1C", "1D", "1Y", "GND", "2Y", "2A", "2B", "NC", "2C", "2D",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: And,
                    inputs: &[1, 2, 4, 5],
                    output: 6
                },
                InternalGate {
                    kind: And,
                    inputs: &[9, 10, 12, 13],
                    output: 8
                },
            ]
        ),
        7027 => info!(
            &[
                "1A", "1B", "2A", "2B", "2C", "2Y", "GND", "3Y", "3A", "3B", "3C", "1Y", "1C",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Nor,
                    inputs: &[1, 2, 13],
                    output: 12
                },
                InternalGate {
                    kind: Nor,
                    inputs: &[3, 4, 5],
                    output: 6
                },
                InternalGate {
                    kind: Nor,
                    inputs: &[9, 10, 11],
                    output: 8
                },
            ]
        ),
        7030 => info!(
            &["A", "B", "C", "D", "E", "F", "GND", "Y", "NC", "NC", "G", "H", "NC", "VCC"],
            &[InternalGate {
                kind: Nand,
                inputs: &[1, 2, 3, 4, 5, 6, 11, 12],
                output: 8
            }]
        ),
        7032 => info!(
            &[
                "1A", "1B", "1Y", "2A", "2B", "2Y", "GND", "3Y", "3A", "3B", "4Y", "4A", "4B",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Or,
                    inputs: &[1, 2],
                    output: 3
                },
                InternalGate {
                    kind: Or,
                    inputs: &[4, 5],
                    output: 6
                },
                InternalGate {
                    kind: Or,
                    inputs: &[9, 10],
                    output: 8
                },
                InternalGate {
                    kind: Or,
                    inputs: &[12, 13],
                    output: 11
                },
            ]
        ),
        7051 => info!(
            &[
                "1A", "2A", "2B", "2C", "2D", "2Y", "GND", "1Y", "1D", "1E", "1F", "1C", "1B",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Aoi,
                    inputs: &[2, 3, 4, 5],
                    output: 6
                },
                InternalGate {
                    kind: Aoi,
                    inputs: &[1, 12, 13, 9, 10, 11],
                    output: 8
                },
            ]
        ),
        7054 => info!(
            &["A", "C", "D", "E", "F", "Y", "GND", "NC", "G", "H", "I", "B", "J", "VCC"],
            &[InternalGate {
                kind: Aoi,
                inputs: &[1, 2, 3, 4, 5, 9, 10, 11, 12, 13],
                output: 6
            }]
        ),
        7055 => info!(
            &["A", "B", "C", "D", "NC", "NC", "GND", "Y", "NC", "E", "F", "G", "H", "VCC"],
            &[InternalGate {
                kind: Aoi,
                inputs: &[1, 2, 3, 4, 10, 11, 12, 13],
                output: 8
            }]
        ),
        7086 => info!(
            &[
                "1A", "1B", "1Y", "2A", "2B", "2Y", "GND", "3Y", "3A", "3B", "4Y", "4A", "4B",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Xor,
                    inputs: &[1, 2],
                    output: 3
                },
                InternalGate {
                    kind: Xor,
                    inputs: &[4, 5],
                    output: 6
                },
                InternalGate {
                    kind: Xor,
                    inputs: &[9, 10],
                    output: 8
                },
                InternalGate {
                    kind: Xor,
                    inputs: &[12, 13],
                    output: 11
                },
            ]
        ),
        7133 => info!(
            &["A", "B", "C", "D", "E", "F", "G", "GND", "Y", "H", "I", "J", "K", "L", "M", "VCC"],
            &[InternalGate {
                kind: Nand,
                inputs: &[1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 13, 14, 15],
                output: 9
            }]
        ),
        7260 => info!(
            &[
                "1A", "1B", "1C", "2A", "1Y", "2Y", "GND", "2B", "2C", "2D", "2E", "1D", "1E",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Nor,
                    inputs: &[1, 2, 3, 12, 13],
                    output: 5
                },
                InternalGate {
                    kind: Nor,
                    inputs: &[4, 8, 9, 10, 11],
                    output: 6
                },
            ]
        ),
        7386 => info!(
            &[
                "1A", "1B", "1Y", "2Y", "2A", "2B", "GND", "3A", "3B", "3Y", "4Y", "4A", "4B",
                "VCC"
            ],
            &[
                InternalGate {
                    kind: Xor,
                    inputs: &[1, 2],
                    output: 3
                },
                InternalGate {
                    kind: Xor,
                    inputs: &[5, 6],
                    output: 4
                },
                InternalGate {
                    kind: Xor,
                    inputs: &[8, 9],
                    output: 10
                },
                InternalGate {
                    kind: Xor,
                    inputs: &[12, 13],
                    output: 11
                },
            ]
        ),

        // --- 22 Combinational + 1 Memory ---
        7042 => info!(&[
            "/Y0", "/Y1", "/Y2", "/Y3", "/Y4", "/Y5", "/Y6", "GND", "/Y7", "/Y8", "/Y9", "D", "C",
            "B", "A", "VCC"
        ]),
        7047 => info!(&[
            "B", "C", "/LT", "/RBO", "/RBI", "D", "A", "GND", "e", "d", "c", "b", "a", "g", "f",
            "VCC"
        ]),
        7247 => info!(&[
            "B", "C", "/LT", "/BI", "/RBI", "D", "A", "GND", "e", "d", "c", "b", "a", "g", "f",
            "VCC"
        ]),
        7083 => info!(&[
            "A4", "S3", "A3", "B3", "VCC", "S2", "B2", "A2", "S1", "A1", "B1", "GND", "C0", "C4",
            "S4", "B4"
        ]),
        7283 => info!(&[
            "S2", "B2", "A2", "S1", "A1", "B1", "C0", "GND", "C4", "S4", "B4", "A4", "S3", "A3",
            "B3", "VCC"
        ]),
        7085 => info!(&[
            "B3", "A<Bi", "A=Bi", "A>Bi", "A>Bo", "A=Bo", "A<Bo", "GND", "B0", "A0", "B1", "A1",
            "A2", "B2", "A3", "VCC"
        ]),
        7137 => info!(&[
            "A", "B", "C", "/GL", "/G2", "G1", "/Y7", "GND", "/Y6", "/Y5", "/Y4", "/Y3", "/Y2",
            "/Y1", "/Y0", "VCC"
        ]),
        7138 => info!(&[
            "A", "B", "C", "/G2A", "/G2B", "G1", "/Y7", "GND", "/Y6", "/Y5", "/Y4", "/Y3", "/Y2",
            "/Y1", "/Y0", "VCC"
        ]),
        7139 => info!(&[
            "/1G", "1A", "1B", "/1Y0", "/1Y1", "/1Y2", "/1Y3", "GND", "/2Y3", "/2Y2", "/2Y1",
            "/2Y0", "2B", "2A", "/2G", "VCC"
        ]),
        7155 => info!(&[
            "1C", "/1G", "B", "/1Y3", "/1Y2", "/1Y1", "/1Y0", "GND", "/2Y0", "/2Y1", "/2Y2",
            "/2Y3", "A", "/2G", "/2C", "VCC"
        ]),
        7147 => info!(&[
            "/I4", "/I5", "/I6", "/I7", "/I8", "/C", "/B", "GND", "/A", "/I9", "/I1", "/I2", "/I3",
            "/D", "NC", "VCC"
        ]),
        7148 => info!(&[
            "/I4", "/I5", "/I6", "/I7", "/EI", "/A2", "/A1", "GND", "/A0", "/I0", "/I1", "/I2",
            "/I3", "/GS", "/EO", "VCC"
        ]),
        7151 => info!(&[
            "D3", "D2", "D1", "D0", "Y", "W", "/G", "GND", "C", "B", "A", "D7", "D6", "D5", "D4",
            "VCC"
        ]),
        7153 => info!(&[
            "/1G", "B", "1C3", "1C2", "1C1", "1C0", "1Y", "GND", "2Y", "2C0", "2C1", "2C2", "2C3",
            "A", "/2G", "VCC"
        ]),
        7352 => info!(&[
            "/1G", "B", "1C3", "1C2", "1C1", "1C0", "/1Y", "GND", "/2Y", "2C0", "2C1", "2C2",
            "2C3", "A", "/2G", "VCC"
        ]),
        7157 => info!(&[
            "S", "1A", "1B", "1Y", "2A", "2B", "2Y", "GND", "3Y", "3B", "3A", "4Y", "4B", "4A",
            "/G", "VCC"
        ]),
        7158 => info!(&[
            "S", "1A", "1B", "/1Y", "2A", "2B", "/2Y", "GND", "/3Y", "3B", "3A", "/4Y", "4B", "4A",
            "/G", "VCC"
        ]),
        7298 => info!(&[
            "B2", "A2", "A1", "B1", "C2", "D2", "D1", "GND", "C1", "WS", "CLK", "QD", "QC", "QB",
            "QA", "VCC"
        ]),
        7398 => info!(&[
            "WS", "QA", "/QA", "A1", "A2", "B2", "B1", "QB", "/QB", "GND", "CLK", "QC", "/QC",
            "C1", "C2", "D2", "D1", "QD", "/QD", "VCC"
        ]),
        7399 => info!(&[
            "WS", "QA", "A1", "A2", "B2", "B1", "QB", "GND", "CLK", "QC", "C1", "C2", "D2", "D1",
            "QD", "VCC"
        ]),
        7181 => info!(&[
            "B0", "A0", "S3", "S2", "S1", "S0", "Cn", "M", "F0", "F1", "F2", "GND", "F3", "A=B",
            "P", "Cn4", "G", "B3", "A3", "B2", "A2", "B1", "A1", "VCC"
        ]),
        7280 => {
            info!(&["G", "H", "NC", "I", "SE", "SO", "GND", "A", "B", "C", "D", "E", "F", "VCC"])
        }
        7170 => info!(&[
            "D2", "D3", "D4", "RB", "RA", "Q4", "Q3", "GND", "Q2", "Q1", "/GR", "/GW", "WB", "WA",
            "D1", "VCC"
        ]),

        // --- 8 Flip-Flops ---
        7073 => info!(&[
            "1CK", "/1CL", "1K", "VCC", "2CK", "/2CL", "2J", "/2Q", "2Q", "2K", "GND", "1Q", "/1Q",
            "1J"
        ]),
        7074 => info!(&[
            "/1CL", "1D", "1CK", "/1PR", "1Q", "/1Q", "GND", "/2Q", "2Q", "/2PR", "2CK", "2D",
            "/2CL", "VCC"
        ]),
        7076 => info!(&[
            "1CK", "/1PR", "/1CL", "1J", "VCC", "2CK", "/2PR", "/2CL", "2J", "/2Q", "2Q", "2K",
            "GND", "/1Q", "1Q", "1K"
        ]),
        7107 => info!(&[
            "1J", "/1Q", "1Q", "1K", "2Q", "/2Q", "GND", "2J", "2CK", "/2CL", "2K", "1CK", "/1CL",
            "VCC"
        ]),
        7109 => info!(&[
            "/1CL", "1J", "/1K", "1CK", "/1PR", "1Q", "/1Q", "GND", "/2Q", "2Q", "/2PR", "2CK",
            "/2K", "2J", "/2CL", "VCC"
        ]),
        7112 => info!(&[
            "1CK", "1K", "1J", "/1PR", "1Q", "/1Q", "/2Q", "GND", "2Q", "/2PR", "2J", "2K", "2CK",
            "/2CL", "/1CL", "VCC"
        ]),
        7113 => info!(&[
            "1CK", "1K", "1J", "/1PR", "1Q", "/1Q", "GND", "/2Q", "2Q", "/2PR", "2J", "2K", "2CK",
            "VCC"
        ]),
        7114 => info!(&[
            "/CLR", "1K", "1J", "/1PR", "1Q", "/1Q", "GND", "/2Q", "2Q", "/2PR", "2J", "2K", "CLK",
            "VCC"
        ]),

        // --- 6 Latches ---
        7075 => info!(&[
            "/Q1", "D1", "D2", "C34", "VCC", "D3", "D4", "/Q4", "Q4", "Q3", "/Q3", "GND", "C12",
            "/Q2", "Q2", "Q1"
        ]),
        7077 => info!(&[
            "D1", "D2", "C34", "VCC", "D3", "D4", "NC", "Q4", "Q3", "NC", "GND", "C12", "Q2", "Q1"
        ]),
        7256 => info!(&[
            "/CLR", "A0", "A1", "1Q0", "1Q1", "1Q2", "1Q3", "GND", "2Q3", "2Q2", "2Q1", "2Q0",
            "2D", "/G", "1D", "VCC"
        ]),
        7259 => info!(&[
            "S0", "S1", "S2", "Q0", "Q1", "Q2", "Q3", "GND", "Q4", "Q5", "Q6", "Q7", "D", "/G",
            "/CLR", "VCC"
        ]),
        7279 => info!(&[
            "/1R", "/1S1", "/1S2", "1Q", "/2R", "/2S", "2Q", "GND", "3Q", "/3R", "/3S1", "/3S2",
            "4Q", "/4R", "/4S", "VCC"
        ]),
        7375 => info!(&[
            "1D", "/1Q", "1Q", "12C", "2Q", "/2Q", "2D", "GND", "3D", "/3Q", "3Q", "34C", "4Q",
            "/4Q", "4D", "VCC"
        ]),

        // --- 6 Flip-Flop Registers ---
        7174 => info!(&[
            "/CLR", "1Q", "1D", "2D", "2Q", "3D", "3Q", "GND", "CLK", "4Q", "4D", "5Q", "5D", "6D",
            "6Q", "VCC"
        ]),
        7175 => info!(&[
            "/CLR", "1Q", "/1Q", "1D", "2D", "/2Q", "2Q", "GND", "CLK", "3Q", "/3Q", "3D", "4D",
            "/4Q", "4Q", "VCC"
        ]),
        7273 => info!(&[
            "/CLR", "1Q", "1D", "2D", "2Q", "3Q", "3D", "4D", "4Q", "GND", "CLK", "5Q", "5D", "6D",
            "6Q", "7Q", "7D", "8D", "8Q", "VCC"
        ]),
        7377 => info!(&[
            "/G", "1Q", "1D", "2D", "2Q", "3Q", "3D", "4D", "4Q", "GND", "CLK", "5Q", "5D", "6D",
            "6Q", "7Q", "7D", "8D", "8Q", "VCC"
        ]),
        7378 => info!(&[
            "/G", "1Q", "1D", "2D", "2Q", "3D", "3Q", "GND", "CLK", "4Q", "4D", "5Q", "5D", "6D",
            "6Q", "VCC"
        ]),
        7379 => info!(&[
            "/G", "1Q", "/1Q", "1D", "2D", "/2Q", "2Q", "GND", "CLK", "3Q", "/3Q", "3D", "4D",
            "/4Q", "4Q", "VCC"
        ]),

        // --- 6 Shift Registers ---
        7095 => info!(&[
            "SER", "A", "B", "C", "D", "MOD", "GND", "CK2", "CK1", "QD", "QC", "QB", "QA", "VCC"
        ]),
        7164 => info!(&[
            "A", "B", "QA", "QB", "QC", "QD", "GND", "CLK", "/CLR", "QE", "QF", "QG", "QH", "VCC"
        ]),
        7165 => info!(&[
            "S/L", "CLK", "E", "F", "G", "H", "/QH", "GND", "QH", "SER", "A", "B", "C", "D", "INH",
            "VCC"
        ]),
        7166 => info!(&[
            "SER", "A", "B", "C", "D", "INH", "CLK", "GND", "/CLR", "E", "F", "G", "QH", "H",
            "S/L", "VCC"
        ]),
        7194 => info!(&[
            "/CLR", "SR", "A", "B", "C", "D", "SL", "GND", "S0", "S1", "CLK", "QD", "QC", "QB",
            "QA", "VCC"
        ]),
        7195 => info!(&[
            "/CLR", "J", "/K", "A", "B", "C", "D", "GND", "S/L", "CLK", "/QD", "QD", "QC", "QB",
            "QA", "VCC"
        ]),

        // --- 10 Async Counters ---
        7090 => info!(&[
            "CKB", "R01", "R02", "NC", "VCC", "R91", "R92", "QC", "QB", "GND", "QD", "QA", "NC",
            "CKA"
        ]),
        7092 => info!(&[
            "CKB", "NC", "NC", "NC", "VCC", "R01", "R02", "QC", "QB", "GND", "QD", "QA", "NC",
            "CKA"
        ]),
        7093 => info!(&[
            "CKB", "R01", "R02", "NC", "VCC", "NC", "NC", "QC", "QB", "GND", "QD", "QA", "NC",
            "CKA"
        ]),
        7196 => info!(&[
            "/LD", "QC", "C", "A", "QA", "CK2", "GND", "CK1", "QB", "B", "D", "QD", "/CLR", "VCC"
        ]),
        7197 => info!(&[
            "/LD", "QC", "C", "A", "QA", "CK2", "GND", "CK1", "QB", "B", "D", "QD", "/CLR", "VCC"
        ]),
        7290 => info!(&[
            "R91", "NC", "R92", "QC", "QB", "NC", "GND", "QD", "QA", "CKA", "CKB", "R01", "R02",
            "VCC"
        ]),
        7293 => info!(&[
            "NC", "NC", "NC", "QC", "QB", "NC", "GND", "QD", "QA", "CKA", "CKB", "R01", "R02",
            "VCC"
        ]),
        7390 => info!(&[
            "1CA", "1CL", "1QA", "1CB", "1QB", "1QC", "1QD", "GND", "2QD", "2QC", "2QB", "2CB",
            "2QA", "2CL", "2CA", "VCC"
        ]),
        7393 => info!(&[
            "1CK", "1CL", "1QA", "1QB", "1QC", "1QD", "GND", "2QD", "2QC", "2QB", "2QA", "2CL",
            "2CK", "VCC"
        ]),
        7490 => info!(&[
            "1CK", "1CL", "1QA", "1S9", "1QB", "1QC", "1QD", "GND", "2QD", "2QC", "2QB", "2S9",
            "2QA", "2CL", "2CK", "VCC"
        ]),

        // --- 11 Sync Counters ---
        7160 => info!(&[
            "/CLR", "CLK", "A", "B", "C", "D", "ENP", "GND", "/LD", "ENT", "QD", "QC", "QB", "QA",
            "RCO", "VCC"
        ]),
        7161 => info!(&[
            "/CLR", "CLK", "A", "B", "C", "D", "ENP", "GND", "/LD", "ENT", "QD", "QC", "QB", "QA",
            "RCO", "VCC"
        ]),
        7162 => info!(&[
            "/CLR", "CLK", "A", "B", "C", "D", "ENP", "GND", "/LD", "ENT", "QD", "QC", "QB", "QA",
            "RCO", "VCC"
        ]),
        7163 => info!(&[
            "/CLR", "CLK", "A", "B", "C", "D", "ENP", "GND", "/LD", "ENT", "QD", "QC", "QB", "QA",
            "RCO", "VCC"
        ]),
        7168 => info!(&[
            "U/D", "CLK", "A", "B", "C", "D", "/EP", "GND", "/LD", "/ET", "QD", "QC", "QB", "QA",
            "/RC", "VCC"
        ]),
        7169 => info!(&[
            "U/D", "CLK", "A", "B", "C", "D", "/EP", "GND", "/LD", "/ET", "QD", "QC", "QB", "QA",
            "/RC", "VCC"
        ]),
        7669 => info!(&[
            "U/D", "CLK", "A", "B", "C", "D", "/EP", "GND", "/LD", "/ET", "QD", "QC", "QB", "QA",
            "/RC", "VCC"
        ]),
        7190 => info!(&[
            "B", "QB", "QA", "/EN", "D/U", "QC", "QD", "GND", "D", "C", "/LD", "M/M", "/RC", "CLK",
            "A", "VCC"
        ]),
        7191 => info!(&[
            "B", "QB", "QA", "/EN", "D/U", "QC", "QD", "GND", "D", "C", "/LD", "M/M", "/RC", "CLK",
            "A", "VCC"
        ]),
        7192 => info!(&[
            "B", "QB", "QA", "DN", "UP", "QC", "QD", "GND", "D", "C", "/LD", "/CO", "/BO", "CLR",
            "A", "VCC"
        ]),
        7193 => info!(&[
            "B", "QB", "QA", "DN", "UP", "QC", "QD", "GND", "D", "C", "/LD", "/CO", "/BO", "CLR",
            "A", "VCC"
        ]),

        _ => None,
    }
}
