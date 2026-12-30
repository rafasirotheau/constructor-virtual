use std::collections::HashSet;

use constructor_virtual::chips::catalog::{find_spec, ALL_CHIPS};
use constructor_virtual::chips::ChipInstance;
use constructor_virtual::io::circuit_file::{parse_workspace, serialize_workspace, LoadError};
use constructor_virtual::model::board::{Board, BoardKind, PlaState};
use constructor_virtual::model::wire::Cable;
use constructor_virtual::model::{ColorRef, LogicState, PortRef};
use constructor_virtual::sim::Workspace;

#[test]
fn test_all_88_chips_catalog_integrity() {
    assert_eq!(ALL_CHIPS.len(), 88, "Must contain exactly 88 TTL chips");
    let mut ids = HashSet::new();
    for spec in ALL_CHIPS {
        assert!(
            ids.insert(spec.menu_id),
            "Duplicate menu_id {}",
            spec.menu_id
        );
        assert_eq!(
            spec.pinout.len(),
            spec.num_pins,
            "Pinout length mismatch for {}",
            spec.part_name
        );
        assert!(
            matches!(spec.num_pins, 14 | 16 | 20 | 24),
            "Unexpected pin count {} for {}",
            spec.num_pins,
            spec.part_name
        );
        for ch in spec.pinout.chars() {
            assert!(
                matches!(ch, 'E' | 'S' | 'V' | 'G' | 'F' | 'N'),
                "Invalid pinout char '{}' in {}",
                ch,
                spec.part_name
            );
        }
        assert!(ChipInstance::new(spec.menu_id).is_some());
    }

    // Verify silkscreen formatting rule (§6.1)
    assert_eq!(find_spec(7000).unwrap().silkscreen(), "74LS00");
    assert_eq!(find_spec(7008).unwrap().silkscreen(), "74LS08");
    assert_eq!(find_spec(7010).unwrap().silkscreen(), "74LS10");
    assert_eq!(find_spec(7181).unwrap().silkscreen(), "74LS181");
    assert_eq!(find_spec(7669).unwrap().silkscreen(), "74LS669");

    // Verify the 4-chip missing 'V'/'G' pinout quirk (§6.2)
    assert_eq!(find_spec(7083).unwrap().pinout, "ESEEESEESEEEESSE");
    assert_eq!(find_spec(7164).unwrap().pinout, "EESSSSEEESSSSE");
    assert_eq!(find_spec(7166).unwrap().pinout, "EEEEEEEEEEEESEEE");
    assert_eq!(find_spec(7191).unwrap().pinout, "ESSEESSEEEESSEEE");

    // Verify 7447 vs 74247 pin 4 difference (§6.2)
    assert_eq!(find_spec(7047).unwrap().pinout, "EEESEEEGSSSSSSSV");
    assert_eq!(find_spec(7247).unwrap().pinout, "EEEEEEEGSSSSSSSV");
}

fn wire_ports(ws: &mut Workspace, a: PortRef, b: PortRef) -> bool {
    let start = ws.board_by_id(a.board_id).unwrap().port_center(a.port_idx);
    let cable = Cable::start_new(start, a.board_id, a.port_idx, ColorRef::DEFAULT_BLUE);
    ws.connect_wire_checked(cable, b).is_ok()
}

#[test]
fn test_short_circuit_and_bus_contention_guards() {
    let mut ws = Workspace::default();
    let proto_id = ws.add_board(BoardKind::Protoboard);

    // Connecting Vcc directly to GND on DC supply must be rejected
    assert!(!wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 0
        }, // Vcc
        PortRef {
            board_id: 0,
            port_idx: 4
        }, // GND
    ));

    // Connecting two holes on the same protoboard strip (same net) must be rejected
    assert!(!wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(0, 0)
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(0, 1)
        },
    ));

    // Connecting Vcc to strip 0 and GND to strip 1 succeeds, then bridging strip 0 to strip 1 fails!
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 0
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(0, 0)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 4
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(1, 0)
        },
    ));
    assert!(!wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(0, 1)
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(1, 1)
        },
    ));
}

