/// Evaluation logic for all 21 asynchronous & synchronous counter chips.
/// `p` is 1-indexed (`p[1]..=p[N]`).
pub fn eval(menu_id: i32, p: &mut [bool; 25], state: &mut [bool; 48]) {
    match menu_id {
        // 74LS90: Mod-2 & Mod-5 ripple counter (CKA=14, CKB=1, R0=2&3, R9=6&7; QA=12, QB=9, QC=8, QD=11)
        7090 => {
            (p[12], p[9], p[8], p[11]) =
                eval_div2_divn(p[14], p[1], p[2] && p[3], p[6] && p[7], 5, state);
        }
        // 74LS92: Mod-2 & Mod-6 ripple counter (CKA=14, CKB=1, R0=6&7; QA=12, QB=9, QC=8, QD=11)
        7092 => {
            (p[12], p[9], p[8], p[11]) = eval_div2_divn(p[14], p[1], p[6] && p[7], false, 6, state);
        }
        // 74LS93: Mod-2 & Mod-8 ripple counter (CKA=14, CKB=1, R0=2&3; QA=12, QB=9, QC=8, QD=11)
        7093 => {
            (p[12], p[9], p[8], p[11]) = eval_div2_divn(p[14], p[1], p[2] && p[3], false, 8, state);
        }
        // 74LS290: Mod-2 & Mod-5 ripple counter (CKA=10, CKB=11, R0=12&13, R9=1&3; QA=9, QB=5, QC=4, QD=8)
        7290 => {
            (p[9], p[5], p[4], p[8]) =
                eval_div2_divn(p[10], p[11], p[12] && p[13], p[1] && p[3], 5, state);
        }
        // 74LS293: Mod-2 & Mod-8 ripple counter (CKA=10, CKB=11, R0=12&13; QA=9, QB=5, QC=4, QD=8)
        7293 => {
            (p[9], p[5], p[4], p[8]) =
                eval_div2_divn(p[10], p[11], p[12] && p[13], false, 8, state);
        }
        // 74LS196 (decade) & 74LS197 (binary): presettable ripple counters
        // 1=!LOAD, 2=QC, 3=C, 4=A, 5=QA, 6=CLK2, 8=CLK1, 9=QB, 10=B, 11=D, 12=QD, 13=!CLR
        7196 | 7197 => {
            let is_decade = menu_id == 7196;
            let clr_n = p[13];
            let load_n = p[1];
            let ck1 = p[8];
            let ck2 = p[6];
            let fall1 = state[15] && !ck1;
            let fall2 = state[16] && !ck2;
            state[15] = ck1;
            state[16] = ck2;

            let mut qa = state[0];
            let mut bcd = read_u8(&state[1..4]);
            if !clr_n {
                qa = false;
                bcd = 0;
            } else if !load_n {
                qa = p[4];
                bcd = (p[10] as u8) | ((p[3] as u8) << 1) | ((p[11] as u8) << 2);
            } else {
                if fall1 {
                    qa = !qa;
                }
                if fall2 {
                    if is_decade {
                        bcd = match bcd {
                            0 => 1,
                            1 => 2,
                            2 => 3,
                            3 => 4,
                            4 => 0,
                            5 => 6,
                            6 => 0,
                            _ => 0,
                        };
                    } else {
                        bcd = (bcd + 1) & 7;
                    }
                }
            }
            state[0] = qa;
            write_u8(&mut state[1..4], bcd);
            p[5] = qa;
            p[9] = (bcd & 1) != 0;
            p[2] = (bcd & 2) != 0;
            p[12] = (bcd & 4) != 0;
        }
        // 74LS390: Dual decade counter (div-2 & div-5)
        7390 => {
            // Half 1: CKA=1, CLR=2(H), QA=3, CKB=4, QB=5, QC=6, QD=7
            (p[3], p[5], p[6], p[7]) = eval_dual_div2_div5(p[1], p[4], p[2], &mut state[0..10]);
            // Half 2: CKA=15, CLR=14(H), QA=13, CKB=12, QB=11, QC=10, QD=9
            (p[13], p[11], p[10], p[9]) =
                eval_dual_div2_div5(p[15], p[12], p[14], &mut state[10..20]);
        }
        // 74LS393: Dual 4-bit binary ripple counter
        7393 => {
            // Half 1: CLK=1(neg), CLR=2(H), QA..QD = 3,4,5,6
            (p[3], p[4], p[5], p[6]) = eval_bin4_ripple(p[1], p[2], &mut state[0..6]);
            // Half 2: CLK=13(neg), CLR=12(H), QA..QD = 11,10,9,8
            (p[11], p[10], p[9], p[8]) = eval_bin4_ripple(p[13], p[12], &mut state[6..12]);
        }
        // 74LS490: Dual decade counter with CLR(H) and SET9(H)
        7490 => {
            // Half 1: CLK=1(neg), CLR=2(H), QA=3, SET9=4(H), QB=5, QC=6, QD=7
            (p[3], p[5], p[6], p[7]) = eval_decade490(p[1], p[2], p[4], &mut state[0..6]);
            // Half 2: CLK=15(neg), CLR=14(H), QA=13, SET9=12(H), QB=11, QC=10, QD=9
            (p[13], p[11], p[10], p[9]) = eval_decade490(p[15], p[14], p[12], &mut state[6..12]);
        }
        // 74LS160A, 74LS161A, 74LS162A, 74LS163A: Synchronous 4-bit counters
        7160..=7163 => {
            let is_decade = matches!(menu_id, 7160 | 7162);
            let sync_clr = matches!(menu_id, 7162 | 7163);
            let clr_n = p[1];
            let clk = p[2];
            let enp = p[7];
            let load_n = p[9];
            let ent = p[10];
            let rising = !state[17] && clk;
            state[17] = clk;

            let mut val = read_u8(&state[0..4]);
            if !sync_clr && !clr_n {
                val = 0;
            } else if rising {
                if sync_clr && !clr_n {
                    val = 0;
                } else if !load_n {
                    val = (p[3] as u8)
                        | ((p[4] as u8) << 1)
                        | ((p[5] as u8) << 2)
                        | ((p[6] as u8) << 3);
                } else if enp && ent {
                    if is_decade {
                        val = if val == 9 { 0 } else { (val + 1) & 0xF };
                    } else {
                        val = (val + 1) & 0xF;
                    }
                }
            }
            write_u8(&mut state[0..4], val);
            p[14] = (val & 1) != 0; // QA
            p[13] = (val & 2) != 0; // QB
            p[12] = (val & 4) != 0; // QC
            p[11] = (val & 8) != 0; // QD
            let tc = if is_decade { val == 9 } else { val == 15 };
            p[15] = tc && ent; // RCO
        }
        // 74LS168 (mod-10), 74LS169 (mod-16), 74LS669 (mod-16): Sync up/down counters
        7168 | 7169 | 7669 => {
            let is_decade = menu_id == 7168;
            let up = p[1]; // U/!D (H=Up, L=Down)
            let clk = p[2];
            let enp_n = p[7];
            let load_n = p[9];
            let ent_n = p[10];
            let rising = !state[17] && clk;
            state[17] = clk;

            let mut val = read_u8(&state[0..4]);
            if rising {
                if !load_n {
                    val = (p[3] as u8)
                        | ((p[4] as u8) << 1)
                        | ((p[5] as u8) << 2)
                        | ((p[6] as u8) << 3);
                } else if !enp_n && !ent_n {
                    if is_decade {
                        if up {
                            val = if val >= 9 { 0 } else { val + 1 };
                        } else {
                            val = if val == 0 { 9 } else { val - 1 };
                        }
                    } else if up {
                        val = (val + 1) & 0xF;
                    } else {
                        val = val.wrapping_sub(1) & 0xF;
                    }
                }
            }
            write_u8(&mut state[0..4], val);
            p[14] = (val & 1) != 0;
            p[13] = (val & 2) != 0;
            p[12] = (val & 4) != 0;
            p[11] = (val & 8) != 0;
            let max_v = if is_decade { 9 } else { 15 };
            let rco_active = !ent_n && ((up && val == max_v) || (!up && val == 0));
            p[15] = !rco_active; // !RCO active-LOW
        }
        // 74LS190 (mod-10) & 74LS191 (mod-16, quirk: pin 8 GND & pin 16 VCC tagged 'E')
        7190 | 7191 => {
            if menu_id == 7191 && !(p[16] && !p[8]) {
                for &pin in &[2, 3, 6, 7, 12, 13] {
                    p[pin] = false;
                }
                return;
            }
            let is_decade = menu_id == 7190;
            let cten_n = p[4];
            let down = p[5]; // D/!U (L=Up, H=Down)
            let load_n = p[11];
            let clk = p[14];
            let rising = !state[17] && clk;
            state[17] = clk;

            let mut val = read_u8(&state[0..4]);
            if !load_n {
                val = (p[15] as u8)
                    | ((p[1] as u8) << 1)
                    | ((p[10] as u8) << 2)
                    | ((p[9] as u8) << 3);
            } else if rising && !cten_n {
                if is_decade {
                    if !down {
                        val = if val >= 9 { 0 } else { val + 1 };
                    } else {
                        val = if val == 0 { 9 } else { val - 1 };
                    }
                } else if !down {
                    val = (val + 1) & 0xF;
                } else {
                    val = val.wrapping_sub(1) & 0xF;
                }
            }
            write_u8(&mut state[0..4], val);
            p[3] = (val & 1) != 0; // QA
            p[2] = (val & 2) != 0; // QB
            p[6] = (val & 4) != 0; // QC
            p[7] = (val & 8) != 0; // QD
            let max_v = if is_decade { 9 } else { 15 };
            let max_min = (!down && val == max_v) || (down && val == 0);
            p[12] = max_min; // MAX/MIN
            p[13] = !(max_min && !cten_n && !clk); // !RCO
        }
        // 74LS192 (BCD) & 74LS193 (mod-16): Dual-clock sync up/down counters
        7192 | 7193 => {
            let is_decade = menu_id == 7192;
            let down_clk = p[4];
            let up_clk = p[5];
            let load_n = p[11];
            let clr = p[14]; // active-HIGH

            let up_rise = !state[15] && up_clk;
            let down_rise = !state[16] && down_clk;
            state[15] = up_clk;
            state[16] = down_clk;

            let mut val = read_u8(&state[0..4]);
            if clr {
                val = 0;
            } else if !load_n {
                val = (p[15] as u8)
                    | ((p[1] as u8) << 1)
                    | ((p[10] as u8) << 2)
                    | ((p[9] as u8) << 3);
            } else if up_rise && down_clk {
                if is_decade {
                    val = if val >= 9 { 0 } else { val + 1 };
                } else {
                    val = (val + 1) & 0xF;
                }
            } else if down_rise && up_clk {
                if is_decade {
                    val = if val == 0 { 9 } else { val - 1 };
                } else {
                    val = val.wrapping_sub(1) & 0xF;
                }
            }
            write_u8(&mut state[0..4], val);
            p[3] = (val & 1) != 0; // QA
            p[2] = (val & 2) != 0; // QB
            p[6] = (val & 4) != 0; // QC
            p[7] = (val & 8) != 0; // QD
            let max_v = if is_decade { 9 } else { 15 };
            p[12] = !(val == max_v && !up_clk); // !CO
            p[13] = !(val == 0 && !down_clk); // !BO
        }
        _ => {}
    }
}

