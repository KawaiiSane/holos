# holos_kernel

Freestanding Rust kernel for **HolOS** (`#![no_std]`, `#![no_main]`).

## Build

From the repository root:

```bash
cargo build -p holos_kernel --target x86_64-unknown-none
```

The default workspace [`.cargo/config.toml`](../.cargo/config.toml) already
selects `x86_64-unknown-none`.

## What works today (Phase 0)

- Panic handler
- `_start` entry that writes **HolOS online** to the VGA text buffer helpers
- Library module `vga` for 80×25 text mode

Without a bootloader, the raw ELF is not a bootable disk image. That is Phase 1.

## Phase 1 — QEMU hello (next)

Goal: QEMU shows the HolOS banner.

1. Install tools:

   ```bash
   cargo install bootimage
   rustup component add llvm-tools-preview
   ```

2. Follow [Phil Opp: A Minimal Rust Kernel](https://os.phil-opp.com/minimal-rust-kernel/)
   using this crate as your kernel package (add `bootloader` dependency, enable
   the `bootimage` runner in `.cargo/config.toml`).

3. Run:

   ```bash
   cargo run -p holos_kernel
   ```

Expected: VGA (or serial) output containing `HolOS online`.

## Layout

```text
src/
  main.rs    # entry + panic
  lib.rs     # crate root
  vga.rs     # VGA text buffer
```

Future modules (see repo `ROADMAP.md`): `interrupts/`, `memory/`, `sched/`, `syscall/`.
