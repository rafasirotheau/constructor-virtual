/// Evaluation logic for all 26 flip-flops, latches, registers, and shift registers.
/// `p` is 1-indexed (`p[1]..=p[N]`).
pub fn eval(menu_id: i32, p: &mut [bool; 25], state: &mut [bool; 48]) {
    match menu_id {
        // 74LS73A: Dual JK neg-edge with active-LOW CLR
        7073 => {
            // FF1: CLK=1, CLR=2, K=3, J=14, Q=12, !Q=13
            (p[12], p[13]) = eval_jk_ff(p[1], p[14], p[3], true, p[2], false, state, 0, 1);
            // FF2: CLK=5, CLR=6, J=7, K=10, Q=9, !Q=8
            (p[9], p[8]) = eval_jk_ff(p[5], p[7], p[10], true, p[6], false, state, 2, 3);
        }
        // 74LS74A: Dual D pos-edge with active-LOW PRE & CLR
        7074 => {
            // FF1: CLR=1, D=2, CLK=3, PRE=4, Q=5, !Q=6
            (p[5], p[6]) = eval_d_ff(p[3], p[2], p[4], p[1], state, 0, 1);
            // FF2: CLR=13, D=12, CLK=11, PRE=10, Q=9, !Q=8
            (p[9], p[8]) = eval_d_ff(p[11], p[12], p[10], p[13], state, 2, 3);
        }
        // 74LS76A: Dual JK neg-edge with active-LOW PRE & CLR
        7076 => {
            // FF1: CLK=1, PRE=2, CLR=3, J=4, K=16, Q=15, !Q=14
            (p[15], p[14]) = eval_jk_ff(p[1], p[4], p[16], p[2], p[3], false, state, 0, 1);
            // FF2: CLK=6, PRE=7, CLR=8, J=9, K=12, Q=11, !Q=10
            (p[11], p[10]) = eval_jk_ff(p[6], p[9], p[12], p[7], p[8], false, state, 2, 3);
        }
        // 74LS107A: Dual JK neg-edge with active-LOW CLR
        7107 => {
            // FF1: J=1, !Q=2, Q=3, K=4, CLK=12, CLR=13
            (p[3], p[2]) = eval_jk_ff(p[12], p[1], p[4], true, p[13], false, state, 0, 1);
            // FF2: Q=5, !Q=6, J=8, CLK=9, CLR=10, K=11
            (p[5], p[6]) = eval_jk_ff(p[9], p[8], p[11], true, p[10], false, state, 2, 3);
        }
        // 74LS109A: Dual J-!K pos-edge with active-LOW PRE & CLR
        7109 => {
            // FF1: CLR=1, J=2, !K=3, CLK=4, PRE=5, Q=6, !Q=7
            (p[6], p[7]) = eval_jk_ff(p[4], p[2], !p[3], p[5], p[1], true, state, 0, 1);
            // FF2: CLR=15, J=14, !K=13, CLK=12, PRE=11, Q=10, !Q=9
            (p[10], p[9]) = eval_jk_ff(p[12], p[14], !p[13], p[11], p[15], true, state, 2, 3);
        }
        // 74LS112A: Dual JK neg-edge with active-LOW PRE & CLR
        7112 => {
            // FF1: CLK=1, K=2, J=3, PRE=4, Q=5, !Q=6, CLR=15
            (p[5], p[6]) = eval_jk_ff(p[1], p[3], p[2], p[4], p[15], false, state, 0, 1);
            // FF2: CLK=13, K=12, J=11, PRE=10, Q=9, !Q=7, CLR=14
            (p[9], p[7]) = eval_jk_ff(p[13], p[11], p[12], p[10], p[14], false, state, 2, 3);
        }
        // 74LS113A: Dual JK neg-edge with active-LOW PRE
        7113 => {
            // FF1: CLK=1, K=2, J=3, PRE=4, Q=5, !Q=6
            (p[5], p[6]) = eval_jk_ff(p[1], p[3], p[2], p[4], true, false, state, 0, 1);
            // FF2: CLK=13, K=12, J=11, PRE=10, Q=9, !Q=8
            (p[9], p[8]) = eval_jk_ff(p[13], p[11], p[12], p[10], true, false, state, 2, 3);
        }
        // 74LS114A: Dual JK neg-edge with active-LOW PRE, common CLR(1) & common CLK(13)
        7114 => {
            (p[5], p[6]) = eval_jk_ff(p[13], p[3], p[2], p[4], p[1], false, state, 0, 1);
            (p[9], p[8]) = eval_jk_ff(p[13], p[11], p[12], p[10], p[1], false, state, 2, 3);
        }
        // 74LS75: 4-bit D latch with Q & !Q
        7075 => {
            if p[13] {
                state[0] = p[2];
                state[1] = p[3];
            }
            if p[4] {
                state[2] = p[6];
                state[3] = p[7];
            }
            p[16] = state[0];
            p[1] = !state[0];
            p[15] = state[1];
            p[14] = !state[1];
            p[10] = state[2];
            p[11] = !state[2];
            p[9] = state[3];
            p[8] = !state[3];
        }
        // 74LS77: 4-bit D latch (Q only)
        7077 => {
            if p[12] {
                state[0] = p[1];
                state[1] = p[2];
            }
            if p[3] {
                state[2] = p[5];
                state[3] = p[6];
            }
            p[14] = state[0];
            p[13] = state[1];
            p[9] = state[2];
            p[8] = state[3];
        }
        // 74LS375: 4-bit D latch with Q & !Q
        7375 => {
            if p[4] {
                state[0] = p[1];
                state[1] = p[7];
            }
            if p[12] {
                state[2] = p[9];
                state[3] = p[15];
            }
            p[3] = state[0];
            p[2] = !state[0];
            p[5] = state[1];
            p[6] = !state[1];
            p[11] = state[2];
            p[10] = !state[2];
            p[13] = state[3];
            p[14] = !state[3];
        }
        // 74LS256: Dual 4-bit addressable latch
        // 1=CLR(L), 2=A0, 3=A1, 4..7=1Q0..1Q3, 9..12=2Q3..2Q0, 13=2D, 14=G(L), 15=1D
        7256 => {
            let clr = p[1];
            let g = p[14];
            let addr = (p[2] as usize) | ((p[3] as usize) << 1);
            if !clr && g {
                state[..8].fill(false);
            } else if !clr && !g {
                state[..8].fill(false);
                state[addr] = p[15];
                state[4 + addr] = p[13];
            } else if !g {
                state[addr] = p[15];
                state[4 + addr] = p[13];
            }
            p[4] = state[0];
            p[5] = state[1];
            p[6] = state[2];
            p[7] = state[3];
            p[12] = state[4];
            p[11] = state[5];
            p[10] = state[6];
            p[9] = state[7];
        }
        // 74LS259: 8-bit addressable latch
        // 1=S0, 2=S1, 3=S2, 4..7=Q0..Q3, 9..12=Q4..Q7, 13=D, 14=G(L), 15=CLR(L)
        7259 => {
            let clr = p[15];
            let g = p[14];
            let addr = (p[1] as usize) | ((p[2] as usize) << 1) | ((p[3] as usize) << 2);
            if !clr && g {
                state[..8].fill(false);
            } else if !clr && !g {
                state[..8].fill(false);
                state[addr] = p[13];
            } else if !g {
                state[addr] = p[13];
            }
            for (i, &pin) in [4, 5, 6, 7, 9, 10, 11, 12].iter().enumerate() {
                p[pin] = state[i];
            }
        }
        // 74LS279: Quad !S-!R latch
        7279 => {
            // Latch 1: !R=1, !S1=2, !S2=3, Q=4
            eval_sr_latch(!p[2] || !p[3], !p[1], &mut state[0], &mut p[4]);
            // Latch 2: !R=5, !S=6, Q=7
            eval_sr_latch(!p[6], !p[5], &mut state[1], &mut p[7]);
            // Latch 3: Q=9, !R=10, !S1=11, !S2=12
            eval_sr_latch(!p[11] || !p[12], !p[10], &mut state[2], &mut p[9]);
            // Latch 4: Q=13, !R=14, !S=15
            eval_sr_latch(!p[15], !p[14], &mut state[3], &mut p[13]);
        }
        // 74LS174: Hex D FF with active-LOW CLR
        7174 => {
            let clr = p[1];
            let clk = p[9];
            let rising = !state[0] && clk;
            state[0] = clk;
            let d_pins = [3, 4, 6, 11, 13, 14];
            let q_pins = [2, 5, 7, 10, 12, 15];
            if !clr {
                for i in 0..6 {
                    state[1 + i] = false;
                }
            } else if rising {
                for i in 0..6 {
                    state[1 + i] = p[d_pins[i]];
                }
            }
            for i in 0..6 {
                p[q_pins[i]] = state[1 + i];
            }
        }
        // 74LS175: Quad D FF with active-LOW CLR and Q/!Q
        7175 => {
            let clr = p[1];
            let clk = p[9];
            let rising = !state[0] && clk;
            state[0] = clk;
            let d_pins = [4, 5, 12, 13];
            let q_pins = [2, 7, 10, 15];
            let nq_pins = [3, 6, 11, 14];
            if !clr {
                for i in 0..4 {
                    state[1 + i] = false;
                }
            } else if rising {
                for i in 0..4 {
                    state[1 + i] = p[d_pins[i]];
                }
            }
            for i in 0..4 {
                p[q_pins[i]] = state[1 + i];
                p[nq_pins[i]] = !state[1 + i];
            }
        }
        // 74LS273: Octal D FF with active-LOW CLR
        7273 => {
            let clr = p[1];
            let clk = p[11];
            let rising = !state[0] && clk;
            state[0] = clk;
            let d_pins = [3, 4, 7, 8, 13, 14, 17, 18];
            let q_pins = [2, 5, 6, 9, 12, 15, 16, 19];
            if !clr {
                for i in 0..8 {
                    state[1 + i] = false;
                }
            } else if rising {
                for i in 0..8 {
                    state[1 + i] = p[d_pins[i]];
                }
            }
            for i in 0..8 {
                p[q_pins[i]] = state[1 + i];
            }
        }
        // 74LS377: Octal D FF with active-LOW enable !G
        7377 => {
            let g = p[1];
            let clk = p[11];
            let rising = !state[0] && clk;
            state[0] = clk;
            let d_pins = [3, 4, 7, 8, 13, 14, 17, 18];
            let q_pins = [2, 5, 6, 9, 12, 15, 16, 19];
            if rising && !g {
                for i in 0..8 {
                    state[1 + i] = p[d_pins[i]];
                }
            }
            for i in 0..8 {
                p[q_pins[i]] = state[1 + i];
            }
        }
        // 74LS378: Hex D FF with active-LOW enable !G
        7378 => {
            let g = p[1];
            let clk = p[9];
            let rising = !state[0] && clk;
            state[0] = clk;
            let d_pins = [3, 4, 6, 11, 13, 14];
            let q_pins = [2, 5, 7, 10, 12, 15];
            if rising && !g {
                for i in 0..6 {
                    state[1 + i] = p[d_pins[i]];
                }
            }
            for i in 0..6 {
                p[q_pins[i]] = state[1 + i];
            }
        }
        // 74LS379: Quad D FF with active-LOW enable !G and Q/!Q
        7379 => {
            let g = p[1];
            let clk = p[9];
            let rising = !state[0] && clk;
            state[0] = clk;
            let d_pins = [4, 5, 12, 13];
            let q_pins = [2, 7, 10, 15];
            let nq_pins = [3, 6, 11, 14];
            if rising && !g {
                for i in 0..4 {
                    state[1 + i] = p[d_pins[i]];
                }
            }
            for i in 0..4 {
                p[q_pins[i]] = state[1 + i];
                p[nq_pins[i]] = !state[1 + i];
            }
        }
        // 74LS95B: 4-bit shift register (neg-edge CLK1=9 shift, CLK2=8 load; MODE=6)
        7095 => {
            let mode = p[6];
            let active_clk = if mode { p[8] } else { p[9] };
            let falling = state[15] && !active_clk;
            state[15] = active_clk;
            if falling {
                if mode {
                    state[1] = p[2]; // A
                    state[2] = p[3]; // B
                    state[3] = p[4]; // C
                    state[4] = p[5]; // D
                } else {
                    state[4] = state[3];
                    state[3] = state[2];
                    state[2] = state[1];
                    state[1] = p[1]; // SER
                }
            }
            p[13] = state[1]; // QA
            p[12] = state[2]; // QB
            p[11] = state[3]; // QC
            p[10] = state[4]; // QD
        }
        // 74LS164: 8-bit SIPO shift register (quirk: pin 7 GND & pin 14 VCC tagged 'E')
        7164 => {
            if !(p[14] && !p[7]) {
                for &pin in &[3, 4, 5, 6, 10, 11, 12, 13] {
                    p[pin] = false;
                }
                return;
            }
            let clr = p[9];
            let clk = p[8];
            let rising = !state[0] && clk;
            state[0] = clk;
            if !clr {
                state[1..=8].fill(false);
            } else if rising {
                for i in (2..=8).rev() {
                    state[i] = state[i - 1];
                }
                state[1] = p[1] && p[2];
            }
            for (i, &pin) in [3, 4, 5, 6, 10, 11, 12, 13].iter().enumerate() {
                p[pin] = state[1 + i];
            }
        }
        // 74LS165: 8-bit PISO shift register (async SH/!LD=1, pos-edge CLK=2, CLK_INH=15)
        7165 => {
            let sh_ld = p[1];
            let eff_clk = p[2] || p[15];
            let rising = !state[17] && eff_clk;
            state[17] = eff_clk;
            if !sh_ld {
                // Async parallel load A..H = 11,12,13,14,3,4,5,6
                let in_pins = [11, 12, 13, 14, 3, 4, 5, 6];
                for i in 0..8 {
                    state[18 + i] = p[in_pins[i]];
                }
            } else if rising {
                for i in (1..8).rev() {
                    state[18 + i] = state[18 + i - 1];
                }
                state[18] = p[10]; // SER
            }
            p[9] = state[25]; // QH
            p[7] = !state[25]; // !QH
        }
        // 74LS166: 8-bit PISO shift register (quirk: pin 8 GND & pin 16 VCC tagged 'E')
        7166 => {
            if !(p[16] && !p[8]) {
                p[13] = false;
                return;
            }
            let clr = p[9];
            let sh_ld = p[15];
            let eff_clk = p[7] || p[6]; // CLK=7, CLK_INH=6
            let rising = !state[0] && eff_clk;
            state[0] = eff_clk;
            if !clr {
                state[1..=8].fill(false);
            } else if rising {
                if !sh_ld {
                    // Sync parallel load A..H = 2,3,4,5,10,11,12,14
                    let in_pins = [2, 3, 4, 5, 10, 11, 12, 14];
                    for i in 0..8 {
                        state[1 + i] = p[in_pins[i]];
                    }
                } else {
                    for i in (2..=8).rev() {
                        state[i] = state[i - 1];
                    }
                    state[1] = p[1]; // SER
                }
            }
            p[13] = state[8]; // QH
        }
        // 74LS194A: 4-bit bidirectional universal shift register
        7194 => {
            let clr = p[1];
            let clk = p[11];
            let rising = !state[17] && clk;
            state[17] = clk;
            if !clr {
                state[1..=4].fill(false);
            } else if rising {
                match (p[10], p[9]) {
                    // (S1, S0)
                    (true, true) => {
                        // Parallel load A=3, B=4, C=5, D=6
                        state[1] = p[3];
                        state[2] = p[4];
                        state[3] = p[5];
                        state[4] = p[6];
                    }
                    (false, true) => {
                        // Shift right (QA -> QD), SR_SER=2
                        state[4] = state[3];
                        state[3] = state[2];
                        state[2] = state[1];
                        state[1] = p[2];
                    }
                    (true, false) => {
                        // Shift left (QD -> QA), SL_SER=7
                        state[1] = state[2];
                        state[2] = state[3];
                        state[3] = state[4];
                        state[4] = p[7];
                    }
                    (false, false) => {} // Hold
                }
            }
            p[15] = state[1]; // QA
            p[14] = state[2]; // QB
            p[13] = state[3]; // QC
            p[12] = state[4]; // QD
        }
        // 74LS195A: 4-bit parallel-access shift register
        7195 => {
            let clr = p[1];
            let clk = p[10];
            let rising = !state[17] && clk;
            state[17] = clk;
            if !clr {
                state[1..=4].fill(false);
            } else if rising {
                if !p[9] {
                    // Parallel load SH/!LD = L
                    state[1] = p[4];
                    state[2] = p[5];
                    state[3] = p[6];
                    state[4] = p[7];
                } else {
                    // Shift right with J(2) and !K(3) feeding QA
                    let old_qa = state[1];
                    state[4] = state[3];
                    state[3] = state[2];
                    state[2] = old_qa;
                    let j = p[2];
                    let k = !p[3];
                    state[1] = match (j, k) {
                        (false, false) => old_qa,
                        (false, true) => false,
                        (true, false) => true,
                        (true, true) => !old_qa,
                    };
                }
            }
            p[15] = state[1]; // QA
            p[14] = state[2]; // QB
            p[13] = state[3]; // QC
            p[12] = state[4]; // QD
            p[11] = !state[4]; // !QD
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_jk_ff(
    clk: bool,
    j: bool,
    k: bool,
    pre_n: bool,
    clr_n: bool,
    pos_edge: bool,
    state: &mut [bool; 48],
    clk_idx: usize,
    q_idx: usize,
) -> (bool, bool) {
    let edge = if pos_edge {
        !state[clk_idx] && clk
    } else {
        state[clk_idx] && !clk
    };
    state[clk_idx] = clk;

    if !pre_n && !clr_n {
        return (true, true);
    } else if !pre_n {
        state[q_idx] = true;
    } else if !clr_n {
        state[q_idx] = false;
    } else if edge {
        state[q_idx] = match (j, k) {
            (false, false) => state[q_idx],
            (false, true) => false,
            (true, false) => true,
            (true, true) => !state[q_idx],
        };
    }
    (state[q_idx], !state[q_idx])
}

#[allow(clippy::too_many_arguments)]
fn eval_d_ff(
    clk: bool,
    d: bool,
    pre_n: bool,
    clr_n: bool,
    state: &mut [bool; 48],
    clk_idx: usize,
    q_idx: usize,
) -> (bool, bool) {
    let rising = !state[clk_idx] && clk;
    state[clk_idx] = clk;

    if !pre_n && !clr_n {
        return (true, true);
    } else if !pre_n {
        state[q_idx] = true;
    } else if !clr_n {
        state[q_idx] = false;
    } else if rising {
        state[q_idx] = d;
    }
    (state[q_idx], !state[q_idx])
}

fn eval_sr_latch(set: bool, reset: bool, q_state: &mut bool, out_q: &mut bool) {
    match (set, reset) {
        (true, false) => *q_state = true,
        (false, true) => *q_state = false,
        (true, true) => {
            *out_q = true;
            return;
        }
        (false, false) => {}
    }
    *out_q = *q_state;
}
