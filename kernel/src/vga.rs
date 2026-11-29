//! VGA text-mode buffer at `0xb8000` (80 columns × 25 rows).
//!
//! Safe to call only after the CPU is in an environment where this physical
//! address is identity-mapped (typical post-bootloader long mode).

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;
const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;

/// Cyan-on-black attribute (holo accent vibe in text mode).
const ATTR_HOLO: u8 = 0x0b;

/// Clear the screen and write `text` at the top-left.
pub fn write_str(text: &str) {
    clear();
    let bytes = text.as_bytes();
    let len = bytes.len().min(BUFFER_WIDTH * BUFFER_HEIGHT);

    for (i, &byte) in bytes.iter().take(len).enumerate() {
        let ch = if byte.is_ascii_graphic() || byte == b' ' {
            byte
        } else {
            b'?'
        };
        write_cell(i, ch, ATTR_HOLO);
    }
}

/// Fill the VGA buffer with spaces.
pub fn clear() {
    for i in 0..(BUFFER_WIDTH * BUFFER_HEIGHT) {
        write_cell(i, b' ', ATTR_HOLO);
    }
}

fn write_cell(index: usize, byte: u8, attr: u8) {
    // SAFETY: VGA buffer is a well-known MMIO region; index is bounds-checked by callers.
    unsafe {
        let offset = index * 2;
        *VGA_BUFFER.add(offset) = byte;
        *VGA_BUFFER.add(offset + 1) = attr;
    }
}
