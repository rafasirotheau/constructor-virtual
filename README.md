# Constructor Virtual (Rust Clean-Room Edition)

🌐 **English** | [Português (Brasil)](docs/i18n/pt-BR/README.md)

A cross-platform, open-source digital logic breadboard simulator written in **Rust** (`eframe`/`egui`), providing a clean-room reimplementation of **Constructor Virtual de Circuitos Digitales 0.9.7** with full `.txt` circuit file compatibility and modern quality-of-life improvements.

[![CI](https://github.com/rafasirotheau/constructor-virtual/actions/workflows/ci.yml/badge.svg)](https://github.com/rafasirotheau/constructor-virtual/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/rafasirotheau/constructor-virtual)](https://github.com/rafasirotheau/constructor-virtual/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)

![Breadboard workspace with 74LS86 and 74LS08 ICs and the live Internal Diagram / Pinout window](docs/images/workspace-pinout.jpg)

---

## Origin & Why This Project Exists

This project is inspired by and cleanly reverse-engineered from **Constructor Virtual de Circuitos Digitales 0.9.7**, originally created by **Arturo Javier Miguel de Priego Paz Soldán** (`www.tourdigital.net`).

The original simulator is widely used in Digital Electronics courses, but:
- The original application is distributed only as a **Windows-only** 32-bit binary and has longstanding usability quirks and bugs.
- No public source repository could be found to report bugs or propose improvements.

The main motivation for starting this project was simple: **I use Arch Linux** and needed to run the simulator natively for my **Digital Electronics classes** without relying on a Windows-only binary. Once the core application was cleanly reverse-engineered into Rust, I kept building on it—adding quality-of-life improvements I missed in the original tool along with practical study aids for class labs (such as live IC pinout/gate diagrams, custom switch/LED naming, and exportable Cross Reference wiring tables).

By publishing this clean-room Rust reimplementation as open source, it can:
1. Compile and run natively on **Linux, Windows, and macOS**.
2. Open and save **Version `0.9.7` `.txt` circuit files** seamlessly alongside the original Windows binary.
3. Introduce meaningful **bug fixes and quality-of-life improvements** for students, teachers, hobbyists, and professionals.
4. Remain **free and open-source (GNU GPL-3.0)** so anyone can inspect, fork, and contribute improvements.

### Reverse Engineering & AI-Assisted Development
The behavioral specification in [`docs/SPEC.md`](docs/SPEC.md) and the clean-room Rust implementation were developed with AI assistance using **Google Antigravity (`agy`)** powered by **Gemini 4 Neon**, alongside **[REA (Reverse Engineer Anything)](https://github.com/morluto/rea)** to analyze the original binary's behavior, chip pinouts, board geometry, and `.txt` file format. All generated code, simulation logic, and UI improvements were iteratively reviewed, refined, and verified against automated tests and real `0.9.7` circuit files.

---

## Key Features & Improvements

### Core Simulator (Full 0.9.7 Parity)
Constructor Virtual is an interactive **virtual digital electronics workbench**: place a solderless breadboard (protoboard), plug in standard **74LSxx TTL integrated circuits**, wire them up to a 5V DC power supply, toggle switches, pushbuttons, clock timers, LEDs, and 7-segment displays, and test digital logic circuits in real time before building them on physical hardware.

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

![Cross Reference Table showing IC x Breadboard wiring with CSV, Markdown, and Excel export buttons](docs/images/cross-reference.jpg)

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
- **Reverse Engineering & AI Tooling**: Built with AI assistance via **Google Antigravity (`agy`)** (**Gemini 4 Neon**) and [REA (`morluto/rea`)](https://github.com/morluto/rea).
- **License**: Licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. See [`LICENSE`](LICENSE) for full terms.
