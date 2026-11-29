# holos_kernel

Freestanding Rust kernel for **HolOS** (`#![no_std]`, `#![no_main]`).

## Prerequisites

```bash
rustup toolchain install nightly
rustup component add rust-src llvm-tools-preview
cargo install bootimage
# also: qemu-system-x86_64
```

## Build

From the repository root (custom target [`x86_64-holos.json`](../x86_64-holos.json) is the workspace default):

```bash
cargo build -p holos_kernel
```

## Run in QEMU

```bash
cargo run -p holos_kernel
```

Uses the `bootimage` runner from [`.cargo/config.toml`](../.cargo/config.toml). You should see **HolOS online** in cyan VGA text.

Or build the disk image explicitly:

```bash
cargo bootimage -p holos_kernel
qemu-system-x86_64 -drive format=raw,file=target/x86_64-holos/debug/bootimage-holos_kernel.bin
```

## What works (Phase 1)

- `bootloader` 0.9 + `bootimage` (Phil Opp second-edition path)
- Panic handler
- `_start` writes **HolOS online** via VGA text mode (`0xb8000`)
- Library module `vga`

## Layout

```text
src/
  main.rs    # entry + panic
  lib.rs     # crate root
  vga.rs     # VGA text buffer
```

Next (Phase 2): interrupts / IDT / timer — see repo `ROADMAP.md`.
