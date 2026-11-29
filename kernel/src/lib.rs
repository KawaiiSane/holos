#![no_std]

//! HolOS kernel library — freestanding building blocks.
//!
//! Phase 0 ships VGA text helpers. Later phases add interrupts, memory, and scheduling.

pub mod vga;

/// Kernel banner written to early consoles.
pub const BANNER: &str = "HolOS online";
