# HolOS

**See through the machine.**

HolOS is an educational open-source operating system kernel written in **Rust**.
It is built to learn — from freestanding `no_std` binaries to interrupts, memory,
tasks, and (eventually) a holographic glassmorphic desktop experiment.

> Not a Linux clone. A clear, documented path through what a kernel *is*.

![HolOS](site/assets/logo.svg)

## Quick start

### Preview the site

```bash
python3 -m http.server 8080 --directory site
# open http://localhost:8080
```

### Build the kernel stub

```bash
rustup toolchain install nightly
rustup default nightly
rustup target add x86_64-unknown-none

cargo build -p holos_kernel --target x86_64-unknown-none
```

### Boot in QEMU (Phase 1)

Once `bootimage` is installed and the bootloader entry is wired (see
[`kernel/README.md`](kernel/README.md)):

```bash
cargo install bootimage
cargo run -p holos_kernel   # uses .cargo/config.toml runner when configured
```

Today the stub **compiles** as a freestanding binary and includes VGA text helpers
ready for a bootloader-powered QEMU session. Follow Phase 1 in [`ROADMAP.md`](ROADMAP.md).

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

0 Brand/site → 1 Boot/hello → 2 Interrupts → 3 Memory → 4 Tasks → 5 Syscalls → 6 Polish → **7+ Holo desktop (stretch)**

## License

[MIT](LICENSE)

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md). Replace `YOUR_USERNAME` in links after you
create the GitHub repository — then push when ready.
