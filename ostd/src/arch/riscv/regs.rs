// SPDX-License-Identifier: MPL-2.0

//! Low-level RISC-V register access wrappers.
//! 
//! This module provides direct inline assembly-based access to RISC-V CSRs
//! to avoid compatibility issues with the external riscv crate's implementation.

use core::arch::asm;

/// Wrapper for scause register value that provides a .cause() method.
#[derive(Clone, Copy)]
pub(super) struct Scause(pub(super) usize);

impl Scause {
    /// Extract the cause code (lower bits, excluding the interrupt bit).
    #[inline]
    pub(super) fn cause(self) -> usize {
        self.0 & 0x7FFF_FFFF
    }
}

/// Convert a raw exception code to an Exception enum.
/// This avoids depending on the riscv crate's TryFrom implementation which may not work on all platforms.
#[inline]
pub(super) fn exception_from_code(code: usize) -> Option<riscv::interrupt::supervisor::Exception> {
    use riscv::interrupt::supervisor::Exception;
    
    match code {
        0 => Some(Exception::InstructionMisaligned),
        1 => Some(Exception::InstructionFault),
        2 => Some(Exception::IllegalInstruction),
        3 => Some(Exception::Breakpoint),
        4 => Some(Exception::LoadMisaligned),
        5 => Some(Exception::LoadFault),
        6 => Some(Exception::StoreMisaligned),
        7 => Some(Exception::StoreFault),
        8 => Some(Exception::UserEnvCall),
        9 => Some(Exception::SupervisorEnvCall),
        12 => Some(Exception::InstructionPageFault),
        13 => Some(Exception::LoadPageFault),
        15 => Some(Exception::StorePageFault),
        _ => None,
    }
}

/// Read the sstatus CSR (supervisor status register).
#[inline]
pub(super) fn read_sstatus() -> usize {
    let result: usize;
    unsafe {
        asm!("csrr {}, sstatus", out(reg) result, options(nostack, preserves_flags));
    }
    result
}

/// Write the sstatus CSR (supervisor status register).
#[inline]
pub(super) unsafe fn write_sstatus(value: usize) {
    unsafe {
        asm!("csrw sstatus, {}", in(reg) value, options(nostack, preserves_flags));
    }
}

/// Read and clear bits in the sstatus CSR.
#[inline]
pub(super) unsafe fn clear_sstatus_bits(value: usize) -> usize {
    let result: usize;
    unsafe {
        asm!("csrrc {}, sstatus, {}", out(reg) result, in(reg) value, options(nostack, preserves_flags));
    }
    result
}

/// Read the scause CSR (supervisor cause register).
#[inline]
pub(super) fn read_scause() -> Scause {
    let result: usize;
    unsafe {
        asm!("csrr {}, scause", out(reg) result, options(nostack, preserves_flags));
    }
    Scause(result)
}

/// Read the stval CSR (supervisor trap value register).
#[inline]
pub(super) fn read_stval() -> usize {
    let result: usize;
    unsafe {
        asm!("csrr {}, stval", out(reg) result, options(nostack, preserves_flags));
    }
    result
}

/// Set bits in the sie CSR (supervisor interrupt enable register).
#[inline]
pub(super) unsafe fn set_sie_bits(value: usize) {
    unsafe {
        asm!("csrrs x0, sie, {}", in(reg) value, options(nostack, preserves_flags));
    }
}

/// Clear bits in the sip CSR (supervisor interrupt pending register).
#[inline]
pub(super) unsafe fn clear_sip_bits(value: usize) {
    unsafe {
        asm!("csrrc x0, sip, {}", in(reg) value, options(nostack, preserves_flags));
    }
}

/// Write the satp CSR (supervisor address translation and protection register).
#[inline]
pub(super) unsafe fn write_satp(value: usize) {
    unsafe {
        asm!("csrw satp, {}", in(reg) value, options(nostack, preserves_flags));
    }
}

/// Read the satp CSR (supervisor address translation and protection register).
#[inline]
pub(super) fn read_satp() -> usize {
    let result: usize;
    unsafe {
        asm!("csrr {}, satp", out(reg) result, options(nostack, preserves_flags));
    }
    result
}

/// Set the STIE (supervisor timer interrupt enable) bit in the sie CSR.
#[inline]
pub(super) unsafe fn set_stimer_interrupt_enable() {
    const STIE: usize = 1 << 5;
    unsafe {
        set_sie_bits(STIE);
    }
}

/// Set the SEXT (supervisor external interrupt enable) bit in the sie CSR.
#[inline]
pub(super) unsafe fn set_sext_interrupt_enable() {
    const SEXT: usize = 1 << 9;
    unsafe {
        set_sie_bits(SEXT);
    }
}

/// Set the SSIE (supervisor software interrupt enable) bit in the sie CSR.
#[inline]
pub(super) unsafe fn set_ssoft_interrupt_enable() {
    const SSIE: usize = 1 << 1;
    unsafe {
        set_sie_bits(SSIE);
    }
}

/// Clear the SSIP (supervisor software interrupt pending) bit in the sip CSR.
#[inline]
pub(super) unsafe fn clear_ssoft_interrupt_pending() {
    const SSIP: usize = 1 << 1;
    unsafe {
        clear_sip_bits(SSIP);
    }
}

/// Check if the SIE (supervisor interrupt enable) bit is set in the sstatus CSR.
#[inline]
pub(super) fn sstatus_sie_enabled() -> bool {
    const SIE: usize = 1 << 1;
    (read_sstatus() & SIE) != 0
}

/// Enable supervisor-level interrupts by setting the SIE bit in sstatus.
#[inline]
pub(super) fn enable_interrupts() {
    const SIE: usize = 1 << 1;
    unsafe {
        asm!("csrrs x0, sstatus, {}", in(reg) SIE, options(nostack, preserves_flags));
    }
}

/// Disable supervisor-level interrupts by clearing the SIE bit in sstatus.
#[inline]
pub(super) fn disable_interrupts() {
    const SIE: usize = 1 << 1;
    unsafe {
        asm!("csrrc x0, sstatus, {}", in(reg) SIE, options(nostack, preserves_flags));
    }
}

/// Wait for interrupt using the WFI instruction.
#[inline]
pub(super) fn wait_for_interrupt() {
    unsafe {
        asm!("wfi", options(nostack, preserves_flags));
    }
}