#[test]
fn test_7400_nand_full_circuit_simulation_and_file_roundtrip() {
    let mut ws = Workspace::default();
    let proto_id = ws.add_board(BoardKind::Protoboard);
    let sw_id = ws.add_board(BoardKind::Interruptores);
    let led_id = ws.add_board(BoardKind::Leds);

    // Mount 74LS00 at column 10 on protoboard
    let chip_idx = ws.add_chip(7000).unwrap();
    let snapped = Workspace::snapped_chip_pos(ws.board_by_id(proto_id).unwrap(), 10);
    ws.chips[chip_idx].x = snapped.0;
    ws.chips[chip_idx].y = snapped.1;
    assert!(ws.try_mount_chip_checked(chip_idx).is_ok());
    assert_eq!(ws.chips[chip_idx].protoboard_id, proto_id);
    assert_eq!(ws.chips[chip_idx].mounted_col, Some(10));

    // Wire DC Vcc -> Proto upper rail (port 640), DC GND -> Proto lower rail (port 700)
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 0
        },
        PortRef {
            board_id: proto_id,
            port_idx: 640
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 4
        },
        PortRef {
            board_id: proto_id,
            port_idx: 700
        },
    ));

    // Power 74LS00: Pin 14 (top col 10 -> upper row 3) to Vcc rail, Pin 7 (bot col 16 -> lower row 1) to GND rail
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 641
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(10, 3)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 701
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(16, 1)
        },
    ));

    // Power Interruptores (port 24 Vcc, port 25 GND) and LEDs (port 8 GND)
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 642
        },
        PortRef {
            board_id: sw_id,
            port_idx: 24
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 702
        },
        PortRef {
            board_id: sw_id,
            port_idx: 25
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 703
        },
        PortRef {
            board_id: led_id,
            port_idx: 8
        },
    ));

    // Wire Switch 0 -> 7400 Pin 1 (lower col 10), Switch 1 -> 7400 Pin 2 (lower col 11)
    // Wire 7400 Pin 3 (lower col 12) -> LED 0 (port 0)
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: sw_id,
            port_idx: 0
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(10, 2)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: sw_id,
            port_idx: 3
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(11, 2)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(12, 2)
        },
        PortRef {
            board_id: led_id,
            port_idx: 0
        },
    ));

    // Power OFF: LED must be off
    assert!(!ws.board_by_id(led_id).unwrap().is_led_lit(0));

    // Power ON: Sw0=0, Sw1=0 -> NAND(0,0) = 1 -> LED 0 LIT
    assert!(!ws.toggle_power());
    assert!(ws.board_by_id(led_id).unwrap().is_led_lit(0));

    // Sw0=1, Sw1=0 -> NAND(1,0) = 1 -> LED 0 LIT
    ws.board_by_id_mut(sw_id).unwrap().switches[0] = true;
    ws.run_simulation();
    assert!(ws.board_by_id(led_id).unwrap().is_led_lit(0));

    // Sw0=1, Sw1=1 -> NAND(1,1) = 0 -> LED 0 OFF
    ws.board_by_id_mut(sw_id).unwrap().switches[1] = true;
    ws.run_simulation();
    assert!(!ws.board_by_id(led_id).unwrap().is_led_lit(0));

    // Test Version 0.9.7 serialization & parsing roundtrip
    let serialized = serialize_workspace(&ws);
    assert!(serialized.starts_with("Version 0.9.7\n"));
    let mut reloaded = parse_workspace(&serialized).expect("round-trip parse must succeed");
    assert_eq!(reloaded.boards.len(), ws.boards.len());
    assert_eq!(reloaded.wires.len(), ws.wires.len());
    assert_eq!(reloaded.chips.len(), 1);
    assert_eq!(reloaded.chips[0].protoboard_id, proto_id);
    assert_eq!(reloaded.chips[0].mounted_col, Some(10));

    // Verify reloaded circuit simulates identically
    reloaded.toggle_power();
    assert!(reloaded.board_by_id(led_id).unwrap().is_led_lit(0));
    reloaded.board_by_id_mut(sw_id).unwrap().switches[0] = true;
    reloaded.board_by_id_mut(sw_id).unwrap().switches[1] = true;
    reloaded.run_simulation();
    assert!(!reloaded.board_by_id(led_id).unwrap().is_led_lit(0));

    // Verify wrong version rejection (§7.1 & §9 #19)
    assert_eq!(
        parse_workspace("Version 1.0.0\n0\n").unwrap_err(),
        LoadError::WrongVersion
    );
}

#[test]
fn test_wire_interior_segments_reshape_and_board_shift() {
    let mut cable = Cable::start_new((100, 100), 1, 0, ColorRef::DEFAULT_BLUE);
    cable.update_creation((200, 160));
    cable.board_id_b = 2;
    cable.port_idx_b = Some(0);

    // Midpoint vertical segment V2-V3 is at x=150, y in [100..160]
    assert_eq!(cable.hit_test_interior(150, 130), Some(2));
    // Reshape V2-V3 horizontally to x=170 while keeping V0=(100,100) and V5=(200,160) anchored
    cable.reshape_segment(2, (170, 130));
    assert_eq!(cable.v[0], (100, 100));
    assert_eq!(cable.v[5], (200, 160));
    assert_eq!(cable.v[2].0, 170);
    assert_eq!(cable.v[3].0, 170);

    // Shifting board 1 by (+20, +10) moves V0 to (120, 110) while keeping V5 fixed
    cable.shift_for_board(1, 20, 10);
    assert_eq!(cable.v[0], (120, 110));
    assert_eq!(cable.v[5], (200, 160));

    // Chamfered polyline produces valid points starting at V0 and ending at V5
    let pts = cable.chamfered_points();
    assert!(pts.len() >= 2);
    assert_eq!(pts[0], (120.0, 110.0));
    assert_eq!(*pts.last().unwrap(), (200.0, 160.0));
}

