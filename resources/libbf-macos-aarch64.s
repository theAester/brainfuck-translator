    .extern _puts
    .extern _exit
    .extern _realloc
    .extern _write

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

    .globl write_byte
write_byte:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    // preserve x0/x1 (your “all other funcs” rule)
    sub     sp, sp, #32
    stp     x0, x1, [sp, #16]

    ldrb    w2, [x0]
    strb    w2, [sp, #15]

    mov     x0, #1
    add     x1, sp, #15
    mov     x2, #1
    bl      _write

    ldp     x0, x1, [sp, #16]
    add     sp, sp, #32

    ldp     x29, x30, [sp], #16
    ret


    // If you want libc input here, provide what you want to call (e.g. _read/_fgetc/_getchar).
    // For now: preserves x0/x1 and does nothing.
    .globl read_byte
read_byte:
    // Prologue
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    sub     sp, sp, #32

    // Save caller x0/x1
    stp     x0, x1, [sp, #16]

    // _read(fd=0, buf=caller_dst, count=1)
    mov     w0, #0               // fd = stdin
    ldr     x1, [sp, #16]       // buf = saved caller x0 (dst)
    mov     w2, #1               // count = 1
    bl      _read

    // Restore caller x0/x1 (void return)
    ldp     x0, x1, [sp, #16]

    // Epilogue
    add     sp, sp, #32
    ldp     x29, x30, [sp], #16
    ret

    .globl crash_out_of_bound
crash_out_of_bound:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    sub     sp, sp, #16

    adrp    x0, crash_msg@PAGE
    add     x0, x0, crash_msg@PAGEOFF
    bl      _puts

    mov     x0, #1
    bl      _exit
    b       .


    // ------------------------------------------------------------
    // init_ribbon
    // At end:
    //   x0 = ribbon_addr
    //   x1 = ribbon_addr + ribbon_len
    // ------------------------------------------------------------
    .globl init_ribbon
init_ribbon:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    sub     sp, sp, #48

    // old_len = ribbon_len
    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]               // x2 = old_len

    // old_ptr = ribbon_addr
    adrp    x3, ribbon_addr@PAGE
    add     x3, x3, ribbon_addr@PAGEOFF
    ldr     x3, [x3]               // x3 = old_ptr

    // new_ptr = realloc(old_ptr, old_len)
    mov     x0, x3
    mov     x1, x2
    bl      _realloc@PLT          // returns new_ptr in x0

    // ribbon_addr = new_ptr
    adrp    x4, ribbon_addr@PAGE
    add     x4, x4, ribbon_addr@PAGEOFF
    str     x0, [x4]

    // memset(new_ptr, 0, old_len) (byte loop)
    mov     x5, x0                 // dest = new_ptr

    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]               // x2 = old_len

    mov     x6, x2                 // count = old_len
    cbz     x6, .Li_done
.Li_loop:
    strb    wzr, [x5], #1
    subs    x6, x6, #1
    b.ne    .Li_loop
.Li_done:

    // Required final values:
    // x0 = ribbon_addr
    ldr     x0, [x4]              // x4 still points at ribbon_addr
    // x1 = ribbon_addr + ribbon_len
    add     x1, x0, x2

    add     sp, sp, #48
    ldp     x29, x30, [sp], #16
    ret


    // ------------------------------------------------------------
    // grow_ribbon
    // At end:
    //   x0 = ribbon_addr + old_len
    //   x1 = ribbon_addr + new_len
    // ------------------------------------------------------------
    .globl grow_ribbon
grow_ribbon:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    // Save only what we must keep for correct final x0/x1 computation.
    // (You required that all OTHER funcs preserve x0/x1, but grow_ribbon
    // is one of the exceptions: it must set x0/x1 as specified.)
    sub     sp, sp, #48

    // old_len = ribbon_len
    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]               // x2 = old_len

    add     x3, x2, x2            // x3 = new_len

    // new_len = old_len * 2
    // ribbon_len_1 = new_len - 1
    subs    x5, x3, #1
    adrp    x6, ribbon_len_1@PAGE
    add     x6, x6, ribbon_len_1@PAGEOFF
    str     x5, [x6]

    // old_ptr = ribbon_addr
    adrp    x7, ribbon_addr@PAGE
    add     x7, x7, ribbon_addr@PAGEOFF
    ldr     x7, [x7]               // x7 = old_ptr

    // realloc(old_ptr, new_len)
    mov     x0, x7
    mov     x1, x3
    bl      _realloc@PLT           // returns new_ptr in x0

    // ribbon_addr = new_ptr (store for later)
    adrp    x7, ribbon_addr@PAGE
    add     x7, x7, ribbon_addr@PAGEOFF
    str     x0, [x7]               // *ribbon_addr = new_ptr

    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]               // x2 = old_len

    add     x3, x2, x2            // x3 = new_len

    // ribbon_len = new_len
    adrp    x4, ribbon_len@PAGE
    add     x4, x4, ribbon_len@PAGEOFF
    str     x3, [x4]


    // zero bytes from (new_ptr + old_len) for (new_len - old_len)
    add     x8, x0, x2            // start = new_ptr + old_len
    sub     x9, x3, x2            // count = new_len - old_len
    cbz     x9, .Lg_done
.Lg_loop:
    strb    wzr, [x8], #1
    subs    x9, x9, #1
    b.ne    .Lg_loop
.Lg_done:

    // Required final values:
    // x0 = ribbon_addr + old_len
    // x1 = ribbon_addr + new_len
    //ldr     x0, [x7]              // x0 = ribbon_addr (new_ptr)
    add     x0, x0, x2            // x0 = new_ptr + old_len

    //ldr     x1, [x7]              // x1 = new_ptr
    mov     x1, x0
    add     x1, x1, x3            // x1 = new_ptr + new_len

    add     sp, sp, #48
    ldp     x29, x30, [sp], #16
    ret

    .globl init_ribbon

  /*
init_ribbon:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp

    sub     sp, sp, #16
    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]               // x2=old_len

    // old_ptr
    adrp    x3, ribbon_addr@PAGE
    add     x3, x3, ribbon_addr@PAGEOFF
    ldr     x3, [x3]               // x3=old_ptr

    // realloc(old_ptr, old_len)  (your original used realloc with old_len)
    mov     x0, x3
    mov     x1, x2
    bl      _realloc@PLT

    // new_ptr in x0 (clobbers preserved x0)
    mov     x7, x0

    adrp    x4, ribbon_addr@PAGE
    add     x4, x4, ribbon_addr@PAGEOFF
    str     x7, [x4]

    // memset(dest=new_ptr, 0, old_len)
    mov     x8, x7                 // dest
    mov     x1, x2                 // count
    cbz     x1, .Linit_done
.Linit_loop:
    strb    wzr, [x8], #1
    subs    x1, x1, #1
    b.ne    .Linit_loop
.Linit_done:

    ldr     x0, [x7]              

    ldr     x1, [x7]              
    add     x1, x1, x2            

    add     sp, sp, #48
    ldp     x29, x30, [sp], #16
    ret

*/
