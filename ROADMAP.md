# HolOS Roadmap

Contributor-facing milestones. The **website** uses friendly module names
(Setup, Basics, Interrupts) — prefer that language in user docs.

```text
Site → First boot → Interrupts → Memory → Tasks → Syscalls → Polish → Holo UI
  ✅        ✅           ✅         next
```

| Milestone | Demo | Course module |
|-----------|------|----------------|
| Site & repo | Course opens on GitHub Pages | Hub |
| First boot | QEMU shows HolOS online | Setup + Basics |
| Interrupts | Timer line + breakpoint + keys | Interrupts |
| Memory | Paging + heap | (upcoming) |
| Multitasking | Two tasks alternate | (upcoming) |
| Userspace | Tiny init via syscall | (upcoming) |
| Polish | Tagged educational release | (upcoming) |
| Holo desktop | Framebuffer experiment | stretch |

## Notes

### Interrupts (current)

- GDT + TSS IST for double fault
- IDT: breakpoint, double fault, page fault, timer, keyboard
- PIC 8259 remapped; PIT ticks update VGA row 24
- Serial console on COM1

### Next: Memory

- Physical frame allocator from bootloader map
- Page tables / higher-half
- Kernel heap + `GlobalAlloc`

## Explicitly later

Networking, full FS, SMP, real-metal installers, bootloader 0.11 migration.