#[test]
fn test_quirk_7483_and_alu_and_parity_and_decade_counter() {
    // 74LS83A 4-bit adder: 5 + 7 + 1 = 13 (1101, C4=0)
    let mut c83 = ChipInstance::new(7083).unwrap();
    let mut p = [false; 25];
    p[5] = true; // Vcc (tagged 'E' quirk)
    p[12] = false; // GND (tagged 'E' quirk)
                   // A = 5 (0101): A1=10, A2=8, A3=3, A4=1
    p[10] = true;
    p[8] = false;
    p[3] = true;
    p[1] = false;
    // B = 7 (0111): B1=11, B2=7, B3=4, B4=16
    p[11] = true;
    p[7] = true;
    p[4] = true;
    p[16] = false;
    p[13] = true; // C0 = 1
    c83.evaluate_logic(&mut p);
    let sum = (p[9] as u8)
        | ((p[6] as u8) << 1)
        | ((p[2] as u8) << 2)
        | ((p[15] as u8) << 3)
        | ((p[14] as u8) << 4);
    assert_eq!(sum, 13);

    // 74LS181 4-bit ALU: A=6 + B=3 with M=L, S=1001 (9), Cn=H (no carry in) -> F=9
    let mut alu = ChipInstance::new(7181).unwrap();
    let mut pa = [false; 25];
    // A = 6 (0110): A0=2, A1=23, A2=21, A3=19
    pa[23] = true;
    pa[21] = true;
    // B = 3 (0011): B0=1, B1=22, B2=20, B3=18
    pa[1] = true;
    pa[22] = true;
    // S = 9 (1001): S0=6, S1=5, S2=4, S3=3
    pa[6] = true;
    pa[3] = true;
    pa[8] = false; // M = L (Arithmetic)
    pa[7] = true; // Cn = H (active-LOW carry in = 0)
    alu.evaluate_logic(&mut pa);
    let f = (pa[9] as u8) | ((pa[10] as u8) << 1) | ((pa[11] as u8) << 2) | ((pa[13] as u8) << 3);
    assert_eq!(f, 9);

    // 74LS280 9-bit parity generator
    let mut par = ChipInstance::new(7280).unwrap();
    let mut pp = [false; 25];
    pp[8] = true;
    pp[9] = true;
    pp[10] = true; // 3 ones -> odd
    par.evaluate_logic(&mut pp);
    assert!(!pp[5] && pp[6]); // SumEven=0, SumOdd=1

    // 74LS73A power-ON reset sets Q=0, !Q=1
    let c73 = ChipInstance::new(7073).unwrap();
    assert!(!c73.pin_values[12] && c73.pin_values[13]);
    assert!(!c73.pin_values[9] && c73.pin_values[8]);

    // 74LS90 BCD decade counter (QA wired to CKB) counts 0..9 then wraps to 0
    let mut c90 = ChipInstance::new(7090).unwrap();
    let mut p90 = [false; 25];
    for expected in 1..=10u8 {
        p90[14] = true; // CKA high
        p90[1] = p90[12]; // CKB = QA
        c90.evaluate_logic(&mut p90);
        p90[14] = false; // falling edge on CKA
        c90.evaluate_logic(&mut p90);
        p90[1] = p90[12]; // propagate QA -> CKB
        c90.evaluate_logic(&mut p90);
        let q = (p90[12] as u8)
            | ((p90[9] as u8) << 1)
            | ((p90[8] as u8) << 2)
            | ((p90[11] as u8) << 3);
        assert_eq!(q, expected % 10);
    }
}

