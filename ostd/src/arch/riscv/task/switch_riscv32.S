/* SPDX-License-Identifier: MPL-2.0 */

.text

.global context_switch
.type context_switch, @function
context_switch: # (nxt: *const TaskContext, cur: *mut TaskContext)
  # Save cur's register (32-bit)
  sw  ra, 0x34(a1) # return address
  sw  sp, 0x0(a1)
  sw  s0, 0x4(a1)
  sw  s1, 0x8(a1)
  sw  s2, 0xc(a1)
  sw  s3, 0x10(a1)
  sw  s4, 0x14(a1)
  sw  s5, 0x18(a1)
  sw  s6, 0x1c(a1)
  sw  s7, 0x20(a1)
  sw  s8, 0x24(a1)
  sw  s9, 0x28(a1)
  sw  s10, 0x2c(a1)
  sw  s11, 0x30(a1)
  # Fallthrough

.global first_context_switch
.type first_context_switch, @function
first_context_switch: # (nxt: *const TaskContext)
  # Restore nxt's registers (32-bit)
  lw  ra, 0x34(a0) # return address
  lw  sp, 0x0(a0)
  lw  s0, 0x4(a0)
  lw  s1, 0x8(a0)
  lw  s2, 0xc(a0)
  lw  s3, 0x10(a0)
  lw  s4, 0x14(a0)
  lw  s5, 0x18(a0)
  lw  s6, 0x1c(a0)
  lw  s7, 0x20(a0)
  lw  s8, 0x24(a0)
  lw  s9, 0x28(a0)
  lw  s10, 0x2c(a0)
  lw  s11, 0x30(a0)

  ret
.size context_switch, .-context_switch
.size first_context_switch, .-first_context_switch

.global kernel_task_entry_wrapper
.type kernel_task_entry_wrapper, @function
kernel_task_entry_wrapper:
  .cfi_startproc
  .cfi_undefined ra # mark return address as undefined to indicate end of call stack
  call kernel_task_entry
  .cfi_endproc
.size kernel_task_entry_wrapper, .-kernel_task_entry_wrapper
