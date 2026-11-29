#![no_std]
#![feature(abi_x86_interrupt)]

//! HolOS kernel library — freestanding building blocks for learning OS internals.

pub mod gdt;
pub mod interrupts;
pub mod serial;
pub mod vga;

/// Early banner string.
pub const BANNER: &str = "HolOS online";

/// Bring up GDT, IDT, PIC, then enable CPU interrupts.
pub fn init() {
    gdt::init();
    interrupts::init_idt();
    interrupts::init_pics();
    x86_64::instructions::interrupts::enable();
}

/// Idle until the next interrupt.
pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}