fn read_u8(bits: &[bool]) -> u8 {
    let mut v = 0u8;
    for (i, &b) in bits.iter().enumerate() {
        if b {
            v |= 1 << i;
        }
    }
    v
}

fn write_u8(bits: &mut [bool], val: u8) {
    for (i, b) in bits.iter_mut().enumerate() {
        *b = ((val >> i) & 1) != 0;
    }
}

fn eval_div2_divn(
    cka: bool,
    ckb: bool,
    r0: bool,
    r9: bool,
    div_b: u8,
    state: &mut [bool; 48],
) -> (bool, bool, bool, bool) {
    let fall_a = state[15] && !cka;
    let fall_b = state[16] && !ckb;
    state[15] = cka;
    state[16] = ckb;

    let mut qa = state[0];
    let mut b_cnt = read_u8(&state[1..4]);

    if r9 {
        qa = true;
        b_cnt = 4; // 1001 = 9 (QD=1, QC=0, QB=0, QA=1)
    } else if r0 {
        qa = false;
        b_cnt = 0;
    } else {
        if fall_a {
            qa = !qa;
        }
        if fall_b {
            b_cnt = match div_b {
                5 => {
                    if b_cnt >= 4 {
                        0
                    } else {
                        b_cnt + 1
                    }
                }
                6 => match b_cnt {
                    0 => 1,
                    1 => 2,
                    2 => 4,
                    4 => 5,
                    5 => 6,
                    _ => 0,
                },
                _ => (b_cnt + 1) & 7,
            };
        }
    }

    state[0] = qa;
    write_u8(&mut state[1..4], b_cnt);
    (qa, (b_cnt & 1) != 0, (b_cnt & 2) != 0, (b_cnt & 4) != 0)
}

