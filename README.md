# Neon Skull Calculator

A desktop calculator built in Rust with an animated cyberpunk interface.

## Features

- Neon cyan and magenta UI with a custom skull emblem and dark grid background
- Basic arithmetic, sign toggle, percentage, decimal input and backspace
- Keyboard input: digits, `+`, `-`, `*`, `/`, `%`, `.`, and `Enter`
- Pressing `=` triggers a particle explosion with expanding neon rings
- Windows release executable is built automatically by GitHub Actions

## Run on Windows

Install the stable Rust toolchain with [rustup](https://rustup.rs/), then open a terminal in the repository folder:

```powershell
cargo run
```

To build the standalone executable:

```powershell
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release
.\target\release\rust-calculator.exe
```

The executable is created at `target\release\rust-calculator.exe`.

## Download a CI build

Open the pull request or workflow run, scroll to **Artifacts**, and download `rust-calculator-windows-x86_64`. Extract the ZIP and run `rust-calculator.exe`.

The artifact is a Windows x86_64 build and is retained by GitHub Actions for 30 days.

## Project layout

- `src/calculator.rs` — arithmetic operations and unit tests
- `src/main.rs` — desktop UI, keyboard handling and explosion animation
- `.github/workflows/ci.yml` — formatting, checks, tests, Clippy and Windows executable artifact

## License

MIT
