use std::collections::HashSet;
use std::fmt::Write as _;

use crate::chips::pinouts::pinout_info;
use crate::i18n::{self, Language};
use crate::model::board::BoardKind;
use crate::model::PortType;
use crate::sim::Workspace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossRefFormat {
    Csv,
    Markdown,
    ExcelXls,
}

impl CrossRefFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Markdown => "md",
            Self::ExcelXls => "xls",
        }
    }

    pub fn default_filename(self) -> &'static str {
        match self {
            Self::Csv => "cross_reference.csv",
            Self::Markdown => "cross_reference.md",
            Self::ExcelXls => "cross_reference.xls",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellTone {
    Normal,
    Vcc,
    Gnd,
    Switch,
    Button,
    Led,
    OtherDevice,
    Unconnected,
}

#[derive(Debug, Clone)]
pub struct CrossRefRow {
    pub item: usize,
    pub ci_terminal: usize,
    pub ci_name: String,
    pub ci_tone: CellTone,
    pub proto_terminal: String,
    pub proto_name: String,
    pub proto_tone: CellTone,
}

#[derive(Debug, Clone)]
pub struct CrossRefTable {
    pub chip_index: usize,
    pub chip_ref: String,
    pub part_name: String,
    pub protoboard_id: i32,
    pub rows: Vec<CrossRefRow>,
}

/// One inter-IC signal connection row (`CI × CI`, excluding power rails Vcc/GND).
#[derive(Debug, Clone)]
pub struct CiToCiRow {
    pub item: usize,
    pub from_ci: String,
    pub from_terminal: usize,
    pub from_name: String,
    pub to_ci: String,
    pub to_terminal: usize,
    pub to_name: String,
}

/// Complete cross-reference report with separate `CI × Protoboard` and `CI × CI` tables.
#[derive(Debug, Clone, Default)]
pub struct CrossRefReport {
    pub ci_proto: Vec<CrossRefTable>,
    pub ci_ci: Vec<CiToCiRow>,
}

impl CrossRefReport {
    pub fn is_empty(&self) -> bool {
        self.ci_proto.is_empty()
    }
}

/// Generate separated `CI × Protoboard` and `CI × CI` Cross Reference tables.
pub fn build_cross_reference(ws: &Workspace, lang: Language) -> CrossRefReport {
    let s = i18n::tr(lang);
    let mut ci_proto = Vec::new();

    // Sort mounted chips left-to-right (by protoboard_id, then column)
    let mut mounted: Vec<(usize, i32, usize)> = ws
        .chips
        .iter()
        .enumerate()
        .filter_map(|(idx, c)| {
            if c.protoboard_id != -1 {
                Some((idx, c.protoboard_id, c.mounted_col?))
            } else {
                None
            }
        })
        .collect();
    mounted.sort_by_key(|&(_, pid, col)| (pid, col));

    // Identify Vcc and GND power net IDs from DC supply (so CI × CI never lists power-rail ties)
    let mut power_nets: HashSet<i32> = HashSet::new();
    for b in &ws.boards {
        if b.kind == BoardKind::FuenteDC {
            power_nets.insert(b.ports[0].net_id);
            power_nets.insert(b.ports[4].net_id);
        }
    }

    // Track display labels per mounted chip (e.g. "74LS86" or "74LS00 (#1)" if duplicates exist)
    let mut part_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();
    for &(chip_idx, _, _) in &mounted {
        *part_counts
            .entry(ws.chips[chip_idx].spec().silkscreen())
            .or_insert(0) += 1;
    }
    let mut part_seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut chip_labels: Vec<(usize, String, i32, usize)> = Vec::with_capacity(mounted.len());
    for &(chip_idx, proto_id, start_col) in &mounted {
        let part = ws.chips[chip_idx].spec().silkscreen();
        let label = if part_counts.get(&part).copied().unwrap_or(0) > 1 {
            let n = part_seen.entry(part.clone()).or_insert(0);
            *n += 1;
            format!("{part} (#{n})")
        } else {
            part
        };
        chip_labels.push((chip_idx, label, proto_id, start_col));
    }

    // Collect every signal pin on mounted chips for building the dedicated CI × CI table
    #[derive(Clone)]
    struct MountedPin {
        order: usize,
        chip_label: String,
        pin: usize,
        pin_name: String,
        is_output: bool,
        net_id: i32,
    }
    let mut signal_pins: Vec<MountedPin> = Vec::new();

    for (order, (chip_idx, chip_ref, proto_id, start_col)) in chip_labels.iter().enumerate() {
        let chip = &ws.chips[*chip_idx];
        let spec = chip.spec();
        let Some(proto) = ws.board_by_id(*proto_id) else {
            continue;
        };
        let pin_names = pinout_info(chip.menu_id).map(|p| p.pins);
        let half = chip.num_pins / 2;

        let mut rows = Vec::with_capacity(chip.num_pins);
        for pin in 1..=chip.num_pins {
            let is_lower = pin <= half;
            let col = if is_lower {
                start_col + (pin - 1)
            } else {
                start_col + (chip.num_pins - pin)
            };
            let port_idx = if is_lower {
                crate::model::board::Board::protoboard_lower_port(col, 0)
            } else {
                crate::model::board::Board::protoboard_upper_port(col, 4)
            };

            let raw_name = pin_names
                .and_then(|arr| arr.get(pin - 1).copied())
                .unwrap_or("?");
            let ptype = spec.pin_type(pin);
            let is_vcc_pin = ptype == PortType::Vcc || raw_name == "VCC";
            let is_gnd_pin = ptype == PortType::Gnd || raw_name == "GND";

            let (ci_name, ci_tone) = if is_vcc_pin {
                ("VCC (+)".to_string(), CellTone::Vcc)
            } else if is_gnd_pin {
                ("GND".to_string(), CellTone::Gnd)
            } else {
                (raw_name.to_string(), CellTone::Normal)
            };

            let col_num = col + 1;
            let row_letter = if is_lower { 'F' } else { 'E' };
            let proto_terminal = format!("{col_num}{row_letter}");

            let net_id = proto.ports[port_idx].net_id;
            let (proto_name, proto_tone) =
                describe_protoboard_connections(ws, net_id, is_vcc_pin, is_gnd_pin, s);

            rows.push(CrossRefRow {
                item: pin,
                ci_terminal: pin,
                ci_name,
                ci_tone,
                proto_terminal,
                proto_name,
                proto_tone,
            });

            // Record non-power pins for CI × CI table
            if !is_vcc_pin
                && !is_gnd_pin
                && ptype != PortType::NoConnect
                && !power_nets.contains(&net_id)
            {
                signal_pins.push(MountedPin {
                    order,
                    chip_label: chip_ref.clone(),
                    pin,
                    pin_name: raw_name.to_string(),
                    is_output: ptype == PortType::Output,
                    net_id,
                });
            }
        }

        ci_proto.push(CrossRefTable {
            chip_index: *chip_idx,
            chip_ref: chip_ref.clone(),
            part_name: spec.silkscreen(),
            protoboard_id: *proto_id,
            rows,
        });
    }

    // Build dedicated CI × CI table: pair pins sharing the same non-power signal net
    let mut ci_ci = Vec::new();
    let mut seen_pairs: HashSet<(usize, usize, usize, usize)> = HashSet::new();

    for i in 0..signal_pins.len() {
        for j in (i + 1)..signal_pins.len() {
            let a = &signal_pins[i];
            let b = &signal_pins[j];
            if a.net_id != b.net_id {
                continue;
            }
            // Prefer output pin as the left (origin) side
            let (left, right) = if b.is_output && !a.is_output {
                (b, a)
            } else {
                (a, b)
            };
            let key = (left.order, left.pin, right.order, right.pin);
            if !seen_pairs.insert(key) {
                continue;
            }
            let item = ci_ci.len() + 1;
            ci_ci.push(CiToCiRow {
                item,
                from_ci: left.chip_label.clone(),
                from_terminal: left.pin,
                from_name: left.pin_name.clone(),
                to_ci: right.chip_label.clone(),
                to_terminal: right.pin,
                to_name: right.pin_name.clone(),
            });
        }
    }

    CrossRefReport { ci_proto, ci_ci }
}

/// Strictly describe `CI × Protoboard` connections (power rails, switches, buttons, LEDs, 7-seg, clock).
/// Never lists other IC pins (those belong in the separate `CI × CI` table).
fn describe_protoboard_connections(
    ws: &Workspace,
    net_id: i32,
    is_vcc_pin: bool,
    is_gnd_pin: bool,
    s: &i18n::Strings,
) -> (String, CellTone) {
    let mut entries: Vec<(String, CellTone)> = Vec::new();

    for board in &ws.boards {
        if !board.visible {
            continue;
        }
        match board.kind {
            BoardKind::FuenteDC => {
                if board.ports[0].net_id == net_id {
                    let lbl = if is_vcc_pin { s.xref_power_vcc } else { "VCC" };
                    return (lbl.to_string(), CellTone::Vcc);
                }
                if board.ports[4].net_id == net_id {
                    let lbl = if is_gnd_pin { s.xref_power_gnd } else { "GND" };
                    return (lbl.to_string(), CellTone::Gnd);
                }
            }
            BoardKind::Interruptores => {
                for ch in 0..8 {
                    if board.ports[ch * 3].net_id == net_id {
                        let name = board.channel_labels[ch].trim();
                        let display = if name.is_empty() {
                            format!("{} ({})", s.xref_switch, 7 - ch)
                        } else {
                            format!("{} ({name})", s.xref_switch)
                        };
                        entries.push((display, CellTone::Switch));
                    }
                }
            }
            BoardKind::Pulsadores => {
                for ch in 0..8 {
                    if board.ports[ch * 3].net_id == net_id {
                        let name = board.channel_labels[ch].trim();
                        let display = if name.is_empty() {
                            format!("{} ({})", s.xref_button, 7 - ch)
                        } else {
                            format!("{} ({name})", s.xref_button)
                        };
                        entries.push((display, CellTone::Button));
                    }
                }
            }
            BoardKind::Leds => {
                for ch in 0..8 {
                    if board.ports[ch].net_id == net_id {
                        let name = board.channel_labels[ch].trim();
                        let display = if name.is_empty() {
                            format!("LED ({})", 7 - ch)
                        } else {
                            format!("LED ({name})")
                        };
                        entries.push((display, CellTone::Led));
                    }
                }
            }
            BoardKind::Temporizadores => {
                let freqs = ["10 Hz", "5 Hz", "2 Hz", "1 Hz"];
                for (ch, hz) in freqs.iter().enumerate() {
                    if board.ports[ch * 3].net_id == net_id {
                        entries.push((format!("CLOCK ({hz})"), CellTone::OtherDevice));
                    }
                }
            }
            BoardKind::SieteSegmentos => {
                let segs = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'p'];
                for idx in 0..32 {
                    if board.ports[idx].net_id == net_id {
                        let digit = idx / 8 + 1;
                        let seg = segs[idx % 8];
                        entries.push((format!("7-SEG D{digit}.{seg}"), CellTone::Led));
                    }
                }
            }
            BoardKind::Protoboard | BoardKind::Pla => {}
        }
    }

    if entries.is_empty() {
        return ("—".to_string(), CellTone::Unconnected);
    }

    let primary_tone = entries[0].1;
    let joined = entries
        .into_iter()
        .map(|(text, _)| text)
        .collect::<Vec<_>>()
        .join(", ");
    (joined, primary_tone)
}