#[test]
fn test_original_binary_export_7485_comparator_exact_compatibility() {
    // Exact circuit exported by original Windows binary (Version 0.9.7):
    // 74LS85 4-bit comparator wired to switches (board 5), LEDs (board 4), protoboard (board 3), DC supply (board 1).
    let original_export = r#"Version 0.9.7
5
 4 10 175 77 128 0 1
 5 80 400 206 81 2 2
 0 110 110 877 276 8 3
 3 735 23 203 58 140 4
 1 187 442 206 81 149 5
 0
23
 255 5 71 189 71 189 71 124 71 124 163 124 163 124 0 1 0 3
 255 5 930 124 930 124 1001 124 1001 358 930 358 930 358 0 3 0 3
 0 5 71 288 71 288 71 371 71 371 163 371 163 371 0 1 0 3
 0 5 176 371 176 371 176 511 176 511 202 511 202 511 0 3 0 5
 255 5 189 358 189 358 189 453 189 453 202 453 202 453 0 3 0 5
 0 5 930 371 930 371 1015 371 1015 137 930 137 930 137 0 3 0 3
 0 5 748 137 748 137 748 60 748 60 746 60 746 60 0 3 0 4
 16711680 5 376 453 376 398 570 398 570 106 501 106 501 176 0 5 0 3
 16711680 5 357 453 357 408 588 408 588 97 475 97 475 176 0 5 0 3
 16711680 5 338 453 338 418 605 418 605 87 462 87 462 176 0 5 0 3
 16711680 5 319 453 319 453 319 98 436 98 436 176 436 176 0 5 0 3
 32768 5 243 453 243 453 243 389 423 389 423 319 423 319 0 5 0 3
 32768 5 300 453 300 453 300 76 514 76 514 176 514 176 0 5 0 3
 32768 5 281 453 281 453 281 61 488 61 488 176 488 176 0 5 0 3
 32768 5 262 453 262 453 262 45 449 45 449 176 449 176 0 5 0 3
 255 5 423 176 423 176 423 176 423 124 423 124 423 124 0 3 0 3
 1052688 5 514 319 514 319 514 319 514 371 514 371 514 371 0 3 0 3
 33023 5 501 319 501 319 501 427 921 427 921 67 921 67 0 3 0 4
 33023 5 488 319 488 319 488 437 901 437 901 67 901 67 0 3 0 4
 33023 5 475 319 475 319 475 447 881 447 881 67 881 67 0 3 0 4
 255 5 449 319 449 319 449 319 449 358 449 358 449 358 0 3 0 3
 1052688 5 436 319 436 319 436 319 436 371 436 371 436 371 0 3 0 3
 1052688 5 462 319 462 319 462 319 462 371 462 371 462 371 0 3 0 3
1
 7085 1 16 417 228 5 0 0 0 3
"#;

    let mut ws = parse_workspace(original_export).expect("original export must parse");
    // Every single wire endpoint must resolve cleanly
    for (idx, w) in ws.wires.iter().enumerate() {
        assert!(w.port_idx_a.is_some(), "Wire {idx} endpoint A unresolved");
        assert!(w.port_idx_b.is_some(), "Wire {idx} endpoint B unresolved");
    }
    assert_eq!(ws.chips[0].mounted_col, Some(22));

    // Verify Vcc and GND are on distinct nets (no rail aliasing!)
    let dc = ws.board_by_id(1).unwrap();
    assert_ne!(dc.ports[0].net_id, dc.ports[4].net_id);
    assert_eq!(
        dc.ports[0].net_type,
        constructor_virtual::model::PortType::Vcc
    );
    assert_eq!(
        dc.ports[4].net_type,
        constructor_virtual::model::PortType::Gnd
    );

    // Power ON: all switches 0 -> A=0, B=0 -> A=B (LED 6) LIT, A>B (LED 5) OFF, A<B (LED 7) OFF
    assert!(!ws.toggle_power());
    let leds = ws.board_by_id(4).unwrap();
    assert!(!leds.is_led_lit(5), "A>B should be OFF when A==B");
    assert!(leds.is_led_lit(6), "A=B should be ON when A==B");
    assert!(!leds.is_led_lit(7), "A<B should be OFF when A==B");

    // Set Sw4=1 (A3=1 -> A=8, B=0) -> A>B (LED 5) LIT
    ws.board_by_id_mut(5).unwrap().switches[4] = true;
    ws.run_simulation();
    let leds = ws.board_by_id(4).unwrap();
    assert!(leds.is_led_lit(5), "A>B should be ON when A > B");
    assert!(!leds.is_led_lit(6), "A=B should be OFF when A > B");
    assert!(!leds.is_led_lit(7), "A<B should be OFF when A > B");

    // Set Sw4=0, Sw0=1 (B3=1 -> A=0, B=8) -> A<B (LED 7) LIT
    ws.board_by_id_mut(5).unwrap().switches[4] = false;
    ws.board_by_id_mut(5).unwrap().switches[0] = true;
    ws.run_simulation();
    let leds = ws.board_by_id(4).unwrap();
    assert!(!leds.is_led_lit(5), "A>B should be OFF when A < B");
    assert!(!leds.is_led_lit(6), "A=B should be OFF when A < B");
    assert!(leds.is_led_lit(7), "A<B should be ON when A < B");

    // Power OFF, remove Vcc wire (index 0: DC Vcc -> Protoboard top rail), and re-add it!
    ws.toggle_power();
    let vcc_a = PortRef {
        board_id: ws.wires[0].board_id_a,
        port_idx: ws.wires[0].port_idx_a.unwrap(),
    };
    let vcc_b = PortRef {
        board_id: ws.wires[0].board_id_b,
        port_idx: ws.wires[0].port_idx_b.unwrap(),
    };
    ws.remove_wire(0);
    assert!(
        wire_ports(&mut ws, vcc_a, vcc_b),
        "Re-attaching Vcc wire from DC supply to protoboard must succeed"
    );
    ws.toggle_power();
    assert!(ws.board_by_id(4).unwrap().is_led_lit(7));
}

#[test]
fn test_l10n_pt_br_en_and_es_complete_for_all_88_chips() {
    use constructor_virtual::i18n::{chip_menu_label, tr, Language};

    assert_eq!(Language::default(), Language::PtBr);
    assert_eq!(Language::ALL.len(), 3);
    assert_ne!(tr(Language::PtBr).menu_boards, tr(Language::En).menu_boards);
    assert_ne!(tr(Language::En).menu_boards, tr(Language::Es).menu_boards);
    assert_ne!(tr(Language::PtBr).app_title, tr(Language::En).app_title);

    for spec in ALL_CHIPS {
        for lang in Language::ALL {
            let lbl = chip_menu_label(spec.menu_id, lang)
                .unwrap_or_else(|| panic!("Missing {:?} label for {}", lang, spec.menu_id));
            assert!(!lbl.is_empty());
        }
    }
}

