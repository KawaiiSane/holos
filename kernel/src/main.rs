#![no_std]
#![no_main]

use core::panic::PanicInfo;
use holos_kernel::{vga, BANNER};

/// Bootloader / freestanding entry point.
///
/// Linked as `_start` so a Phase 1 bootloader can jump here after long mode setup.
#[no_mangle]
pub extern "C" fn _start() -> ! {
    vga::write_str(BANNER);
    halt()
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    vga::write_str("HolOS panic");
    halt()
}

fn halt() -> ! {
    loop {
        // SAFETY: `hlt` waits for the next interrupt; fine in a bare loop.
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}
