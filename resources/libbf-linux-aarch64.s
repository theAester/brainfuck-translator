    .extern _puts
    .extern _exit
    .extern _realloc

    .data
    .globl ribbon_addr
ribbon_addr:
    .quad 0

    .globl ribbon_len
ribbon_len:
    .quad 1024

    .globl ribbon_len_1
ribbon_len_1:
    .quad 1023

    .globl crash_msg
crash_msg:
    .asciz "Runtime Exception: data cursor went out of bound (went before the beggining of the data ribbon). exiting."

    .text

    // ------------------------------------------------------------
    // Standard prologue:
    //   stp x29, x30, [sp, #-16]!
    //   mov x29, sp
    // Standard epilogue:
    //   ldp x29, x30, [sp], #16
    //   ret
    //
    // Plus: keep SP 16-byte aligned before any external call.
    // ------------------------------------------------------------

    .globl write_byte
write_byte:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    sub     sp, sp, #16            // local scratch (16 keeps alignment)
    str     x0, [sp, #0]
    str     x1, [sp, #8]

    ldrb    w2, [x0]
    uxtb    x2, w2
    strb    w2, [sp, #15]

    mov     x0, #1
    add     x1, sp, #15
    mov     x2, #1
    mov     x8, #64
    svc     #0

    ldr     x1, [sp, #8]
    ldr     x0, [sp, #0]
    add     sp, sp, #16

    ldp     x29, x30, [sp], #16
    ret


    .globl read_byte
read_byte:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    sub     sp, sp, #32            // local scratch
    str     x0, [sp, #0]
    str     x1, [sp, #8]

    mov     x2, x0                // dst ptr -> x2
    mov     x0, #0                // fd=0
    mov     x1, x2                // buf
    mov     x2, #1                // count
    mov     x8, #63               // SYS_read (macOS uses different syscalls; but keeping your intent)
    svc     #0

    ldr     x1, [sp, #8]
    ldr     x0, [sp, #0]
    add     sp, sp, #32

    ldp     x29, x30, [sp], #16
    ret


    .globl crash_out_of_bound
crash_out_of_bound:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    sub     sp, sp, #16           // align for call (and scratch)
    adrp    x0, crash_msg@PAGE
    add     x0, x0, crash_msg@PAGEOFF
    bl      _puts

    mov     x0, #1
    bl      _exit

    b       .                      // no return

    // (unreachable, but keep consistent)
    add     sp, sp, #16
    ldp     x29, x30, [sp], #16
    ret


    .globl grow_ribbon
grow_ribbon:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    sub     sp, sp, #16
    str     xzr, [sp, #0]         // (optional: avoid leaving uninitialized scratch)
    // your original body expects to “push” old_len/new_len into [sp,#0] and [sp,#8]
    // but you already overwrite [sp,#0] and [sp,#8] below, so this line is harmless.

    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]
    str     x2, [sp, #0]          // old_len

    add     x2, x2, x2             // new_len = old_len*2
    str     x2, [sp, #8]          // new_len

    adrp    x3, ribbon_len@PAGE
    add     x3, x3, ribbon_len@PAGEOFF
    str     x2, [x3]

    subs    x2, x2, #1
    adrp    x3, ribbon_len_1@PAGE
    add     x3, x3, ribbon_len_1@PAGEOFF
    str     x2, [x3]
    add     x2, x2, #1            // restore new_len

    adrp    x0, ribbon_addr@PAGE
    add     x0, x0, ribbon_addr@PAGEOFF
    ldr     x0, [x0]

    mov     x1, x2                // realloc arg2 = new_len
    bl      _realloc@PLT          // clobbers caller-saved regs; LR saved already

    ldr     x8, [sp, #8]          // new_len
    ldr     x9, [sp, #0]          // old_len
    add     sp, sp, #16

    adrp    x10, ribbon_addr@PAGE
    add     x10, x10, ribbon_addr@PAGEOFF
    str     x0, [x10]

    add     x0, x0, x9
    sub     x1, x8, x9

    cbz     x1, .Lgrow_done
.Lgrow_loop:
    strb    wzr, [x0], #1
    subs    x1, x1, #1
    b.ne    .Lgrow_loop
.Lgrow_done:
    adrp    x2, ribbon_addr@PAGE
    add     x2, x2, ribbon_addr@PAGEOFF
    ldr     x2, [x2]

    add     x0, x2, x9
    add     x1, x0, x8

    ldp     x29, x30, [sp], #16
    ret


    .globl init_ribbon
init_ribbon:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    sub     sp, sp, #16
    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]
    str     x2, [sp, #0]         // old_len

    adrp    x0, ribbon_addr@PAGE
    add     x0, x0, ribbon_addr@PAGEOFF
    ldr     x0, [x0]

    mov     x1, x2                // new_len = old_len
    bl      _realloc@PLT

    ldr     x3, [sp, #0]         // old_len
    add     sp, sp, #16

    adrp    x4, ribbon_addr@PAGE
    add     x4, x4, ribbon_addr@PAGEOFF
    str     x0, [x4]

    mov     x2, x0                // dest
    mov     x1, x3                // count

    cbz     x1, .Linit_done
.Linit_loop:
    strb    wzr, [x2], #1
    subs    x1, x1, #1
    b.ne    .Linit_loop
.Linit_done:

    adrp    x4, ribbon_addr@PAGE
    add     x4, x4, ribbon_addr@PAGEOFF
    ldr     x0, [x4]

    ldp     x29, x30, [sp], #16
    ret