#[test]
fn test_detailed_rejection_reasons_and_strip_pin_inspection() {
    use constructor_virtual::model::PortType;
    use constructor_virtual::sim::ConnectRejectReason;

    let mut ws = Workspace::default();
    let proto_id = ws.add_board(BoardKind::Protoboard);

    // Vcc <-> GND must return DriverContention(Vcc, Gnd)
    assert_eq!(
        ws.check_connect_ports(
            PortRef {
                board_id: 0,
                port_idx: 0
            },
            PortRef {
                board_id: 0,
                port_idx: 4
            },
        ),
        Err(ConnectRejectReason::DriverContention(
            PortType::Vcc,
            PortType::Gnd
        ))
    );

    // Two holes on the same protoboard strip must return SameNet
    assert_eq!(
        ws.check_connect_ports(
            PortRef {
                board_id: proto_id,
                port_idx: Board::protoboard_upper_port(5, 0)
            },
            PortRef {
                board_id: proto_id,
                port_idx: Board::protoboard_upper_port(5, 3)
            },
        ),
        Err(ConnectRejectReason::SameNet)
    );

    // Mount 74LS00 at col 10 and verify strip pin inspection on row A (top) and row J (bottom)
    let cidx = ws.add_chip(7000).unwrap();
    let snapped = Workspace::snapped_chip_pos(ws.board_by_id(proto_id).unwrap(), 10);
    ws.chips[cidx].x = snapped.0;
    ws.chips[cidx].y = snapped.1;
    assert!(ws.try_mount_chip_checked(cidx).is_ok());

    // Upper col 10 row A (row 0) shares strip with 74LS00 Pin 14 (Vcc)
    let top_insp = ws
        .chip_pin_on_proto_strip(PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(10, 0),
        })
        .expect("must detect 74LS00 pin 14");
    assert_eq!(top_insp, (cidx, 14, PortType::Vcc));

    // Lower col 10 row J (row 4) shares strip with 74LS00 Pin 1 (Input)
    let bot_insp = ws
        .chip_pin_on_proto_strip(PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(10, 4),
        })
        .expect("must detect 74LS00 pin 1");
    assert_eq!(bot_insp, (cidx, 1, PortType::Input));
}

#[test]
fn test_all_88_chips_have_valid_internal_pinout_diagrams() {
    use constructor_virtual::chips::pinouts::pinout_info;

    let mut gate_diagram_count = 0;
    for spec in ALL_CHIPS {
        let info = pinout_info(spec.menu_id).unwrap_or_else(|| {
            panic!(
                "Missing pinout_info for {} ({})",
                spec.part_name, spec.menu_id
            )
        });
        assert_eq!(
            info.pins.len(),
            spec.num_pins,
            "Pin name count mismatch for {}",
            spec.part_name
        );
        if !info.gates.is_empty() {
            gate_diagram_count += 1;
            for gate in info.gates {
                assert!(gate.output >= 1 && gate.output <= spec.num_pins);
                assert!(!gate.inputs.is_empty());
                for &in_pin in gate.inputs {
                    assert!(in_pin >= 1 && in_pin <= spec.num_pins);
                }
            }
        }
    }
    assert_eq!(
        gate_diagram_count, 18,
        "All 18 basic gate ICs must have internal gate schematics"
    );
}

