# Learning Rust + HolOS in Parallel

The friendly, subsectioned course lives on the website:

- Local: open `site/index.html` → **Start the course**
- Live: https://kawaiisane.github.io/holos/course/

This file is the short markdown mirror for the repo.

Do not wait until you “finish Rust” to touch the kernel. Let each HolOS phase
pull the next language idea.

## Weekly split (suggested)

- **~30%** — Rust Book / small host programs (`std`)
- **~70%** — HolOS kernel or site work

## Syllabus map

| When | Rust focus | HolOS focus | Resources |
|------|------------|-------------|-----------|
| Week 1 | Ownership, references, structs | Toolchain, freestanding binary, panic | [Rust Book](https://doc.rust-lang.org/book/) ch 1–5; [Phil Opp: Freestanding](https://os.phil-opp.com/freestanding-rust-binary/) |
| Week 2 | Modules, `Result` / `Option` | Boot + VGA/serial hello | [Minimal Kernel](https://os.phil-opp.com/minimal-rust-kernel/) |
| Week 3–4 | `unsafe`, raw pointers, `static` | Exceptions & interrupts | [CPU Exceptions](https://os.phil-opp.com/cpu-exceptions/) |
| Month 2 | Interior mutability, locks | Timer + keyboard | [Hardware Interrupts](https://os.phil-opp.com/hardware-interrupts/) |
| Month 3 | Allocators, slices, alignment | Paging + heap | [Paging](https://os.phil-opp.com/paging-introduction/) |
| Month 4 | Deeper `unsafe` wrappers | Scheduler | OSDev Wiki + HolOS `docs/` |
| Month 5+ | ABI / FFI mindset | Syscalls + userspace | xv6 (concepts), Phil Opp async later |

## Host practice (safe Rust)

Build tiny **host** tools first, then port ideas into `no_std`:

1. Bitmap page-frame freelist simulator
2. Ring buffer for “keyboard” bytes
3. Fake memory-map parser (Multiboot-style JSON → ranges)

## Learning log

Keep short notes (in issues or a personal journal):

- What is `#![no_std]`?
- Why does the VGA buffer live at `0xb8000`?
- What does a page table entry mean?

## Primary references

- [Writing an OS in Rust (Phil Opp)](https://os.phil-opp.com/)
- [OSDev Wiki](https://wiki.osdev.org/)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) (when you hit `unsafe`)
