# HolOS Architecture

High-level sketch for an educational x86_64 kernel. Details grow with each phase.

## Boot flow (target)

```text
Firmware (BIOS/UEFI)
    → Bootloader (loads ELF kernel, sets up long mode / page tables)
        → holos_kernel::_start
            → early init (VGA/serial)
            → interrupts
            → memory
            → scheduler
            → (later) userspace init
```

## Address space (planned)

| Region | Role |
|--------|------|
| Identity / bootloader maps | Early physical access |
| Kernel higher-half | Kernel code, data, heap |
| User space (Phase 5+) | Per-process virtual memory |
| VGA text `0xb8000` | Early console (Phase 1 ✅ — HolOS online) |
| Framebuffer (Phase 7+) | Holo desktop pixels |

## Crate layout

- `holos_kernel` — freestanding binary + library modules (`vga`, later `interrupts`, `memory`, `sched`, `syscall`)
- Future: `shared` types between kernel and userspace

## Design principles

1. **Vertical slices** — every phase has a QEMU demo
2. **Safe wrappers over unsafe** — isolate raw MMIO and asm
3. **Docs match code** — update this file when reality changes
4. **Site mirrors architecture** — `site/docs/architecture.html`

## Phase 7 stretch

A linear framebuffer compositor with frosted-panel aesthetics matching the
HolOS website. Explicitly experimental.