#[test]
fn test_channel_renaming_and_cross_reference_exports() {
    use constructor_virtual::i18n::Language;
    use constructor_virtual::io::cross_ref::{
        build_cross_reference, export_csv, export_excel_xls, export_markdown,
    };

    let mut ws = Workspace::default();
    let proto_id = ws.add_board(BoardKind::Protoboard);
    let sw_id = ws.add_board(BoardKind::Interruptores);
    let led_id = ws.add_board(BoardKind::Leds);

    // Verify default channel labels are MSB-left -> LSB-right (E7..E0, 7..0)
    assert_eq!(ws.board_by_id(sw_id).unwrap().channel_labels[0], "E7");
    assert_eq!(ws.board_by_id(sw_id).unwrap().channel_labels[7], "E0");
    assert_eq!(ws.board_by_id(led_id).unwrap().channel_labels[0], "7");
    assert_eq!(ws.board_by_id(led_id).unwrap().channel_labels[7], "0");

    // Mount two ICs: 74LS86 (col 10) and 74LS08 (col 25) to verify separated CI × Protoboard & CI × CI tables
    let c86 = ws.add_chip(7086).unwrap();
    let p86 = Workspace::snapped_chip_pos(ws.board_by_id(proto_id).unwrap(), 10);
    ws.chips[c86].x = p86.0;
    ws.chips[c86].y = p86.1;
    assert!(ws.try_mount_chip_checked(c86).is_ok());

    let c08 = ws.add_chip(7008).unwrap();
    let p08 = Workspace::snapped_chip_pos(ws.board_by_id(proto_id).unwrap(), 25);
    ws.chips[c08].x = p08.0;
    ws.chips[c08].y = p08.1;
    assert!(ws.try_mount_chip_checked(c08).is_ok());

    // Power rail: DC Vcc -> top rail (port 640), DC GND -> bottom rail (port 760)
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 0
        },
        PortRef {
            board_id: proto_id,
            port_idx: 640
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 4
        },
        PortRef {
            board_id: proto_id,
            port_idx: 760
        },
    ));
    // Connect both chips' Pin 14 (Vcc), Pin 7 (GND), AND tie unused input Pin 4 (2A) on both chips to Vcc
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 641
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(10, 0)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 642
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(25, 0)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 643
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(13, 4)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 644
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(28, 4)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 761
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(16, 4)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: 762
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(31, 4)
        },
    ));

    // Wire rightmost switch (index 7 = E0) -> 74LS86 Pin 1 -> 74LS08 Pin 1 (shared signal net!)
    // Wire 74LS86 Pin 3 (1Y) -> rightmost LED (index 7 = 0)
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: sw_id,
            port_idx: 7 * 3
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(10, 4)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(10, 3)
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(25, 3)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(12, 4)
        },
        PortRef {
            board_id: led_id,
            port_idx: 7
        },
    ));

    let report = build_cross_reference(&ws, Language::PtBr);
    assert_eq!(report.ci_proto.len(), 2);

    // CI × Protoboard table must NOT be polluted by inter-IC pins or power-rail ties!
    let t86 = &report.ci_proto[0];
    assert_eq!(t86.chip_ref, "74LS86");
    assert_eq!(t86.rows[0].proto_name, "SWITCH (E0)");
    assert_eq!(t86.rows[2].proto_name, "LED (0)");
    assert_eq!(t86.rows[3].proto_name, "VCC"); // unused input tied to Vcc -> clean "VCC", no pin list!
    assert_eq!(t86.rows[6].proto_name, "FONTE GND");
    assert_eq!(t86.rows[13].proto_name, "FONTE VCC"); // clean "FONTE VCC", no pin list!

    // Dedicated CI × CI table must contain ONLY the signal link (74LS86 P1 ↔ 74LS08 P1), NOT Vcc/GND ties
    assert_eq!(report.ci_ci.len(), 1);
    assert_eq!(report.ci_ci[0].from_ci, "74LS86");
    assert_eq!(report.ci_ci[0].from_terminal, 1);
    assert_eq!(report.ci_ci[0].to_ci, "74LS08");
    assert_eq!(report.ci_ci[0].to_terminal, 1);

    // Verify all 3 export formats include both CI × Protoboard and CI × CI tables
    let csv = export_csv(&report, Language::PtBr);
    assert!(csv.contains("CI: 74LS86") && csv.contains("CI ORIGEM") && csv.contains("SWITCH (E0)"));

    let report_en = build_cross_reference(&ws, Language::En);
    let md_en = export_markdown(&report_en, Language::En);
    assert!(md_en.contains("# IC × BREADBOARD") && md_en.contains("# IC × IC"));
    assert!(md_en.contains("**POWER VCC**") && md_en.contains("**POWER GND**"));

    let xls = export_excel_xls(&report, Language::PtBr);
    assert!(xls.contains("ss:Name=\"CI x Protoboard\"") && xls.contains("ss:Name=\"CI x CI\""));
}

#[test]
fn test_dynamic_quick_wire_color_palette_cap_and_pinned_red_black() {
    use constructor_virtual::ui::ConstructorApp;

    let mut app = ConstructorApp::default();
    // Starts empty (only Red & Black are shown by default)
    assert!(app.recent_wire_colors.is_empty());

    // Red and Black are pinned and must never be duplicated in recent_wire_colors
    app.record_used_wire_color(ColorRef::from_rgb(255, 0, 0));
    app.record_used_wire_color(ColorRef::from_rgb(0, 0, 0));
    assert!(app.recent_wire_colors.is_empty());

    // Add 6 distinct colors -> all 6 stored (8 total with Red & Black)
    let colors = [
        ColorRef::from_rgb(0, 0, 255),
        ColorRef::from_rgb(0, 160, 0),
        ColorRef::from_rgb(255, 140, 0),
        ColorRef::from_rgb(235, 200, 0),
        ColorRef::from_rgb(150, 40, 210),
        ColorRef::from_rgb(0, 180, 180),
    ];
    for c in colors {
        app.record_used_wire_color(c);
    }
    assert_eq!(app.recent_wire_colors.len(), 6);

    // Re-using an already-present color keeps count at 6 without duplicating
    app.record_used_wire_color(colors[2]);
    assert_eq!(app.recent_wire_colors.len(), 6);

    // Adding a 7th distinct color evicts the oldest (colors[0]) so max remains 6 (+ Red & Black = 8)
    let seventh = ColorRef::from_rgb(255, 105, 180);
    app.record_used_wire_color(seventh);
    assert_eq!(app.recent_wire_colors.len(), 6);
    assert!(!app.recent_wire_colors.contains(&colors[0]));
    assert_eq!(*app.recent_wire_colors.last().unwrap(), seventh);

    // Removing all wires of a color prunes it from the dynamic list on sync_recent_wire_colors()
    let proto_id = app.workspace.add_board(BoardKind::Protoboard);
    let teal = ColorRef::from_rgb(0, 128, 128);
    let a = PortRef {
        board_id: proto_id,
        port_idx: Board::protoboard_upper_port(0, 0),
    };
    let b = PortRef {
        board_id: proto_id,
        port_idx: Board::protoboard_upper_port(1, 0),
    };
    let start = app
        .workspace
        .board_by_id(proto_id)
        .unwrap()
        .port_center(a.port_idx);
    let cable = Cable::start_new(start, proto_id, a.port_idx, teal);
    assert!(app.workspace.connect_wire_checked(cable, b).is_ok());
    app.record_used_wire_color(teal);
    app.sync_recent_wire_colors();
    assert_eq!(app.recent_wire_colors, vec![teal]);

    // Remove the only teal wire -> teal must be removed from dynamic list immediately
    app.workspace.remove_wire(0);
    app.sync_recent_wire_colors();
    assert!(app.recent_wire_colors.is_empty());
}

