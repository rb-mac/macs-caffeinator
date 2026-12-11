# Mac's Caffeinator

A cross-platform caffeinator written in Rust.

## Purpose

`macs-caffeinator` keeps your machine awake so it does not lock, sleep, or start the screensaver while you are away. Every 30 to 290 seconds it nudges the mouse by one pixel and logs a random (and slightly unhinged) progress message, such as:

```
14:32:07: Coffee stirred - heart rate skyrockets!!
14:37:44: Jazz turned to 11 - patient shakes!
```

It runs as a terminal UI (built with `pancurses`) showing a scrolling activity log, ASCII art of a coffee-loving skeleton, and an animated progress bar along the bottom. It is a fun, self-contained alternative to tools like `caffeinate` or `Caffeine`, and works on any platform supported by Rust, `pancurses`, and `enigo`.

## Requirements

- A Rust toolchain (2024 edition), e.g. installed via [rustup](https://rustup.rs)
- A terminal of at least **70 columns x 15 rows** (the app refuses to start otherwise)
- On Linux, the `ncurses` development package may be needed to build `pancurses` (e.g. `sudo apt install libncurses-dev`)
- Accessibility/input permissions may be required on macOS for the synthetic mouse input (`enigo`)

## Building

```sh
git clone https://github.com/rb-mac/macs-caffeinator.git
cd macs-caffeinator
cargo build --release
```

## Running

```sh
cargo run --release
```

Or run the built binary directly:

```sh
./target/release/caffee
```

Press **Ctrl+C** to exit.

## Project structure

- `src/main.rs` - the whole application: TUI rendering, event loop, and mouse nudging
- `Cargo.toml` - package manifest (`caffee` v0.1.0); dependencies: `chrono`, `enigo`, `pancurses`, `rand`
