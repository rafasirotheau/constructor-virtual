/// Evaluation logic for all 22 combinational chips + 1 memory chip (74LS170).
/// `p` is 1-indexed (`p[1]..=p[N]`).
pub fn eval(menu_id: i32, p: &mut [bool; 25], state: &mut [bool; 48]) {
    match menu_id {
        // 74LS42: BCD to Decimal (1-of-10 active-LOW)
        7042 => {
            let val =
                (p[15] as u8) | ((p[14] as u8) << 1) | ((p[13] as u8) << 2) | ((p[12] as u8) << 3);
            let out_pins = [1, 2, 3, 4, 5, 6, 7, 9, 10, 11];
            for (digit, &pin) in out_pins.iter().enumerate() {
                p[pin] = val != digit as u8;
            }
        }
        // 74LS47 (no tails on 6/9, pin 4 BI/RBO='S') & 74LS247 (tails on 6/9, pin 4 BI/RBO='E')
        7047 | 7247 => {
            let with_tails = menu_id == 7247;
            let a = p[7] as u8;
            let b = p[1] as u8;
            let c = p[2] as u8;
            let d = p[6] as u8;
            let val = a | (b << 1) | (c << 2) | (d << 3);
            let lt = p[3]; // Lamp Test (active-LOW)
            let rbi = p[5]; // Ripple Blanking Input (active-LOW)

            let blank_input = if with_tails { !p[4] } else { false };
            let rbo_blank = !rbi && val == 0 && lt;
            if !with_tails {
                // 74LS47 models pin 4 (BI/RBO) strictly as output ('S')
                p[4] = !rbo_blank;
            }

            // Outputs active-LOW: a=13, b=12, c=11, d=10, e=9, f=15, g=14
            let segs: [bool; 7] = if blank_input || rbo_blank {
                [false; 7]
            } else if !lt {
                [true; 7]
            } else {
                // Standard TI 7447 / 74247 patterns (a, b, c, d, e, f, g) where true = LIT
                match val {
                    0 => [true, true, true, true, true, true, false],
                    1 => [false, true, true, false, false, false, false],
                    2 => [true, true, false, true, true, false, true],
                    3 => [true, true, true, true, false, false, true],
                    4 => [false, true, true, false, false, true, true],
                    5 => [true, false, true, true, false, true, true],
                    6 => [with_tails, false, true, true, true, true, true],
                    7 => [true, true, true, false, false, false, false],
                    8 => [true, true, true, true, true, true, true],
                    9 => [true, true, true, with_tails, false, true, true],
                    10 => [false, false, false, true, true, false, true],
                    11 => [false, false, true, true, false, false, true],
                    12 => [false, true, false, false, false, true, true],
                    13 => [with_tails, false, false, true, false, true, true],
                    14 => [false, false, false, true, true, true, true],
                    _ => [false; 7], // 15 = blank
                }
            };
            // Active-LOW outputs:
            p[13] = !segs[0]; // a
            p[12] = !segs[1]; // b
            p[11] = !segs[2]; // c
            p[10] = !segs[3]; // d
            p[9] = !segs[4]; // e
            p[15] = !segs[5]; // f
            p[14] = !segs[6]; // g
        }
        // 74LS83A: 4-bit binary full adder (quirk: pin 5 Vcc and pin 12 GND tagged 'E')
        7083 => {
            if !(p[5] && !p[12]) {
                for &pin in &[2, 6, 9, 14, 15] {
                    p[pin] = false;
                }
                return;
            }
            let a = (p[10] as u8) | ((p[8] as u8) << 1) | ((p[3] as u8) << 2) | ((p[1] as u8) << 3);
            let b =
                (p[11] as u8) | ((p[7] as u8) << 1) | ((p[4] as u8) << 2) | ((p[16] as u8) << 3);
            let cin = p[13] as u8;
            let sum = a + b + cin;
            p[9] = (sum & 1) != 0; // S1
            p[6] = (sum & 2) != 0; // S2
            p[2] = (sum & 4) != 0; // S3
            p[15] = (sum & 8) != 0; // S4
            p[14] = (sum & 16) != 0; // C4
        }
        // 74LS283: 4-bit binary full adder (standard corner power)
        7283 => {
            let a =
                (p[5] as u8) | ((p[3] as u8) << 1) | ((p[14] as u8) << 2) | ((p[12] as u8) << 3);
            let b =
                (p[6] as u8) | ((p[2] as u8) << 1) | ((p[15] as u8) << 2) | ((p[11] as u8) << 3);
            let cin = p[7] as u8;
            let sum = a + b + cin;
            p[4] = (sum & 1) != 0; // S1
            p[1] = (sum & 2) != 0; // S2
            p[13] = (sum & 4) != 0; // S3
            p[10] = (sum & 8) != 0; // S4
            p[9] = (sum & 16) != 0; // C4
        }
        // 74LS85: 4-bit magnitude comparator
        7085 => {
            let a =
                (p[10] as u8) | ((p[12] as u8) << 1) | ((p[13] as u8) << 2) | ((p[15] as u8) << 3);
            let b =
                (p[9] as u8) | ((p[11] as u8) << 1) | ((p[14] as u8) << 2) | ((p[1] as u8) << 3);
            let lt_in = p[2];
            let eq_in = p[3];
            let gt_in = p[4];

            let (gt, eq, lt) = if a > b {
                (true, false, false)
            } else if a < b {
                (false, false, true)
            } else if eq_in {
                (false, true, false)
            } else if gt_in && !lt_in {
                (true, false, false)
            } else if lt_in && !gt_in {
                (false, false, true)
            } else if gt_in && lt_in {
                (false, false, false)
            } else {
                (true, false, true)
            };
            p[5] = gt;
            p[6] = eq;
            p[7] = lt;
        }
        // 74LS137: 3-to-8 decoder with address latch
        7137 => {
            let gl = p[4]; // active-LOW transparent latch
            if !gl {
                state[0] = p[1]; // A
                state[1] = p[2]; // B
                state[2] = p[3]; // C
            }
            let enabled = p[6] && !p[5]; // G1=H, G2=L
            let addr = (state[0] as u8) | ((state[1] as u8) << 1) | ((state[2] as u8) << 2);
            let y_pins = [15, 14, 13, 12, 11, 10, 9, 7];
            for (idx, &pin) in y_pins.iter().enumerate() {
                p[pin] = !(enabled && addr == idx as u8);
            }
        }
        // 74LS138: 3-to-8 decoder
        7138 => {
            let enabled = p[6] && !p[4] && !p[5]; // G1=H, G2A=L, G2B=L
            let addr = (p[1] as u8) | ((p[2] as u8) << 1) | ((p[3] as u8) << 2);
            let y_pins = [15, 14, 13, 12, 11, 10, 9, 7];
            for (idx, &pin) in y_pins.iter().enumerate() {
                p[pin] = !(enabled && addr == idx as u8);
            }
        }
        // 74LS139: Dual 2-to-4 decoder
        7139 => {
            // Half 1: 1G=1(L), 1A=2, 1B=3, Y0..Y3 = 4,5,6,7
            let en1 = !p[1];
            let a1 = (p[2] as u8) | ((p[3] as u8) << 1);
            for (idx, &pin) in [4, 5, 6, 7].iter().enumerate() {
                p[pin] = !(en1 && a1 == idx as u8);
            }
            // Half 2: 2G=15(L), 2A=14, 2B=13, Y0..Y3 = 12,11,10,9
            let en2 = !p[15];
            let a2 = (p[14] as u8) | ((p[13] as u8) << 1);
            for (idx, &pin) in [12, 11, 10, 9].iter().enumerate() {
                p[pin] = !(en2 && a2 == idx as u8);
            }
        }
        // 74LS155: Dual 2-to-4 decoder/demux
        7155 => {
            let addr = (p[13] as u8) | ((p[3] as u8) << 1); // A=13, B=3
                                                            // Half 1: 1C=1(H), 1G=2(L), Y0..Y3 = 7,6,5,4
            let en1 = p[1] && !p[2];
            for (idx, &pin) in [7, 6, 5, 4].iter().enumerate() {
                p[pin] = !(en1 && addr == idx as u8);
            }
            // Half 2: 2C=15(L), 2G=14(L), Y0..Y3 = 9,10,11,12
            let en2 = !p[15] && !p[14];
            for (idx, &pin) in [9, 10, 11, 12].iter().enumerate() {
                p[pin] = !(en2 && addr == idx as u8);
            }
        }
        // 74LS147: 10-to-4 active-LOW priority encoder
        7147 => {
            // Inputs active-LOW: I1=11, I2=12, I3=13, I4=1, I5=2, I6=3, I7=4, I8=5, I9=10
            let highest = if !p[10] {
                9
            } else if !p[5] {
                8
            } else if !p[4] {
                7
            } else if !p[3] {
                6
            } else if !p[2] {
                5
            } else if !p[1] {
                4
            } else if !p[13] {
                3
            } else if !p[12] {
                2
            } else if !p[11] {
                1
            } else {
                0
            };
            // Outputs active-LOW: A=9, B=7, C=6, D=14
            p[9] = (highest & 1) == 0;
            p[7] = (highest & 2) == 0;
            p[6] = (highest & 4) == 0;
            p[14] = (highest & 8) == 0;
        }
        // 74LS148: 8-to-3 active-LOW priority encoder
        7148 => {
            let ei = p[5]; // active-LOW enable input
            if ei {
                // Disabled: A0..A2=H, GS=H, EO=H
                p[9] = true;
                p[7] = true;
                p[6] = true;
                p[14] = true;
                p[15] = true;
            } else {
                // Inputs active-LOW: I0=10, I1=11, I2=12, I3=13, I4=1, I5=2, I6=3, I7=4
                let active = if !p[4] {
                    Some(7)
                } else if !p[3] {
                    Some(6)
                } else if !p[2] {
                    Some(5)
                } else if !p[1] {
                    Some(4)
                } else if !p[13] {
                    Some(3)
                } else if !p[12] {
                    Some(2)
                } else if !p[11] {
                    Some(1)
                } else if !p[10] {
                    Some(0)
                } else {
                    None
                };
                if let Some(code) = active {
                    p[9] = (code & 1) == 0; // A0
                    p[7] = (code & 2) == 0; // A1
                    p[6] = (code & 4) == 0; // A2
                    p[14] = false; // GS active-LOW
                    p[15] = true; // EO high
                } else {
                    p[9] = true;
                    p[7] = true;
                    p[6] = true;
                    p[14] = true; // GS high
                    p[15] = false; // EO active-LOW
                }
            }
        }
        // 74LS151: 8-to-1 MUX
        7151 => {
            let strobe = p[7]; // active-LOW
            let sel = (p[11] as usize) | ((p[10] as usize) << 1) | ((p[9] as usize) << 2);
            let data_pins = [4, 3, 2, 1, 15, 14, 13, 12];
            let y = if strobe { false } else { p[data_pins[sel]] };
            p[5] = y;
            p[6] = !y;
        }
        // 74LS153 & 74LS352: Dual 4-to-1 MUX (352 is inverting)
        7153 | 7352 => {
            let inv = menu_id == 7352;
            let sel = (p[14] as usize) | ((p[2] as usize) << 1); // A=14, B=2
            let d1 = [6, 5, 4, 3];
            let d2 = [10, 11, 12, 13];
            let y1 = if p[1] { false } else { p[d1[sel]] };
            let y2 = if p[15] { false } else { p[d2[sel]] };
            p[7] = if inv { !y1 } else { y1 };
            p[9] = if inv { !y2 } else { y2 };
        }
        // 74LS157 & 74LS158: Quad 2-to-1 MUX (158 is inverting)
        7157 | 7158 => {
            let inv = menu_id == 7158;
            let sel = p[1];
            let g = p[15]; // active-LOW strobe
            let pairs = [(2, 3, 4), (5, 6, 7), (11, 10, 9), (14, 13, 12)];
            for &(a, b, y) in &pairs {
                let val = if g {
                    false
                } else if sel {
                    p[b]
                } else {
                    p[a]
                };
                p[y] = if inv { !val } else { val };
            }
        }
        // 74LS298: Quad 2-to-1 MUX with storage (falling-edge CLK=11, WS=10)
        7298 => {
            let clk = p[11];
            let prev_clk = state[0];
            state[0] = clk;
            if prev_clk && !clk {
                let ws = p[10];
                state[1] = if ws { p[4] } else { p[3] }; // QA: A1=3, B1=4
                state[2] = if ws { p[1] } else { p[2] }; // QB: A2=2, B2=1
                state[3] = if ws { p[5] } else { p[9] }; // QC: C1=9, C2=5
                state[4] = if ws { p[6] } else { p[7] }; // QD: D1=7, D2=6
            }
            p[15] = state[1];
            p[14] = state[2];
            p[13] = state[3];
            p[12] = state[4];
        }
        // 74LS398: Quad 2-to-1 MUX with storage (rising-edge CLK=11, WS=1, complementary Q/!Q)
        7398 => {
            let clk = p[11];
            let prev_clk = state[0];
            state[0] = clk;
            if !prev_clk && clk {
                let ws = p[1];
                state[1] = if ws { p[5] } else { p[4] }; // QA: A1=4, A2=5
                state[2] = if ws { p[6] } else { p[7] }; // QB: B1=7, B2=6
                state[3] = if ws { p[15] } else { p[14] }; // QC: C1=14, C2=15
                state[4] = if ws { p[16] } else { p[17] }; // QD: D1=17, D2=16
            }
            p[2] = state[1];
            p[3] = !state[1];
            p[8] = state[2];
            p[9] = !state[2];
            p[12] = state[3];
            p[13] = !state[3];
            p[18] = state[4];
            p[19] = !state[4];
        }
        // 74LS399: Quad 2-to-1 MUX with storage (rising-edge CLK=9, WS=1)
        7399 => {
            let clk = p[9];
            let prev_clk = state[0];
            state[0] = clk;
            if !prev_clk && clk {
                let ws = p[1];
                state[1] = if ws { p[4] } else { p[3] }; // QA: A1=3, A2=4
                state[2] = if ws { p[5] } else { p[6] }; // QB: B1=6, B2=5
                state[3] = if ws { p[12] } else { p[11] }; // QC: C1=11, C2=12
                state[4] = if ws { p[13] } else { p[14] }; // QD: D1=14, D2=13
            }
            p[2] = state[1];
            p[7] = state[2];
            p[10] = state[3];
            p[15] = state[4];
        }
        // 74LS170: 4x4 Register File (Memoria)
        // state[17..33] holds 4 words x 4 bits (cleared on reset_power_on)
        7170 => {
            // Write: GW=12 (active-LOW), WA=14, WB=13, D1=15, D2=1, D3=2, D4=3
            if !p[12] {
                let waddr = (p[14] as usize) | ((p[13] as usize) << 1);
                let base = 17 + waddr * 4;
                state[base] = p[15];
                state[base + 1] = p[1];
                state[base + 2] = p[2];
                state[base + 3] = p[3];
            }
            // Read: GR=11 (active-LOW), RA=5, RB=4, Q1=10, Q2=9, Q3=7, Q4=6
            if !p[11] {
                let raddr = (p[5] as usize) | ((p[4] as usize) << 1);
                let base = 17 + raddr * 4;
                p[10] = state[base];
                p[9] = state[base + 1];
                p[7] = state[base + 2];
                p[6] = state[base + 3];
            } else {
                // Open-collector pulled HIGH when disabled
                p[10] = true;
                p[9] = true;
                p[7] = true;
                p[6] = true;
            }
        }
        // 74LS181: 4-bit ALU (active-HIGH data convention per TI SN74LS181 Table 2)
        7181 => {
            let a =
                (p[2] as u8) | ((p[23] as u8) << 1) | ((p[21] as u8) << 2) | ((p[19] as u8) << 3);
            let b =
                (p[1] as u8) | ((p[22] as u8) << 1) | ((p[20] as u8) << 2) | ((p[18] as u8) << 3);
            let s = (p[6] as u8) | ((p[5] as u8) << 1) | ((p[4] as u8) << 2) | ((p[3] as u8) << 3);
            let m = p[8]; // H = Logic, L = Arithmetic
            let cn_n = p[7]; // Active-LOW carry in (Cn=H means no carry in, Cn=L means carry in = 1)
            let cin = (!cn_n) as u8;

            // Compute bit-level generate (G_i) and propagate (P_i) per SN74LS181 logic diagram
            let mut g_bits = 0u8;
            let mut p_bits = 0u8;
            for bit in 0..4 {
                let ai = (a >> bit) & 1 != 0;
                let bi = (b >> bit) & 1 != 0;
                let s0 = (s & 1) != 0;
                let s1 = (s & 2) != 0;
                let s2 = (s & 4) != 0;
                let s3 = (s & 8) != 0;
                let gi = !((ai && bi && s3) || (ai && !bi && s2)); // active-LOW internal
                let pi = !(ai || (bi && s0) || (!bi && s1)); // active-LOW internal
                if gi {
                    g_bits |= 1 << bit;
                }
                if pi {
                    p_bits |= 1 << bit;
                }
            }
            // Using exact TI 74LS181 logic equations for active-HIGH operands:
            let g0 = (g_bits & 1) != 0;
            let g1 = (g_bits & 2) != 0;
            let g2 = (g_bits & 4) != 0;
            let g3 = (g_bits & 8) != 0;
            let p0 = (p_bits & 1) != 0;
            let p1 = (p_bits & 2) != 0;
            let p2 = (p_bits & 4) != 0;
            let p3 = (p_bits & 8) != 0;

            let mut f = 0u8;
            if m {
                // Logic mode (M=H): F_i = G_i ^ P_i (since carries inhibited)
                for bit in 0..4 {
                    let gi = ((g_bits >> bit) & 1) != 0;
                    let pi = ((p_bits >> bit) & 1) != 0;
                    if gi ^ pi {
                        f |= 1 << bit;
                    }
                }
            } else {
                // Arithmetic mode (M=L): exact 74LS181 active-HIGH table
                let nb = (!b) & 0xF;
                let base: i16 = match s {
                    0 => a as i16,
                    1 => (a | b) as i16,
                    2 => (a | nb) as i16,
                    3 => -1, // minus 1 (2's complement = 0xF)
                    4 => (a + (a & nb)) as i16,
                    5 => ((a | b) + (a & nb)) as i16,
                    6 => (a as i16) - (b as i16) - 1,
                    7 => ((a & nb) as i16) - 1,
                    8 => (a + (a & b)) as i16,
                    9 => (a + b) as i16,
                    10 => ((a | nb) + (a & b)) as i16,
                    11 => ((a & b) as i16) - 1,
                    12 => (a + a) as i16,
                    13 => ((a | b) + a) as i16,
                    14 => ((a | nb) + a) as i16,
                    15 => (a as i16) - 1,
                    _ => 0,
                };
                let res = base + (cin as i16);
                f = (res & 0xF) as u8;
            }

            // Carry lookahead P (pin 15, active-LOW), G (pin 17, active-LOW), Cn+4 (pin 16, active-LOW)
            let p_out = !(g0 && g1 && g2 && g3);
            let g_out = !(p3 || (p2 && g3) || (p1 && g2 && g3) || (p0 && g1 && g2 && g3));
            let cn4_out = !((!g_out) || ((!p_out) && !cn_n));

            p[9] = (f & 1) != 0; // F0
            p[10] = (f & 2) != 0; // F1
            p[11] = (f & 4) != 0; // F2
            p[13] = (f & 8) != 0; // F3
            p[14] = f == 0xF; // A=B (high when all F outputs are HIGH)
            p[15] = p_out;
            p[16] = cn4_out;
            p[17] = g_out;
        }
        // 74LS280: 9-bit odd/even parity generator/checker
        7280 => {
            let in_pins = [8, 9, 10, 11, 12, 13, 1, 2, 4];
            let ones = in_pins.iter().filter(|&&pin| p[pin]).count();
            let even = (ones % 2) == 0;
            p[5] = even; // Sum Even
            p[6] = !even; // Sum Odd
        }
        _ => {}
    }
}