#[test]
fn test_feedback_oscillation_hits_1000_iteration_limit() {
    let mut ws = Workspace::default();
    let proto_id = ws.add_board(BoardKind::Protoboard);
    let chip_idx = ws.add_chip(7004).unwrap(); // 74LS04 Hex NOT
    let snapped = Workspace::snapped_chip_pos(ws.board_by_id(proto_id).unwrap(), 5);
    ws.chips[chip_idx].x = snapped.0;
    ws.chips[chip_idx].y = snapped.1;
    assert!(ws.try_mount_chip_checked(chip_idx).is_ok());

    // Power 7404: pin 14 (upper col 5), pin 7 (lower col 11)
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 0
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_upper_port(5, 3)
        },
    ));
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: 0,
            port_idx: 4
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(11, 1)
        },
    ));
    // Connect inverter output Pin 2 (lower col 6) back to input Pin 1 (lower col 5) -> oscillation!
    assert!(wire_ports(
        &mut ws,
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(6, 2)
        },
        PortRef {
            board_id: proto_id,
            port_idx: Board::protoboard_lower_port(5, 2)
        },
    ));

    let hit_limit = ws.toggle_power();
    assert!(
        hit_limit,
        "Self-inverted ring oscillator must hit 1000-iteration limit"
    );
}

#[test]
fn test_7447_vs_74247_tails_and_sequential_chips() {
    // 7447 vs 74247 digit 6: 7447 has no top tail (segment a=pin13 active-LOW -> true=OFF),
    // 74247 has top tail (segment a=pin13 active-LOW -> false=ON).
    let mut c47 = ChipInstance::new(7047).unwrap();
    let mut c247 = ChipInstance::new(7247).unwrap();
    let mut p47 = [true; 25];
    let mut p247 = [true; 25];
    // Digit 6 = 0110 -> A(7)=0, B(1)=1, C(2)=1, D(6)=0
    for p in [&mut p47, &mut p247] {
        p[7] = false;
        p[1] = true;
        p[2] = true;
        p[6] = false;
        p[3] = true; // LT inactive
        p[4] = true; // BI inactive
        p[5] = true; // RBI inactive
    }
    c47.evaluate_logic(&mut p47);
    c247.evaluate_logic(&mut p247);
    assert!(p47[13], "7447 digit 6 must have segment a OFF (HIGH)");
    assert!(!p247[13], "74247 digit 6 must have segment a ON (LOW)");

    // 74LS161A synchronous mod-16 counter
    let mut c161 = ChipInstance::new(7161).unwrap();
    let mut p = [true; 25];
    p[1] = true; // !CLR inactive
    p[9] = true; // !LOAD inactive
    p[7] = true; // ENP
    p[10] = true; // ENT
    for step in 1..=5u8 {
        p[2] = false;
        c161.evaluate_logic(&mut p);
        p[2] = true; // rising edge
        c161.evaluate_logic(&mut p);
        let q = (p[14] as u8) | ((p[13] as u8) << 1) | ((p[12] as u8) << 2) | ((p[11] as u8) << 3);
        assert_eq!(q, step);
    }

    // 74LS170 4x4 register file
    let mut c170 = ChipInstance::new(7170).unwrap();
    let mut pm = [false; 25];
    // Write 0b1010 to address 2 (WA=14=0, WB=13=1, GW=12=0, GR=11=1)
    pm[14] = false;
    pm[13] = true;
    pm[12] = false;
    pm[11] = true;
    pm[15] = false; // D1
    pm[1] = true; // D2
    pm[2] = false; // D3
    pm[3] = true; // D4
    c170.evaluate_logic(&mut pm);
    // Read address 2 (RA=5=0, RB=4=1, GW=12=1, GR=11=0)
    pm[12] = true;
    pm[11] = false;
    pm[5] = false;
    pm[4] = true;
    c170.evaluate_logic(&mut pm);
    assert_eq!((pm[10], pm[9], pm[7], pm[6]), (false, true, false, true));
}