fn eval_dual_div2_div5(
    cka: bool,
    ckb: bool,
    clr: bool,
    st: &mut [bool],
) -> (bool, bool, bool, bool) {
    let fall_a = st[4] && !cka;
    let fall_b = st[5] && !ckb;
    st[4] = cka;
    st[5] = ckb;

    let mut qa = st[0];
    let mut b_cnt = read_u8(&st[1..4]);
    if clr {
        qa = false;
        b_cnt = 0;
    } else {
        if fall_a {
            qa = !qa;
        }
        if fall_b {
            b_cnt = if b_cnt >= 4 { 0 } else { b_cnt + 1 };
        }
    }
    st[0] = qa;
    write_u8(&mut st[1..4], b_cnt);
    (qa, (b_cnt & 1) != 0, (b_cnt & 2) != 0, (b_cnt & 4) != 0)
}

fn eval_bin4_ripple(clk: bool, clr: bool, st: &mut [bool]) -> (bool, bool, bool, bool) {
    let fall = st[4] && !clk;
    st[4] = clk;
    let mut val = read_u8(&st[0..4]);
    if clr {
        val = 0;
    } else if fall {
        val = (val + 1) & 0xF;
    }
    write_u8(&mut st[0..4], val);
    (
        (val & 1) != 0,
        (val & 2) != 0,
        (val & 4) != 0,
        (val & 8) != 0,
    )
}

fn eval_decade490(clk: bool, clr: bool, set9: bool, st: &mut [bool]) -> (bool, bool, bool, bool) {
    let fall = st[4] && !clk;
    st[4] = clk;
    let mut val = read_u8(&st[0..4]);
    if set9 {
        val = 9;
    } else if clr {
        val = 0;
    } else if fall {
        val = if val >= 9 { 0 } else { val + 1 };
    }
    write_u8(&mut st[0..4], val);
    (
        (val & 1) != 0,
        (val & 2) != 0,
        (val & 4) != 0,
        (val & 8) != 0,
    )
}
