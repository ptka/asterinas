/* SPDX-License-Identifier: MPL-2.0 */

// The boot routine executed by the bootstrap processor (BSP) on RISC-V 32-bit (Sv32).
// This is a minimal implementation.

SATP_MODE_SV32         = 1 << 31

PAGE_SHIFT             = 12
L1_PAGE_SHIFT          = 22

KERNEL_VMA_OFFSET      = 0xc0000000

.section ".boot", "awx", @progbits

.option push
.option norelax

.global _start
_start:
    // Arguments passed from SBI:
    //   a0 = hart id
    //   a1 = device tree paddr
    // We do not touch them here. They are passed to the Rust entrypoint `riscv_boot`.

    // For riscv32, we use Sv32 (2-level page tables).
    // Set up the Sv32 page table with the kernel at the high half.
    
    // Discover the physical load address
    lla    t0, _start
    li     t1, (1 << L1_PAGE_SHIFT) - 1
    and    t1, t0, t1
    bnez   t1, bsp_unreachable_pa

.extern __kernel_end
    lla    t2, __kernel_end - KERNEL_VMA_OFFSET
    // For riscv32 Sv32, the addressable range is 4 GiB (0x100000000)
    // We can't use li for 1 << 32 on riscv32, so we use lui to load the high bits
    lui    t1, 0x1
    bgtu   t2, t1, bsp_unreachable_pa

    // Compute the offset from the physical load address to the fixed virtual address.
    lui    t1, %hi(_start + KERNEL_VMA_OFFSET)
    addi   t1, t1, %lo(_start + KERNEL_VMA_OFFSET)
    sub    t1, t1, t0
    lla    t3, __kernel_loaded_offset - KERNEL_VMA_OFFSET
    sw     t1, 0(t3)

    // Map the kernel at 0xc0000000 (high half), starting at Sv32 level-1 index 3
    // bsp_boot_l1pt[3] = (PPN(bsp_boot_l2pt) << 10) | 0x1
    lla    t3, bsp_boot_l1pt
    addi   t3, t3, 3 * 4  // Index 3 for high half
    
    lla    t0, bsp_boot_l2pt
    srli   t0, t0, PAGE_SHIFT
    slli   t0, t0, 10
    ori    t0, t0, 0x1  // Set valid bit
    sw     t0, 0(t3)

    // Make the newly written page tables visible
    sfence.vma

    // Load the Sv32 page table
    lla    t0, bsp_boot_l1pt
    li     t1, SATP_MODE_SV32
    srli   t0, t0, PAGE_SHIFT
    or     t0, t0, t1
    csrw   satp, t0

    // Check if the write to satp succeeds
    csrr   t1, satp
    bne    t0, t1, bsp_unreachable_pa

    sfence.vma

    // Update SP/PC to use the virtual address
    lui    sp, %hi(boot_stack_top + KERNEL_VMA_OFFSET)
    addi   sp, sp, %lo(boot_stack_top + KERNEL_VMA_OFFSET)
    lui    t0, %hi(bsp_boot_virt)
    addi   t0, t0, %lo(bsp_boot_virt)
    jr     t0

bsp_unreachable_pa:
    j      bsp_unreachable_pa

.balign 4096
bsp_boot_l1pt:
    .zero 4 * 1024  // 1024 entries × 4 bytes = 4 KiB

.balign 4096
bsp_boot_l2pt:
    .zero 1024 * 1024  // 1024 entries × 4 bytes = 4 KiB

.data

.balign 4
.global __kernel_loaded_offset
__kernel_loaded_offset:
    .long 0

.section ".boot.stack", "aw", @nobits

boot_stack_bottom:
    .balign 4096
    .skip 0x40000  // 256 KiB
boot_stack_top:

.text

bsp_boot_virt:
    // Load the address range of the BSS section
.extern __bss
    lla     t0, __bss
.extern __bss_end
    lla     t1, __bss_end

    // Initialize the BSS section
bsp_zero_bss_loop:
    bgeu    t0, t1, bsp_zero_bss_end
    sb      zero, 0(t0)
    addi    t0, t0, 1
    j       bsp_zero_bss_loop
bsp_zero_bss_end:

    // Initialize GP to the CPU-local storage's base address
.extern __cpu_local_start
    lla    gp, __cpu_local_start

.option pop

    // Jump into Rust code
    lla    t0, riscv_boot
    jr     t0

bsp_unreachable_va:
    j      bsp_unreachable_va