#[test]
fn test_pla_boolean_equations_and_timer_channels() {
    let mut pla = PlaState::default();
    // Program P0 = A AND !B (fuse_and[0][0] = true, fuse_and[3][0] = true), Out W = P0 (fuse_or[0][0] = true)
    assert!(pla.click_local(PlaState::and_line_x(0) + 2, PlaState::product_line_y(0) - 2));
    assert!(pla.click_local(PlaState::and_line_x(3), PlaState::product_line_y(0)));
    assert!(pla.click_local(PlaState::or_line_x(0), PlaState::product_line_y(0)));

    // Initially A=0, B=0 -> P0=0, W=0
    assert!(!pla.outputs[0]);
    // Click switch A (x=37, y=500) -> A=1, B=0 -> P0=1, W=1
    assert!(pla.click_local(42, 510));
    assert!(pla.inputs[0]);
    assert!(pla.outputs[0]);
    // Click switch B (x=87, y=500) -> A=1, B=1 -> P0=0, W=0
    assert!(pla.click_local(92, 510));
    assert!(!pla.outputs[0]);

    // Timer 4-channel division verification over 20 ticks
    let mut timer = Board::new(1, BoardKind::Temporizadores, 100, 400, 2);
    let mut toggles = [0u32; 4];
    let mut prev = timer.timer_outputs;
    for _ in 0..20 {
        timer.step_timer();
        for c in 0..4 {
            if timer.timer_outputs[c] != prev[c] {
                toggles[c] += 1;
            }
        }
        prev = timer.timer_outputs;
    }
    assert_eq!(toggles, [20, 10, 4, 2]);

    // 7-segment active-LOW lighting test
    let mut seg = Board::new(2, BoardKind::SieteSegmentos, 100, 100, 20);
    seg.ports[32].net_type = constructor_virtual::model::PortType::Vcc;
    seg.ports[32].state = LogicState::High;
    seg.ports[0].state = LogicState::Low;
    seg.ports[1].state = LogicState::High;
    assert!(seg.is_segment_lit(0));
    assert!(!seg.is_segment_lit(1));
}

#[test]
fn test_foreground_board_occludes_background_ports_and_handles() {
    let mut ws = Workspace::default();
    let btn_id = ws.add_board(BoardKind::Pulsadores);
    let led_id = ws.add_board(BoardKind::Leds);

    // Position the foreground LEDs board so its top drag handle sits directly over
    // the background Pushbuttons board's channel P4 (column 3) terminals.
    if let Some(btn) = ws.board_by_id_mut(btn_id) {
        btn.x = 100;
        btn.y = 100;
    }
    if let Some(led) = ws.board_by_id_mut(led_id) {
        led.x = 110;
        led.y = 120;
    }

    // Channel 3 (P4) row 1 port center on Pulsadores is (100 + 52 + 19*3 + 4, 100 + 7 + 13 + 4) = (213, 124).
    // That point is directly inside the foreground LEDs board's top drag handle:
    // lx = 213 - 110 = 103 (in 96..=113), ly = 124 - 120 = 4 (in 0..=8).
    let (px, py) = (213, 124);
    assert_eq!(
        ws.port_at(px, py),
        None,
        "background port must be occluded by foreground board"
    );
    let top = ws
        .topmost_board_at(px, py)
        .expect("foreground LEDs board should be topmost");
    assert_eq!(top.id, led_id);
    assert!(
        top.hit_drag_handle(px, py),
        "foreground drag handle should be hit cleanly"
    );

    // Unoccluded port on Pushbuttons (row 0, y = 100 + 11 = 111 < 120) must still be reachable.
    let visible_port = ws
        .port_at(213, 111)
        .expect("unoccluded background port should still hit");
    assert_eq!(visible_port.board_id, btn_id);

    // Safe-Zone Chassis Drag verification:
    // 1. Open top half of LEDs board (away from bottom terminals) is draggable.
    let led = ws.board_by_id(led_id).unwrap();
    assert!(led.can_drag_at(led.x + 80, led.y + 15));
    // 2. Near-miss 2px beside an LED terminal (port 0 hitbox x=42..51, y=40..48) must NOT drag.
    assert!(!led.can_drag_at(led.x + 53, led.y + 44));
    // 3. Breadboard 4px gap between adjacent holes in row A (col 0 cx=27, col 1 cx=40 -> x=33) must NOT drag.
    let proto_id = ws.add_board(BoardKind::Protoboard);
    let proto = ws.board_by_id(proto_id).unwrap();
    assert!(!proto.can_drag_at(proto.x + 33, proto.y + 66));
    // 4. Breadboard center DIP trough (y=137) and outer margin (x=10, y=20) ARE draggable.
    assert!(proto.can_drag_at(proto.x + 200, proto.y + 137));
    assert!(proto.can_drag_at(proto.x + 10, proto.y + 20));
    // 5. 5V DC Supply power switch must NOT drag, while open left body IS draggable.
    let dc = &ws.boards[0];
    assert!(!dc.can_drag_at(dc.x + 30, dc.y + 75));
    assert!(dc.can_drag_at(dc.x + 12, dc.y + 30));
}
