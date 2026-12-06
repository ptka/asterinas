// SPDX-License-Identifier: MPL-2.0

//! The timer support.

use core::{
    arch::asm,
    sync::atomic::{AtomicUsize, Ordering},
};

use spin::Once;

use crate::{
    arch::{self, boot::DEVICE_TREE, cpu::extension::IsaExtensions, trap::TrapFrame},
    irq::IrqLine,
    timer::TIMER_FREQ,
};

pub(super) static TIMER_IRQ: Once<IrqLine> = Once::new();

static TIMEBASE_FREQ: AtomicUsize = AtomicUsize::new(0);
static TIMER_INTERVAL: AtomicUsize = AtomicUsize::new(0);

/// Initializes the timer module on the BSP.
///
/// # Safety
///
/// This function is safe to call on the following conditions:
///  1. It is called once and at most once at a proper timing in the boot context
///     of the BSP.
///  2. It is called before any other public functions of this module is called.
pub(super) unsafe fn init_on_bsp() {
    TIMEBASE_FREQ.store(
        DEVICE_TREE
            .get()
            .unwrap()
            .cpus()
            .next()
            .unwrap()
            .timebase_frequency() as usize,
        Ordering::Relaxed,
    );
    TIMER_INTERVAL.store(
        (TIMEBASE_FREQ.load(Ordering::Relaxed) as u64 / TIMER_FREQ) as usize,
        Ordering::Relaxed,
    );
    if is_sstc_enabled() {
        // SAFETY: Mutating the static variable `SET_NEXT_TIMER_FN` is safe here
        // because we ensure that it is only modified during the initialization
        // phase of the timer.
        unsafe {
            SET_NEXT_TIMER_FN = set_next_timer_sstc;
        }
    }

    TIMER_IRQ.call_once(|| {
        let mut timer_irq = IrqLine::alloc().unwrap();
        timer_irq.on_active(timer_callback);

        timer_irq
    });

    // SAFETY: The caller ensures that this is only called once on the
    // bootstrapping hart.
    unsafe { init_current_hart() };
}

/// Initializes the timer on this AP.
///
/// # Safety
///
/// This function must be called on an AP that hasn't called this function.
pub(super) unsafe fn init_on_ap() {
    // SAFETY: The caller ensures that this is only called once on the
    // current application hart.
    unsafe { init_current_hart() };
}

/// Initializes the timer on the current hart.
///
/// # Safety
///
/// This function must be called on a hart that hasn't called this function.
unsafe fn init_current_hart() {
    set_next_timer();
    // SAFETY: Accessing the `sie` CSR to enable the timer interrupt is safe
    // here because this function is only called during timer initialization,
    // and we ensure that only the timer interrupt bit is set without affecting
    // other interrupt sources.
    unsafe {
        super::regs::set_stimer_interrupt_enable();
    }
}

fn timer_callback(trapframe: &TrapFrame) {
    crate::timer::call_timer_callback_functions(trapframe);

    set_next_timer();
}

fn set_next_timer() {
    // SAFETY: Calling the `SET_NEXT_TIMER_FN` function pointer is safe here
    // because we ensure that it is set to a valid function during the timer
    // initialization, and we never modify it after that.
    unsafe {
        SET_NEXT_TIMER_FN();
    }
}

#[cfg(all(target_arch = "riscv32"))]
#[inline(always)]
pub(super) fn read_time64() -> u64 {
    // On RV32I, the time register is split into time (low) and timeh (high)
    // We need to read them carefully to handle overflow
    let hi_first: u32;
    let lo: u32;
    let hi_second: u32;
    
    unsafe {
        asm!(
            "rdtime {lo}",
            "rdtimeh {hi1}",
            "rdtime {hi2}",
            lo = out(reg) lo,
            hi1 = out(reg) hi_first,
            hi2 = out(reg) hi_second,
            options(nostack, preserves_flags),
        );
    }
    
    // If high word changed during low word read, re-read to get consistent pair
    let hi = if hi_second != hi_first {
        let lo_retry: u32;
        unsafe {
            asm!(
                "rdtime {lo}",
                lo = out(reg) lo_retry,
                options(nostack, preserves_flags),
            );
        }
        ((hi_second as u64) << 32) | (lo_retry as u64)
    } else {
        ((hi_first as u64) << 32) | (lo as u64)
    };
    
    hi
}

#[cfg(all(target_arch = "riscv64"))]
#[inline(always)]
pub(super) fn read_time64() -> u64 {
    // For RV64I, use inline assembly to read the time CSR directly
    // This avoids the dependency on the riscv crate's implementation
    let result: u64;
    unsafe {
        asm!("csrr {}, time", out(reg) result, options(nostack, preserves_flags));
    }
    result
}

static mut SET_NEXT_TIMER_FN: fn() = set_next_timer_sbi;

fn set_next_timer_sbi() {
    sbi_rt::set_timer(get_next_when() as u64);
}

fn set_next_timer_sstc() {
    // SAFETY: Setting the next timer using the `stimecmp` CSR is safe here
    // because we are using the `stimecmp` CSR to set the next timer interrupt
    // only when we're handling a timer interrupt, which is a standard operation
    // specified by RISC-V SSTC extension.
    #[cfg(target_arch = "riscv32")]
    unsafe {
        asm!("csrrw {}, stimecmp, {}", out(reg) _, in(reg) get_next_when() as u32);
    }
    #[cfg(not(target_arch = "riscv32"))]
    unsafe {
        asm!("csrrw {}, stimecmp, {}", out(reg) _, in(reg) get_next_when());
    }
}

fn is_sstc_enabled() -> bool {
    arch::cpu::extension::has_extensions(IsaExtensions::SSTC)
}

#[cfg(target_arch = "riscv32")]
fn get_next_when() -> u32 {
    let current = read_time64() as u32;
    let interval = TIMER_INTERVAL.load(Ordering::Relaxed) as u32;
    current + interval
}

#[cfg(not(target_arch = "riscv32"))]
fn get_next_when() -> u64 {
    let current = read_time64();
    let interval = TIMER_INTERVAL.load(Ordering::Relaxed);
    current + interval as u64
}

pub(crate) fn get_timebase_freq() -> u64 {
    TIMEBASE_FREQ.load(Ordering::Relaxed) as u64
}
