# holos_kernel

Freestanding Rust kernel for **HolOS** (`#![no_std]`, `#![no_main]`).

## Prerequisites

```bash
rustup toolchain install nightly
rustup component add rust-src llvm-tools-preview
cargo install bootimage
# qemu-system-x86_64 on PATH
```

## Run

```bash
cargo run -p holos_kernel
# optional serial logs:
cargo run -p holos_kernel -- -serial stdio
```

You should see the HolOS banner, a handled breakpoint, and a bottom VGA line that updates with the timer. Keys print dots.

## Layout

```text
src/
  main.rs         # _start, panic
  lib.rs          # init + modules
  vga.rs          # text console + print!
  serial.rs       # COM1 + serial_print!
  gdt.rs          # GDT + TSS (double-fault stack)
  interrupts.rs   # IDT, PIC, timer, keyboard
```

## Learn the concepts

Course lessons (no jargon dump): `site/course/` — especially **Setup**, **Basics**, and **Interrupts**.