/// Export separated `CI × Protoboard` and `CI × CI` tables to RFC-4180 CSV (UTF-8 with BOM).
pub fn export_csv(report: &CrossRefReport, lang: Language) -> String {
    let s = i18n::tr(lang);
    let mut out = String::from("\u{FEFF}");

    for (t_idx, table) in report.ci_proto.iter().enumerate() {
        if t_idx > 0 {
            out.push('\n');
        }
        let _ = writeln!(
            out,
            "{},\"{}: {}\",\"\",{},\"\"",
            csv_esc(s.xref_col_item),
            s.xref_ci_prefix,
            table.chip_ref,
            csv_esc(s.xref_protoboard)
        );
        let _ = writeln!(
            out,
            "\"\",{},{},{},{}",
            csv_esc(s.xref_col_terminal),
            csv_esc(s.xref_col_nomenclature),
            csv_esc(s.xref_col_terminal),
            csv_esc(s.xref_col_nomenclature),
        );
        for r in &table.rows {
            let _ = writeln!(
                out,
                "{},{},{},{},{}",
                r.item,
                r.ci_terminal,
                csv_esc(&r.ci_name),
                csv_esc(&r.proto_terminal),
                csv_esc(&r.proto_name),
            );
        }
    }

    if !report.ci_ci.is_empty() {
        out.push('\n');
        let _ = writeln!(
            out,
            "{},{},\"\",\"\",{},\"\",\"\"",
            csv_esc(s.xref_col_item),
            csv_esc(s.xref_ci_from),
            csv_esc(s.xref_ci_to),
        );
        let _ = writeln!(
            out,
            "\"\",{},{},{},{},{},{}",
            csv_esc(s.xref_ci_prefix),
            csv_esc(s.xref_col_terminal),
            csv_esc(s.xref_col_nomenclature),
            csv_esc(s.xref_ci_prefix),
            csv_esc(s.xref_col_terminal),
            csv_esc(s.xref_col_nomenclature),
        );
        for r in &report.ci_ci {
            let _ = writeln!(
                out,
                "{},{},{},{},{},{},{}",
                r.item,
                csv_esc(&r.from_ci),
                r.from_terminal,
                csv_esc(&r.from_name),
                csv_esc(&r.to_ci),
                r.to_terminal,
                csv_esc(&r.to_name),
            );
        }
    }

    out
}

