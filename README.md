# HolOS

**See through the machine.**

HolOS is an educational open-source operating system kernel written in **Rust**.
It is built to learn — from freestanding `no_std` binaries to interrupts, memory,
tasks, and (eventually) a holographic glassmorphic desktop experiment.

> Not a Linux clone. A clear, documented path through what a kernel *is*.

![HolOS](site/assets/logo.svg)

## Quick start

### Preview the course site

```bash
python3 -m http.server 8080 --directory site
# open http://localhost:8080 — start the course from the homepage
# live: https://kawaiisane.github.io/holos/
```

The site is a full beginner course: **Setup → Kernel basics → Rust in parallel → Phases**.

### Boot the kernel in QEMU

```bash
rustup toolchain install nightly
rustup component add rust-src llvm-tools-preview
cargo install bootimage

cargo run -p holos_kernel
```

QEMU should show cyan **HolOS online** on a black VGA screen.

Build only (no QEMU):

```bash
cargo build -p holos_kernel
```

More detail: [`kernel/README.md`](kernel/README.md).

## Repository map

| Path | Purpose |
|------|---------|
| [`kernel/`](kernel/) | `#![no_std]` kernel crate |
| [`site/`](site/) | Glassmorphic holographic landing + docs |
| [`docs/`](docs/) | Architecture notes |
| [`LEARNING.md`](LEARNING.md) | Rust + kernel parallel syllabus |
| [`ROADMAP.md`](ROADMAP.md) | Long-term phases 0 → 7+ |

## Teaching path

Patterns follow [Writing an OS in Rust](https://os.phil-opp.com/) (Phil Opp),
adapted into this branded tree — learn the ideas, then make them yours.

## Roadmap (summary)

Site ✅ → First boot ✅ → **Interrupts ✅** → Memory → Multitasking → Userspace → Polish → Holo desktop (stretch)

Course modules: Setup · Basics · Interrupts · Parallel Rust — see [`site/course/`](site/course/).

## License

[MIT](LICENSE)

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md). Repo: [github.com/KawaiiSane/holos](https://github.com/KawaiiSane/holos).
