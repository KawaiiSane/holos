#![no_std]
#![no_main]

use core::panic::PanicInfo;
use holos_kernel::{hlt_loop, println, serial_println, BANNER};

/// Bootloader entry — long mode is already set up.
#[no_mangle]
pub extern "C" fn _start() -> ! {
    holos_kernel::vga::WRITER.lock().clear();

    holos_kernel::init();

    println!("{BANNER}");
    println!("cpu interrupts enabled");
    println!("watch the bottom line for the timer");
    println!("press keys to see activity dots");
    serial_println!("{BANNER}");
    serial_println!("serial console ready");

    // Prove the breakpoint exception path is wired (non-fatal).
    x86_64::instructions::interrupts::int3();

    println!("still running after breakpoint");
    serial_println!("still running after breakpoint");

    hlt_loop()
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("HolOS panic: {info}");
    serial_println!("HolOS panic: {info}");
    hlt_loop()
}
