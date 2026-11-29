# Contributing to HolOS

HolOS is an **educational** hobby OS. Contributions that teach clearly beat
clever one-liners.

## Ways to help

- Fix docs typos or clarify a learning step in `LEARNING.md` / `ROADMAP.md`
- Improve the glassmorphic site under `site/`
- Kernel work aligned with the current roadmap phase (Phase 2+ next)
- Issues labeled `good first issue`

## Development setup

1. Install [Rust](https://rustup.rs/) nightly + components (see `rust-toolchain.toml`):

   ```bash
   rustup toolchain install nightly
   rustup component add rust-src llvm-tools-preview
   ```

2. Install [QEMU](https://www.qemu.org/) (`qemu-system-x86_64`).

3. Install `bootimage`:

   ```bash
   cargo install bootimage
   ```

4. Build / run the kernel (custom target `x86_64-holos.json` via `.cargo/config.toml`):

   ```bash
   cargo build -p holos_kernel
   cargo run -p holos_kernel
   ```

5. Preview the site:

   ```bash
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
