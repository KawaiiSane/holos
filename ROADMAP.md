# HolOS Roadmap

Educational Rust kernel — *see through the machine*.

```text
Phase 0 → 1 → 2 → 3 → 4 → 5 → 6 → 7+
Brand     Boot  IRQ  Mem  Tasks Sys  Polish Holo desktop
```

| Phase | Focus | Demo milestone | Parallel Rust learning |
|-------|--------|----------------|------------------------|
| **0** | Brand, repo, site, CI | Glass site opens locally; kernel stub builds | rustup, cargo, ownership |
| **1** | Freestanding boot | QEMU shows HolOS banner | `no_std`, panic, modules |
| **2** | GDT/IDT, timer, exceptions | Tick + handled page fault | `unsafe`, statics, spin locks |
| **3** | PMM, paging, heap | `Box` / `Vec` in kernel | alloc, alignment, slices |
| **4** | Scheduling | Two tasks alternate | context, `Send` / `Sync` intuition |
| **5** | Userspace + syscalls | Tiny `init` prints via syscall | ABI, ELF basics |
| **6** | Docs, tags, contributor path | `v0.1` release notes | rustdoc |
| **7+** | Framebuffer GUI (stretch) | Frosted panels on FB, holo shell | graphics, input, compositing |

## Phase notes

### Phase 0 — Brand & scaffold (current)

- MIT repo, glassmorphic site, learning syllabus
- `holos_kernel` freestanding crate builds for `x86_64-unknown-none`

### Phase 1 — Boot + Hello

- Bootloader integration (`bootloader` + `bootimage` or current Phil Opp path)
- VGA / serial: print `HolOS online`
- `cargo run` (or documented QEMU invocation) boots the image

### Phase 2 — Interrupts

- Interrupt descriptor table, double-fault stack
- PIT/APIC timer tick
- Keyboard optional

### Phase 3 — Memory

- Physical frame allocator from bootloader memory map
- Page tables / higher-half kernel
- Heap + `GlobalAlloc`

### Phase 4 — Tasks

- Context switch
- Cooperative then preemptive multitasking

### Phase 5 — Userspace

- Privilege rings, syscalls
- Minimal loader + `init`

### Phase 6 — Open-source polish

- Tagged release, CI green, contributor issues
- Architecture docs kept honest with the code

### Phase 7+ — Holo desktop (stretch)

Experimental linear framebuffer compositor inspired by the HolOS site:
translucent panels, cyan–teal accents, not required for HolOS to be “useful.”

## Explicitly later

Networking, full filesystems, SMP, real-hardware installers, crates.io publish.