fn csv_esc(v: &str) -> String {
    if v.contains(',') || v.contains('"') || v.contains('\n') {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

/// Export separated `CI × Protoboard` and `CI × CI` tables to GitHub-Flavored Markdown (`.md`).
pub fn export_markdown(report: &CrossRefReport, lang: Language) -> String {
    let s = i18n::tr(lang);
    let mut out = String::new();

    if !report.ci_proto.is_empty() {
        let _ = writeln!(out, "# {}\n", s.xref_section_ci_proto);
    }
    for (t_idx, table) in report.ci_proto.iter().enumerate() {
        if t_idx > 0 {
            out.push('\n');
        }
        let _ = writeln!(out, "## {}: {}\n", s.xref_ci_prefix, table.chip_ref);
        let _ = writeln!(
            out,
            "| {} | {} ({}) | {} ({}) | {} ({}) | {} ({}) |",
            s.xref_col_item,
            s.xref_col_terminal,
            s.xref_ci_prefix,
            s.xref_col_nomenclature,
            s.xref_ci_prefix,
            s.xref_col_terminal,
            s.xref_protoboard,
            s.xref_col_nomenclature,
            s.xref_protoboard,
        );
        let _ = writeln!(out, "|:---:|:---:|:---:|:---:|:---:|");
        for r in &table.rows {
            let ci_fmt = match r.ci_tone {
                CellTone::Vcc | CellTone::Gnd => format!("**{}**", r.ci_name),
                _ => r.ci_name.clone(),
            };
            let proto_fmt = match r.proto_tone {
                CellTone::Vcc | CellTone::Gnd => format!("**{}**", r.proto_name),
                _ => r.proto_name.clone(),
            };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                r.item, r.ci_terminal, ci_fmt, r.proto_terminal, proto_fmt
            );
        }
    }

    if !report.ci_ci.is_empty() {
        let _ = writeln!(out, "\n# {}\n", s.xref_section_ci_ci);
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} |",
            s.xref_col_item,
            s.xref_ci_from,
            s.xref_col_terminal,
            s.xref_col_nomenclature,
            s.xref_ci_to,
            s.xref_col_terminal,
            s.xref_col_nomenclature,
        );
        let _ = writeln!(out, "|:---:|:---:|:---:|:---:|:---:|:---:|:---:|");
        for r in &report.ci_ci {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} |",
                r.item, r.from_ci, r.from_terminal, r.from_name, r.to_ci, r.to_terminal, r.to_name
            );
        }
    }

    out
}

