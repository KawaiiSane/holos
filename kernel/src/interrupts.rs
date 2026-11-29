//! Interrupt Descriptor Table, PIC, and handlers.

use crate::gdt;
use crate::{print, println, serial_println};
use lazy_static::lazy_static;
use pic8259::ChainedPics;
use spin::Mutex;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};

pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = PIC_1_OFFSET + 8;

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum InterruptIndex {
    Timer = PIC_1_OFFSET,
    Keyboard,
}

impl InterruptIndex {
    const fn as_u8(self) -> u8 {
        self as u8
    }

}

pub static PICS: Mutex<ChainedPics> =
    Mutex::new(unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) });

static TICKS: Mutex<u64> = Mutex::new(0);

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        unsafe {
            idt.double_fault
                .set_handler_fn(double_fault_handler)
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }
        idt.page_fault.set_handler_fn(page_fault_handler);
        idt[InterruptIndex::Timer.as_u8()].set_handler_fn(timer_interrupt_handler);
        idt[InterruptIndex::Keyboard.as_u8()].set_handler_fn(keyboard_interrupt_handler);
        idt
    };
}

pub fn init_idt() {
    IDT.load();
}

pub fn init_pics() {
    unsafe {
        PICS.lock().initialize();
    }
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: BREAKPOINT\n{stack_frame:#?}");
    serial_println!("EXCEPTION: BREAKPOINT\n{stack_frame:#?}");
}

extern "x86-interrupt" fn double_fault_handler(
    stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    panic!("EXCEPTION: DOUBLE FAULT\n{stack_frame:#?}");
}

extern "x86-interrupt" fn page_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    use x86_64::registers::control::Cr2;

    println!("EXCEPTION: PAGE FAULT");
    println!("Accessed: {:?}", Cr2::read());
    println!("Error: {error_code:?}");
    println!("{stack_frame:#?}");
    serial_println!(
        "EXCEPTION: PAGE FAULT accessed={:?} err={error_code:?}",
        Cr2::read()
    );
    crate::hlt_loop();
}

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
    let ticks = {
        let mut t = TICKS.lock();
        *t += 1;
        *t
    };

    // ~18.2 Hz PIT: update the bottom VGA row about once per second.
    if ticks % 18 == 0 {
        let seconds = ticks / 18;
        let mut line = [b' '; 80];
        let prefix = b"timer online | seconds=";
        line[..prefix.len()].copy_from_slice(prefix);
        let n = write_u64_into(&mut line[prefix.len()..], seconds);
        let mid_at = prefix.len() + n;
        let mid = b" | ticks=";
        if mid_at + mid.len() < line.len() {
            line[mid_at..mid_at + mid.len()].copy_from_slice(mid);
            write_u64_into(&mut line[mid_at + mid.len()..], ticks);
        }
        let text = core::str::from_utf8(&line).unwrap_or("timer online");
        crate::vga::WRITER.lock().write_row(24, text.trim_end());
    }

    unsafe {
        PICS.lock()
            .notify_end_of_interrupt(InterruptIndex::Timer.as_u8());
    }
}

extern "x86-interrupt" fn keyboard_interrupt_handler(_stack_frame: InterruptStackFrame) {
    use x86_64::instructions::port::Port;

    let mut port = Port::new(0x60);
    let scancode: u8 = unsafe { port.read() };
    // Visible feedback on screen; full keymap comes later.
    print!(".");
    serial_println!("key scancode={scancode:#x}");

    unsafe {
        PICS.lock()
            .notify_end_of_interrupt(InterruptIndex::Keyboard.as_u8());
    }
}

fn write_u64_into(buf: &mut [u8], mut n: u64) -> usize {
    if buf.is_empty() {
        return 0;
    }
    if n == 0 {
        buf[0] = b'0';
        return 1;
    }
    let mut tmp = [0u8; 20];
    let mut i = 0;
    while n > 0 && i < tmp.len() {
        tmp[i] = b'0' + (n % 10) as u8;
        n /= 10;
        i += 1;
    }
    let mut out = 0;
    while i > 0 && out < buf.len() {
        i -= 1;
        buf[out] = tmp[i];
        out += 1;
    }
    out
}
