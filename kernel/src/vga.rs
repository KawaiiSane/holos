//! VGA text-mode buffer at `0xb8000` (80×25).

use core::fmt;
use lazy_static::lazy_static;
use spin::Mutex;

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;
const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
const ATTR_HOLO: u8 = 0x0b;

lazy_static! {
    pub static ref WRITER: Mutex<Writer> = Mutex::new(Writer {
        column: 0,
        row: 0,
        attr: ATTR_HOLO,
    });
}

pub struct Writer {
    column: usize,
    row: usize,
    attr: u8,
}

impl Writer {
    pub fn clear(&mut self) {
        for i in 0..(BUFFER_WIDTH * BUFFER_HEIGHT) {
            write_cell(i, b' ', self.attr);
        }
        self.column = 0;
        self.row = 0;
    }

    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column >= BUFFER_WIDTH {
                    self.new_line();
                }
                let idx = self.row * BUFFER_WIDTH + self.column;
                let ch = if byte.is_ascii_graphic() || byte == b' ' {
                    byte
                } else {
                    b'?'
                };
                write_cell(idx, ch, self.attr);
                self.column += 1;
            }
        }
    }

    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }

    /// Overwrite one screen row (used for live timer status).
    pub fn write_row(&mut self, row: usize, text: &str) {
        let row = row.min(BUFFER_HEIGHT - 1);
        for col in 0..BUFFER_WIDTH {
            write_cell(row * BUFFER_WIDTH + col, b' ', self.attr);
        }
        for (col, byte) in text.bytes().take(BUFFER_WIDTH).enumerate() {
            let ch = if byte.is_ascii_graphic() || byte == b' ' {
                byte
            } else {
                b'?'
            };
            write_cell(row * BUFFER_WIDTH + col, ch, self.attr);
        }
    }

    fn new_line(&mut self) {
        if self.row + 1 >= BUFFER_HEIGHT {
            // Simple scroll: move rows up one.
            for row in 1..BUFFER_HEIGHT {
                for col in 0..BUFFER_WIDTH {
                    let from = row * BUFFER_WIDTH + col;
                    let to = (row - 1) * BUFFER_WIDTH + col;
                    // SAFETY: VGA buffer bounds are fixed 80×25.
                    unsafe {
                        *VGA_BUFFER.add(to * 2) = *VGA_BUFFER.add(from * 2);
                        *VGA_BUFFER.add(to * 2 + 1) = *VGA_BUFFER.add(from * 2 + 1);
                    }
                }
            }
            for col in 0..BUFFER_WIDTH {
                write_cell((BUFFER_HEIGHT - 1) * BUFFER_WIDTH + col, b' ', self.attr);
            }
            self.row = BUFFER_HEIGHT - 1;
        } else {
            self.row += 1;
        }
        self.column = 0;
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

fn write_cell(index: usize, byte: u8, attr: u8) {
    // SAFETY: VGA MMIO; index is within 80×25 for all call sites.
    unsafe {
        let offset = index * 2;
        *VGA_BUFFER.add(offset) = byte;
        *VGA_BUFFER.add(offset + 1) = attr;
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    use x86_64::instructions::interrupts;

    interrupts::without_interrupts(|| {
        WRITER.lock().write_fmt(args).ok();
    });
}
