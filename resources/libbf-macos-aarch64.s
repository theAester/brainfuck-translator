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
    .globl write_byte
write_byte:
    // pushq %rdi; pushq %rbx; sub $8, %rsp
    sub     sp, sp, #16
    str     x0, [sp, #0]
    str     x1, [sp, #8]

    // movzbq (%rdi), %rax  -> x0 holds ptr argument
    ldrb    w2, [x0]          // w2 = *(uint8_t*)ptr
    uxtb    x2, w2             // x2 = zero-extended byte (optional)
    // mov %al, 7(%rsp)  -> put it at [sp+8] area +? In x86 it used 7(%rsp) (inside scratch)
    // We'll just store it at [sp+15] byte like a buffer.
    // Use 8 bytes at [sp+0..7] as scratch; put byte at [sp+15] requires extra care.
    // Simpler: reserve 16 bytes and create a 1-byte buffer at [sp+15].
    strb    w2, [sp, #15]

    // sys_write(fd=1, buf=&scratch, count=1)
    // AArch64 syscall ABI:
    // x8 = syscall number
    // x0 = arg1, x1 = arg2, x2 = arg3, x3.. = others
    mov     x0, #1                 // fd=1
    add     x1, sp, #15           // buf
    mov     x2, #1                 // count=1
    mov     x8, #64                // SYS_write
    svc     #0

    // add $8, %rsp; popq %rbx; popq %rdi
    ldr     x1, [sp, #8]
    ldr     x0, [sp, #0]
    add     sp, sp, #16
    ret


    .globl read_byte
read_byte:
    // pushq %rdi; pushq %rbx; sub $16, %rsp
    sub     sp, sp, #32
    str     x0, [sp, #0]     // save original ptr (like your %rdi)
    str     x1, [sp, #8]     // save %rbx

    // mov %rdi, %rsi        # buf = dst pointer (save)
    mov     x2, x0           // x2 = dst ptr

    // mov $0, %rdi          # fd = 0 (stdin)
    mov     x0, #0           // fd=0

    // mov $1, %rdx          # count = 1
    mov     x2, x2           // dst is actually arg2 for syscall; keep:
    // For syscall: x0=fd, x1=buf, x2=count
    mov     x1, x2           // buf = dst ptr
    mov     x2, #1           // count=1

    // mov $0, %rax          # SYS_read = 0  (but on AArch64 Linux it's 63)
    mov     x8, #63          // SYS_read
    svc     #0

    ldr     x1, [sp, #8]
    ldr     x0, [sp, #0]
    add     sp, sp, #32
    ret


    .globl crash_out_of_bound
crash_out_of_bound:
    // sub $8, %rsp align stack before call
    sub     sp, sp, #16
    //ldr     x0, =crash_msg
    adrp x0, crash_msg@PAGE
    add  x0, x0, crash_msg@PAGEOFF
    bl      _puts

    // mov $1, %edi ; call exit
    mov     x0, #1
    bl      _exit

    // hlt
    b       .



    .globl grow_ribbon
grow_ribbon:
    // x86: mov ribbon_len, %rax; pushq %rax
    // We'll use x2 as temp for old_len and store it on stack.
    sub     sp, sp, #16
    //ldr     x2, =ribbon_len
    //ldr     x2, [x2]        // x2 = old_len
    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]
    str     x2, [sp, #0]   // push old_len

    // add %rax, %rax => new_len = old_len*2
    add     x2, x2, x2     // x2 = new_len
    str     x2, [sp, #8]   // push new_len

    // mov %rax, ribbon_len ; dec %rax ; mov %rax, ribbon_len_1 ; inc %rax
    //ldr     x3, =ribbon_len
    //str     x2, [x3]        // ribbon_len = new_len
    adrp    x3, ribbon_len@PAGE
    add     x3, x3, ribbon_len@PAGEOFF
    str     x2, [x3]

    subs    x2, x2, #1
    //ldr     x3, =ribbon_len_1
    //str     x2, [x3]        // ribbon_len_1 = new_len-1
    adrp    x3, ribbon_len_1@PAGE
    add     x3, x3, ribbon_len_1@PAGEOFF
    str     x2, [x3]
    add     x2, x2, #1     // restore x2 back to new_len

    // realloc(old_ptr=%rdi, new_len=%rsi)
    // x86: mov ribbon_addr, %rdi ; mov %rax, %rsi ; call realloc@PLT
    //ldr     x0, =ribbon_addr
    //ldr     x0, [x0]        // x0 = old_ptr (rdi)
    adrp    x0, ribbon_addr@PAGE
    add     x0, x0, ribbon_addr@PAGEOFF
    str     x0, [x0]

    mov     x1, x2          // x1 = new_len (rbx/some temp) for realloc arg2

    bl      _realloc@PLT
    // return new_ptr in x0

    // popq %r9 ; popq %r8
    ldr     x8, [sp, #8]    // r9 = new_len
    ldr     x9, [sp, #0]    // r8 = old_len
    add     sp, sp, #16

    // mov %rax, ribbon_addr
    //ldr     x10, =ribbon_addr
    //str     x0, [x10]       // ribbon_addr = new_ptr
    adrp    x10, ribbon_addr@PAGE
    add     x10, x10, ribbon_addr@PAGEOFF
    str     x0, [x10]

    // lea (%rax,%r8), %rdi => dest_end = new_ptr + old_len
    add     x0, x0, x9      // x0 = new_ptr + old_len (like rdi)

    // mov %r9, %rcx ; sub %r8, %rcx => rcx = old_len
    // In x86: rcx = new_len - old_len = old_len
    sub     x1, x8, x9      // x1 = old_len (acts like rcx)

    // memset(dest,0,old_len) via REP STOSB
    // Replace with a simple byte loop writing 0.
    cbz     x1, .Lgrow_done
.Lgrow_loop:
    strb    wzr, [x0], #1
    subs    x1, x1, #1
    b.ne    .Lgrow_loop
.Lgrow_done:
    // mov ribbon_addr, %rdi
    //ldr     x2, =ribbon_addr
    //ldr     x2, [x2]       // x2 = new_ptr
    adrp    x2, ribbon_addr@PAGE
    add     x2, x2, ribbon_addr@PAGEOFF
    ldr     x2, [x2]

    // lea (%rdi, %r8), %rdi
    add     x0, x2, x9      // x0 = new_ptr + old_len

    // lea (%rdi, %r9), %rbx
    // x86: (%rdi, %r9) where rdi currently new_ptr+old_len => b = new_ptr+old_len+new_len
    add     x1, x0, x8      // x1 = new_ptr + old_len + new_len

    ret


    .globl init_ribbon
init_ribbon:
    // x86:
    // mov ribbon_len, %rax ; pushq %rax
    // mov ribbon_addr, %rdi ; mov %rax, %rsi ; call realloc
    // popq %r8 ; mov %rax, ribbon_addr ; mov %rax,%rdi ; mov %r8,%rcx
    // memset(dest,0,old_len) ; mov ribbon_addr,%rdi ; lea (%rdi,%r8),%rbx ; ret

    sub     sp, sp, #16

    //ldr     x2, =ribbon_len
    //ldr     x2, [x2]        // old_len
    adrp    x2, ribbon_len@PAGE
    add     x2, x2, ribbon_len@PAGEOFF
    ldr     x2, [x2]
    str     x2, [sp, #0]   // push old_len

    //ldr     x0, =ribbon_addr
    //ldr     x0, [x0]       // old_ptr
    adrp    x0, ribbon_addr@PAGE
    add     x0, x0, ribbon_addr@PAGEOFF
    ldr     x0, [x0]

    mov     x1, x2          // new_len = old_len
    bl      _realloc@PLT     // returns new_ptr in x0

    ldr     x3, [sp, #0]    // pop old_len into x3
    add     sp, sp, #16

    // mov %rax, ribbon_addr
    //ldr     x4, =ribbon_addr
    //str     x0, [x4]
    adrp    x4, ribbon_addr@PAGE
    add     x4, x4, ribbon_addr@PAGEOFF
    str     x0, [x4]

    // mov %rax, %rdi  (dest = new_ptr)
    mov     x2, x0          // use x2 as dest pointer for loop

    // mov %r8, %rcx => count = old_len
    mov     x1, x3

    // memset(dest,0,old_len)
    cbz     x1, .Linit_done
.Linit_loop:
    strb    wzr, [x2], #1
    subs    x1, x1, #1
    b.ne    .Linit_loop
.Linit_done:

    // mov ribbon_addr, %rdi
    //ldr     x4, =ribbon_addr
    //ldr     x0, [x4]
    adrp    x4, ribbon_addr@PAGE
    add     x4, x4, ribbon_addr@PAGEOFF
    ldr     x0, [x4]

    // lea (%rdi, %r8), %rbx
    add     x1, x0, x3     // x1 = new_ptr + old_len

    ret
