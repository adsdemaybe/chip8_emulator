# CHIP-8 Emulator

A CHIP-8 and SUPER-CHIP emulator written in Rust using `winit` and `pixels`.

## Run

```bash
cargo run --release -- path/to/game.ch8
```

For example:

```bash
cargo run --release -- Airplane.ch8
```

## Controls

The emulator shows this mapping below the display while it runs:

```text
1 2 3 4: 1 2 3 C
Q W E R: 4 5 6 D
A S D F: 7 8 9 E
Z X C V: A 0 B F
```

The keys before the colon are physical keyboard keys. The keys after the colon are the corresponding CHIP-8 hexadecimal keypad values.

## Implemented Features

- Original 64x32 CHIP-8 display mode.
- SUPER-CHIP 128x64 display mode.
- SUPER-CHIP scrolling, 16x16 sprites, large fonts, RPL flags, and exit opcode.
- 60 Hz delay and sound timers.
- CPU execution scheduled independently from rendering.
- Release executable at `target/release/chip8_emulator` after `cargo build --release`.

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```