/// Export separated `CI × Protoboard` and `CI × CI` worksheets to Excel / Calc `.xls` (SpreadsheetML XML).
pub fn export_excel_xls(report: &CrossRefReport, lang: Language) -> String {
    let s = i18n::tr(lang);
    let mut out = String::new();
    out.push_str(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:o="urn:schemas-microsoft-com:office:office"
 xmlns:x="urn:schemas-microsoft-com:office:excel"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <Styles>
  <Style ss:ID="Header">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="2"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="2"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="2"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="2"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="11" ss:Bold="1"/>
  </Style>
  <Style ss:ID="SubHeader">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="2"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="10"/>
  </Style>
  <Style ss:ID="CellNormal">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="10"/>
  </Style>
  <Style ss:ID="CellVcc">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="10" ss:Bold="1" ss:Color="#C00000"/>
  </Style>
  <Style ss:ID="CellGnd">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="10" ss:Bold="1" ss:Color="#000000"/>
  </Style>
  <Style ss:ID="CellSwitch">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="10" ss:Color="#006688"/>
  </Style>
  <Style ss:ID="CellLed">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="10" ss:Color="#C05500"/>
  </Style>
  <Style ss:ID="CellCiLink">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1"/>
   </Borders>
   <Font ss:FontName="Liberation Serif" ss:Size="10" ss:Color="#4B2889"/>
  </Style>
 </Styles>
 <Worksheet ss:Name="CI x Protoboard">
  <Table>
   <Column ss:Width="55"/>
   <Column ss:Width="80"/>
   <Column ss:Width="120"/>
   <Column ss:Width="26"/>
   <Column ss:Width="90"/>
   <Column ss:Width="160"/>
"##,
    );

    let style_for = |tone: CellTone| match tone {
        CellTone::Vcc => "CellVcc",
        CellTone::Gnd => "CellGnd",
        CellTone::Switch | CellTone::Button => "CellSwitch",
        CellTone::Led => "CellLed",
        CellTone::Normal | CellTone::OtherDevice | CellTone::Unconnected => "CellNormal",
    };

    for (t_idx, table) in report.ci_proto.iter().enumerate() {
        if t_idx > 0 {
            out.push_str("   <Row/>\n");
        }
        let _ = writeln!(
            out,
            "   <Row ss:Height=\"20\">\
             <Cell ss:StyleID=\"Header\" ss:MergeDown=\"1\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"Header\" ss:MergeAcross=\"1\"><Data ss:Type=\"String\">{}: {}</Data></Cell>\
             <Cell ss:Index=\"5\" ss:StyleID=\"Header\" ss:MergeAcross=\"1\"><Data ss:Type=\"String\">{}</Data></Cell>\
             </Row>",
            xml_esc(s.xref_col_item),
            xml_esc(s.xref_ci_prefix),
            xml_esc(&table.chip_ref),
            xml_esc(s.xref_protoboard),
        );
        let _ = writeln!(
            out,
            "   <Row ss:Height=\"19\">\
             <Cell ss:Index=\"2\" ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:Index=\"5\" ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             </Row>",
            xml_esc(s.xref_col_terminal),
            xml_esc(s.xref_col_nomenclature),
            xml_esc(s.xref_col_terminal),
            xml_esc(s.xref_col_nomenclature),
        );
        for r in &table.rows {
            let _ = writeln!(
                out,
                "   <Row ss:Height=\"18\">\
                 <Cell ss:StyleID=\"CellNormal\"><Data ss:Type=\"Number\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"CellNormal\"><Data ss:Type=\"Number\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"{}\"><Data ss:Type=\"String\">{}</Data></Cell>\
                 <Cell ss:Index=\"5\" ss:StyleID=\"CellNormal\"><Data ss:Type=\"String\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"{}\"><Data ss:Type=\"String\">{}</Data></Cell>\
                 </Row>",
                r.item,
                r.ci_terminal,
                style_for(r.ci_tone),
                xml_esc(&r.ci_name),
                xml_esc(&r.proto_terminal),
                style_for(r.proto_tone),
                xml_esc(&r.proto_name),
            );
        }
    }
    out.push_str("  </Table>\n </Worksheet>\n");

    // Second dedicated worksheet: CI x CI (inter-IC signal connections)
    if !report.ci_ci.is_empty() {
        out.push_str(
            " <Worksheet ss:Name=\"CI x CI\">\n\
              <Table>\n\
               <Column ss:Width=\"55\"/>\n\
               <Column ss:Width=\"95\"/>\n\
               <Column ss:Width=\"75\"/>\n\
               <Column ss:Width=\"110\"/>\n\
               <Column ss:Width=\"26\"/>\n\
               <Column ss:Width=\"95\"/>\n\
               <Column ss:Width=\"75\"/>\n\
               <Column ss:Width=\"110\"/>\n",
        );
        let _ = writeln!(
            out,
            "   <Row ss:Height=\"20\">\
             <Cell ss:StyleID=\"Header\" ss:MergeDown=\"1\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"Header\" ss:MergeAcross=\"2\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:Index=\"6\" ss:StyleID=\"Header\" ss:MergeAcross=\"2\"><Data ss:Type=\"String\">{}</Data></Cell>\
             </Row>",
            xml_esc(s.xref_col_item),
            xml_esc(s.xref_ci_from),
            xml_esc(s.xref_ci_to),
        );
        let _ = writeln!(
            out,
            "   <Row ss:Height=\"19\">\
             <Cell ss:Index=\"2\" ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:Index=\"6\" ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             <Cell ss:StyleID=\"SubHeader\"><Data ss:Type=\"String\">{}</Data></Cell>\
             </Row>",
            xml_esc(s.xref_ci_prefix),
            xml_esc(s.xref_col_terminal),
            xml_esc(s.xref_col_nomenclature),
            xml_esc(s.xref_ci_prefix),
            xml_esc(s.xref_col_terminal),
            xml_esc(s.xref_col_nomenclature),
        );
        for r in &report.ci_ci {
            let _ = writeln!(
                out,
                "   <Row ss:Height=\"18\">\
                 <Cell ss:StyleID=\"CellNormal\"><Data ss:Type=\"Number\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"CellCiLink\"><Data ss:Type=\"String\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"CellNormal\"><Data ss:Type=\"Number\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"CellNormal\"><Data ss:Type=\"String\">{}</Data></Cell>\
                 <Cell ss:Index=\"6\" ss:StyleID=\"CellCiLink\"><Data ss:Type=\"String\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"CellNormal\"><Data ss:Type=\"Number\">{}</Data></Cell>\
                 <Cell ss:StyleID=\"CellNormal\"><Data ss:Type=\"String\">{}</Data></Cell>\
                 </Row>",
                r.item,
                xml_esc(&r.from_ci),
                r.from_terminal,
                xml_esc(&r.from_name),
                xml_esc(&r.to_ci),
                r.to_terminal,
                xml_esc(&r.to_name),
            );
        }
        out.push_str("  </Table>\n </Worksheet>\n");
    }

    out.push_str("</Workbook>\n");
    out
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
