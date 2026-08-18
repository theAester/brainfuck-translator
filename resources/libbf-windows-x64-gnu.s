    .data
    .globl ribbon_addr
    .type  ribbon_addr, @object
ribbon_addr:
    .quad 0 

    .globl ribbon_len
    .type  ribbon_len, @object
ribbon_len:
    .quad {%%}

    .globl ribbon_len_1
    .type  ribbon_len_1, @object
ribbon_len_1:
    .quad {%%}

    .globl crash_msg
crash_msg:
    .asciz "Runtime Exception: data cursor went out of bound (went before the beggining of the data ribbon). exiting."

    .text
    .globl write_byte
    .type write_byte, @function
write_byte:
    sub     $8, %rsp
    movzbq  (%rdi), %rax        # ptr in rdi
    mov     %al, 7(%rsp)
    # instead call libc write(int fd, const void* buf, size_t count)
    # SysV: fd in rdi, buf in rsi, count in rdx
    mov     $1, %edi            # fd=1
    lea     7(%rsp), %rsi       # buf
    mov     $1, %rdx            # count
    call    write
    add     $8, %rsp
    ret

    .globl read_byte
    .type read_byte, @function
read_byte:
    .text
    sub     $8, %rsp
    mov     %rdi, %rsi        # buf = dst pointer
    xor     %edi, %edi        # fd = 0
    mov     $1, %rdx          # count = 1
    call    read
    add     $8, %rsp
    ret

    .globl crash_out_of_bound
    .type crash_out_of_bound, @function
crash_out_of_bound:
    sub     $8, %rsp
    lea     crash_msg(%rip), %rdi
    call    puts
    mov     $1, %edi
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

    mov     ribbon_addr, %rdi         # rdi = old_ptr
    mov     %rax, %rsi                 # rsi = size_t new_len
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

    mov     ribbon_addr, %rdi         # rdi = old_ptr
    mov     %rax, %rsi                 # rsi = size_t new_len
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
