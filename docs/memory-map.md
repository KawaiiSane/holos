# Memory Map Notes

Placeholder for Phase 3. After the bootloader hands off a memory map:

1. Parse usable RAM regions
2. Reserve kernel + bootloader frames
3. Bitmap or freelist physical allocator
4. Build page tables; enable heap

Until then, early output uses the VGA text buffer at physical address
`0xb8000` (80×25 cells, character + attribute byte).

See [OSDev: Memory Management](https://wiki.osdev.org/Memory_Management) and
Phil Opp’s paging posts when you reach Phase 3.
