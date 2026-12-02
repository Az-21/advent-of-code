# Advent of Code

## Repository Layout

```text
advent-of-code/
|-- Cargo.toml              # Virtual workspace root, shared dependencies, profiles, and lints
|-- clippy.toml             # Workspace-wide Clippy configuration
|-- crates/
|   `-- common/             # Shared puzzle ID, error, input loading, and runner utilities
|-- inputs/                 # Git-ignored personal puzzle inputs (inputs/<year>/day<dd>.txt)
`-- year/
    `-- 2026/               # Year crate
        |-- Cargo.toml
        `-- src/
            `-- bin/
                `-- day01/
                    |-- main.rs
                    `-- solver/
                        |-- mod.rs
                        `-- tests.rs
```

## Puzzle Inputs

Personal puzzle inputs are excluded from version control in accordance with Advent of Code guidelines. Save each personal input at `inputs/<year>/day<dd>.txt` (for example `inputs/2026/day01.txt`), or pass `--input <path>` when running a day binary.

Small example inputs live inline inside each day's `solver/tests.rs` so `cargo test` runs on a fresh clone without local input files. Optional tests that read your personal input are marked `#[ignore = "requires local puzzle input"]`.

## Running and Testing Solutions

Cargo compiles and tests a single day binary without building sibling days or archived years:

```powershell
# Run example tests for a single day
cargo test -p year2026 --bin day01

# Run local personal-input tests for a single day
cargo test -p year2026 --bin day01 -- --ignored

# Run a day binary (supports --part 1|2|both, --input <path>, --timing, --no-timing, --help)
cargo run -p year2026 --bin day01
cargo run --profile fast -p year2026 --bin day01 -- --part 1
cargo run --release -p year2026 --bin day01

# Run Clippy on a single day
cargo clippy -p year2026 --bin day01 --tests -- -D warnings
```

Run the full validation loop on the active workspace members (`crates/common` and the active year in `default-members`):

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Add `--workspace` to Clippy and test commands to validate archived years as well.

## Adding a New Day or Year

To add a new day inside an existing year (for example `day02` in `2026`), create `year/2026/src/bin/day02/` with `main.rs`, `solver/mod.rs`, and `solver/tests.rs` following `day01`. Cargo discovers the new binary automatically.

To start a new year (for example `2027`), create `year/2027/Cargo.toml` with `name = "year2027"` inheriting workspace settings (`[lints] workspace = true`), add your first day binary under `year/2027/src/bin/day01/`, and update `default-members` in `Cargo.toml` to point at `year/2027`.
