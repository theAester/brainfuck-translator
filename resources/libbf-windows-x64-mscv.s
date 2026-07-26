    .data
    .globl ribbon_addr
    .type  ribbon_addr, @object
ribbon_addr:
    .quad 0 

    .globl ribbon_len
    .type  ribbon_len, @object
ribbon_len:
    .quad 1024

    .globl ribbon_len_1
    .type  ribbon_len_1, @object
ribbon_len_1:
    .quad 1023

    .globl crash_msg
crash_msg:
    .asciz "Runtime Exception: data cursor went out of bound (went before the beggining of the data ribbon). exiting."

    .text
    .globl write_byte
    .type write_byte, @function
write_byte:
    pushq   %rdi
    pushq   %rbx
    sub     $8, %rsp
    movzbq  (%rdi), %rax        # pointer still arrives in rdi *from your caller*
    mov     %al, 7(%rsp)

    # call write(fd=1, buf=&scratch, count=1)
    mov     $1, %ecx            # fd in RCX
    lea     7(%rsp), %rdx      # buf in RDX
    mov     $1, %r8d           # count in R8
    call    write
    add     $8, %rsp
    popq    %rbx
    popq    %rdi
    ret

    .globl read_byte
    .type read_byte, @function
read_byte:
    pushq   %rdi
    pushq   %rbx
    sub     $8, %rsp
    mov     %rdi, %rdx        # buf = dst pointer (2nd arg)
    xor     %ecx, %ecx        # fd = 0 (1st arg)
    mov     $1, %r8d          # count = 1 (3rd arg)
    call    read
    add     $8, %rsp
    popq    %rbx
    popq    %rdi
    ret

    .globl crash_out_of_bound
    .type crash_out_of_bound, @function
crash_out_of_bound:
    sub     $8, %rsp
    lea     crash_msg(%rip), %rcx    # MS ABI: 1st arg in RCX
    call    puts
    mov     $1, %ecx                 # exit(1) in RCX
    call    exit
    hlt

    .globl grow_ribbon
    .type grow_ribbon, @function
grow_ribbon:
    mov     ribbon_len, %rax            # rax = old_len
    pushq   %rax

    add     %rax, %rax                 # rax = new_len = old_len*2
    pushq   %rax
    mov     %rax, ribbon_len
    dec     %rax
    mov     %rax, ribbon_len_1
    inc     %rax

    mov     ribbon_addr, %rcx         # rdi = old_ptr
    mov     %rax, %rdx                 # rsi = size_t new_len
    call    realloc@PLT

    popq    %r9
    popq    %r8

    mov     %rax, ribbon_addr          # ribbon_addr = new_ptr

    lea     (%rax,%r8), %rdi          # rdi = new_ptr + old_len
    mov     %r9, %rcx                  # rcx = new_len
    sub     %r8, %rcx                  # rcx = new_len - old_len = old_len

    # memset(dest, 0, old_len) via REP STOSB
    xor     %eax, %eax                  # al = 0
    rep     stosb                       # writes AL into [RDI]
    mov     ribbon_addr, %rdi
    lea     (%rdi, %r8), %rdi
    lea     (%rdi, %r9), %rbx
    ret

    .globl init_ribbon
    .type init_ribbon, @function
init_ribbon:
    # Save old_len and old_ptr
    mov     ribbon_len, %rax            # rax = old_len
    pushq   %rax

    mov     ribbon_addr, %rcx         # rdi = old_ptr
    mov     %rax, %rdx                 # rsi = size_t new_len
    call    realloc@PLT

    popq    %r8

    mov     %rax, ribbon_addr          # ribbon_addr = new_ptr
    mov     %rax, %rdi

    mov     %r8, %rcx                  # rcx = new_len - old_len = old_len

    # memset(dest, 0, old_len) via REP STOSB
    xor     %eax, %eax                  # al = 0
    rep     stosb                       # writes AL into [RDI]
    mov     ribbon_addr, %rdi
    lea     (%rdi, %r8), %rbx
    ret
