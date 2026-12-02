# Contributing to Constructor Virtual

🌐 **English** | [Português (Brasil)](docs/i18n/pt-BR/CONTRIBUTING.md)

Thank you for considering contributing! Whether you are fixing a bug in a 74LSxx IC, improving UI ergonomics, adding a translation, or writing tests, your help is appreciated.

## Code of Conduct

This project follows the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this standard.

---

## Branching & Pull Request Workflow

We use a clean `master`-first workflow paired with automated SemVer releases:

### Branches
- **`master`** — Integration branch. All changes must land on `master` via Pull Request before being released. Merging into `master` does **not** immediately publish a release.
- **`feat/<short-name>`** — New features or UX enhancements (e.g., `feat/oscilloscope-probe`, `feat/german-i18n`).
- **`fix/<short-name>`** — Bug fixes (e.g., `fix/74190-ripple-clock`, `fix/wayland-clipboard`).
- **`docs/<short-name>`**, **`chore/<short-name>`**, **`ci/<short-name>`** — Documentation, maintenance, or CI updates.

### Conventional Commits (Required for PR Titles)

Pull Request titles **must** follow the [Conventional Commits](https://www.conventionalcommits.org/) specification (enforced automatically by CI):

```text
<type>(<optional-scope>): <short imperative description>
```

Examples:
- `feat(diagram): show active-low bubble on inverted pins`
- `fix(sim): correct 74LS191 ripple clock polarity`
- `docs(readme): add Arch Linux dependency note`
- `refactor(ui): simplify board handle hit-testing`

Common types:
- `feat` — New user-facing feature (bumps minor version in `release-please`).
- `fix` — Bug fix (bumps patch version in `release-please`).
- `docs` — Documentation only.
- `refactor` — Code change that neither fixes a bug nor adds a feature.
- `test` — Adding or updating tests.
- `chore` / `ci` / `build` — Tooling, dependencies, or workflow updates.

Add `!` after the type/scope (e.g., `feat!: ...`) or a `BREAKING CHANGE:` footer for breaking changes.

---

## Automated Release Process

Releases are managed automatically by [`release-please`](https://github.com/googleapis/release-please):

1. When `feat/**` or `fix/**` PRs are merged into `master`, the `release-please` GitHub Action opens (or updates) a single Release PR titled **`chore: release <VERSION>`**.
2. That Release PR updates `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` and summarizes all unreleased features and fixes in the PR body.
3. Merging the Release PR automatically creates the Git tag (`v<VERSION>`), publishes the GitHub Release, and builds & attaches **Linux, Windows, and macOS** binaries under **Assets**.

---

## Local Development Setup

### Prerequisites
- Rust stable toolchain (edition 2021): https://www.rust-lang.org/tools/install
- On Linux, GTK3 development headers for `rfd` native file dialogs.

### Before Opening a PR

Please make sure all checks pass locally (these exact commands run in CI):

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Architecture Reference
- [`docs/SPEC.md`](docs/SPEC.md) — Clean-room specification of all 88 TTL chips, board pixel coordinates, wire geometry, and Version `0.9.7` `.txt` file format.
- `src/chips/` — Chip catalog, logic evaluators, and pinout/gate-schematic metadata.
- `src/model/` — Boards, ports, and orthogonal wires.
- `src/sim/` — Union-find netlist engine, contention checks, and simulation loop.
- `src/io/` — Version `0.9.7` `.txt` circuit parser/serializer and Cross Reference exporters.
- `src/ui/` — `eframe`/`egui` UI, canvas interaction state machine, and dialogs.
- `src/i18n.rs` — Runtime localization (`Português (Brasil)`, `English`, `Español`). When adding user-facing UI text, please add entries for all supported languages.

### File Compatibility Rule
Please keep `.txt` circuit file parsing and serialization strictly compatible with **Version `0.9.7`** files created by the original Windows simulator.
