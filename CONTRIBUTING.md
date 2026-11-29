# Contributing to HolOS

HolOS is an **educational** hobby OS. Contributions that teach clearly beat
clever one-liners.

## Ways to help

- Fix docs typos or clarify a learning step in `LEARNING.md` / `ROADMAP.md`
- Improve the glassmorphic site under `site/`
- Kernel work aligned with the current roadmap phase
- Issues labeled `good first issue`

## Development setup

1. Install [Rust](https://rustup.rs/) (nightly) and the `x86_64-unknown-none` target:

   ```bash
   rustup toolchain install nightly
   rustup default nightly
   rustup target add x86_64-unknown-none
   rustup component add rust-src llvm-tools-preview
   ```

2. Install [QEMU](https://www.qemu.org/) (`qemu-system-x86_64`).

3. Optional (Phase 1 boot image):

   ```bash
   cargo install bootimage
   ```

4. Build the kernel stub:

   ```bash
   cargo build -p holos_kernel --target x86_64-unknown-none
   ```

5. Preview the site:

   ```bash
   # from repo root — any static server
   python3 -m http.server 8080 --directory site
   ```

## Pull requests

- Keep PRs focused on one phase or one docs topic
- Prefer explanatory comments where hardware behavior is non-obvious
- Do not paste large third-party tutorial code without attribution
- Update `ROADMAP.md` if you complete a milestone

## Code style

- Rust: `cargo fmt` before you push
- Site: match existing CSS variables; avoid purple-default AI themes
- Commit messages: short “why”, Conventional Commits welcome (`feat:`, `docs:`)

## License

By contributing, you agree your work is licensed under the MIT License.
