# Constructor Virtual (Rust Clean-Room Edition)

A cross-platform, open-source digital logic breadboard simulator written in **Rust** (`eframe`/`egui`), providing a clean-room reimplementation of **Constructor Virtual de Circuitos Digitales 0.9.7** with full `.txt` circuit file compatibility and modern quality-of-life improvements.

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)

---

## Origin & Why This Project Exists

This project is inspired by and cleanly reverse-engineered from **Constructor Virtual de Circuitos Digitales 0.9.7**, originally created by **Arturo Javier Miguel de Priego Paz Soldán** (`www.tourdigital.net`).

The original simulator is widely used in digital electronics courses, but:
- No public source repository could be found to report bugs or propose improvements.
- The original application is **Windows-only** (32-bit binary) and has longstanding usability quirks and bugs.

To keep this educational tool alive and accessible for **students, teachers, hobbyists, and professionals**, this clean-room Rust reimplementation was created from scratch so it can:
1. Compile and run natively on **Linux, Windows, and macOS**.
2. Open and save **Version `0.9.7` `.txt` circuit files** seamlessly alongside the original Windows binary.
3. Introduce meaningful **bug fixes and quality-of-life improvements**.
4. Remain **free and open-source (GNU GPL-3.0)** so anyone can inspect, fork, and contribute improvements.

Technical reverse-engineering notes and behavioral specifications live in [`docs/SPEC.md`](docs/SPEC.md).

---

## Key Features & Improvements

### Core Simulator (Full 0.9.7 Parity)
- **88 TTL 74LSxx ICs**: basic logic gates, encoders, decoders (`7447` & `74247`), multiplexers, `74181` ALU, `74280` parity generator, `7485` magnitude comparator, `7483A`/`74283` adders, `74170` register file, flip-flops, latches, shift registers, and synchronous/asynchronous counters.
- **8 Interactive Board Types**: 5V DC Power Supply, Breadboard (Protoboard), Toggle Switches, Pushbuttons, LEDs, 7-Segment Displays (common-anode active-LOW), 4-Channel Clock Timer, and Programmable `4 × 8 × 4` PLA.
- **Electrical Safety & Physics**: Union-find netlist engine, short-circuit and bus-contention rejection with diagnostic explanations, 1000-iteration feedback oscillation detection, and 47 ms timer stepping.
- **100% `.txt` File Compatibility**: Opens and saves exact `Version 0.9.7` circuit files interoperable with the original Windows application.

### Quality-of-Life Enhancements
- **Cross-Platform Native UI**: Runs natively on Linux (Wayland/X11), Windows, and macOS with non-blocking native file dialogs.
- **Runtime Multi-Language Support**: Switch live between **Português (Brasil)**, **English**, and **Español** (including all 88 IC catalog descriptions).
- **Interactive IC Pinout & Internal Diagram (`Diagrama CI`)**: Floating reference window showing pinout names for all 88 chips, IEEE/ANSI internal gate schematics for all 18 basic gate packages, live logic-level indicators, hover strip-to-pin sync, and click-IC-to-inspect.
- **Separated Cross Reference Tables (`Ref. Cruzada`)**: Generates clean **`CI × Protoboard`** and **`CI × CI`** wiring tables with custom switch/button/LED channel names (`E7..E0`, `P7..P0`, `7..0` default MSB-left order), duplicate IC `#1`/`#2` ordinals, clipboard copy, and export to **CSV**, **Markdown (`.md`)**, and **Excel (`.xls`)**.
- **Modern Canvas Ergonomics**:
  - Smooth Zoom (`50%–200%`, `Ctrl+Scroll`, `Ctrl+0`) and Middle-Mouse Pan.
  - 64-step Undo / Redo (`Ctrl+Z` / `Ctrl+Y`).
  - Quick IC search bar with live filtering.
  - Live electrical net highlighting and hover logic-state inspector.
  - High-contrast dark-wire outer casing and metallic ferrule termination rings.
  - Dynamic quick-select wire color strip (pinned Red & Black + up to 6 active colors auto-pruned when unused).
  - Strict foreground Z-order board occlusion and safe-zone chassis dragging (with a 4 px terminal safety margin).
  - Right-click board context menu (`Rename channels...` / `Remove board`) + context-sensitive status bar hints + `F1` / `?` Quick Guide.

---

## Getting Started

### Download Pre-built Binaries
Pre-built binaries for **Linux**, **Windows**, and **macOS** are published under **GitHub Releases → Assets** whenever a release is cut.

### Build from Source

Requires [Rust](https://www.rust-lang.org/tools/install) (stable, edition 2021).

```bash
git clone https://github.com/rafasirotheau/constructor-virtual.git
cd constructor-virtual
cargo run --release
```

#### Linux System Dependencies
Native file dialogs use `rfd` (`xdg-desktop-portal` / GTK3). On Ubuntu/Debian you may need:
```bash
sudo apt-get install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
```

#### Opt-in Diagnostic Logging
By default, the application writes **no** config or log files. To capture diagnostic logs and panic backtraces when reporting a bug:
```bash
cargo run -- --debug
# or specify a custom log file:
cargo run -- --log-file ./debug.log
```

---

## Running Tests & Quality Checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

---

## Contributing

Contributions, bug reports, translations, and feature proposals are very welcome!
Please read [`CONTRIBUTING.md`](CONTRIBUTING.md) for our branch conventions (`master`, `feat/**`, `fix/**`), Conventional Commits PR title requirements, and automated release flow.

---

## Credits & License

- **Original Concept & Specification Inspiration**: *Constructor Virtual de Circuitos Digitales 0.9.7* by Arturo Javier Miguel de Priego Paz Soldán (`www.tourdigital.net`).
- **Clean-Room Rust Reimplementation & Enhancements**: See [`CONTRIBUTORS.md`](CONTRIBUTORS.md).
- **License**: Licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. See [`LICENSE`](LICENSE) for full terms.
