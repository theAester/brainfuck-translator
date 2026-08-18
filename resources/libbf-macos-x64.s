    .data
    .globl ribbon_addr
    
ribbon_addr:
    .quad 0 

    .globl ribbon_len
    
ribbon_len:
    .quad {%%}

    .globl ribbon_len_1
    
ribbon_len_1:
    .quad {%%}

    .globl crash_msg
crash_msg:
    .asciz "Runtime Exception: data cursor went out of bound (went before the beggining of the data ribbon). exiting."

    .text
    .globl write_byte
    
write_byte:
    pushq   %rdi
    pushq   %rbx
    mov     %rdi, %rsi          # %rsi = buf
    mov     $1, %edi            # edi = fd = 1
    mov     $1, %rdx            # rdx = count = 1
    call    _write              # instead of syscall use syscall function in macos
    add     $8, %rsp
    popq    %rbx
    popq    %rdi
    ret

    .globl read_byte
    
read_byte:
    pushq   %rdi
    pushq   %rbx
    .text
    sub     $8, %rsp
    mov     %rdi, %rsi        # rsi = buf = dst pointer
    xor     %edi, %edi        # rdi = fd = 0
    mov     $1, %rdx          # rdx = count = 1
    call    _read             # instead of syscall use syscall function in macos 
    add     $8, %rsp
    popq    %rbx
    popq    %rdi
    ret

    .globl crash_out_of_bound
    
crash_out_of_bound:
    sub     $8, %rsp
    lea     crash_msg(%rip), %rdi
    call    _puts
    mov     $1, %edi
    call    _exit
    hlt

    .globl grow_ribbon
    
grow_ribbon:
    mov     ribbon_len(%rip), %rax            # rax = old_len
    pushq   %rax

  gr_loop:
    add     %rax, %rax                 # rax = new_len = old_len*2
    mov     %rax, ribbon_len(%rip)
    dec     %rax
    mov     %rax, ribbon_len_1(%rip)
    inc     %rax
    movq    ribbon_addr, %rbx
    addq    %rax, %rbx
    cmpq    %rdi, %rbx
    jbe     gr_loop
    pushq   %rax

    mov     %rdi, %rbx
    subq    ribbon_addr, %rbx         # pointer's current offset

    mov     ribbon_addr(%rip), %rdi         # rdi = old_ptr
    mov     %rax, %rsi                 # rsi = size_t new_len
    call    _realloc

    popq    %r9
    popq    %r8

    mov     %rax, ribbon_addr(%rip)          # ribbon_addr = new_ptr

    lea     (%rax,%r8), %rdi          # rdi = new_ptr + old_len
    mov     %r9, %rcx                  # rcx = new_len
    sub     %r8, %rcx                  # rcx = new_len - old_len = old_len

    # memset(dest, 0, old_len) via REP STOSB
    xor     %eax, %eax                  # al = 0
    rep     stosb                       # writes AL into [RDI]
    mov     ribbon_addr(%rip), %rdi
    lea     (%rdi, %r8), %rdi
    lea     (%rdi, %r9), %rbx
    ret

    .globl init_ribbon
    
init_ribbon:
    # Save old_len and old_ptr
    mov     ribbon_len(%rip), %rax            # rax = old_len
    pushq   %rax

    mov     ribbon_addr(%rip), %rdi         # rdi = old_ptr
    mov     %rax, %rsi                 # rsi = size_t new_len
    call    _realloc

    popq    %r8

    mov     %rax, ribbon_addr(%rip)          # ribbon_addr = new_ptr
    mov     %rax, %rdi

    mov     %r8, %rcx                  # rcx = new_len - old_len = old_len

    # memset(dest, 0, old_len) via REP STOSB
    xor     %eax, %eax                  # al = 0
    rep     stosb                       # writes AL into [RDI]
    mov     ribbon_addr(%rip), %rdi
    lea     (%rdi, %r8), %rbx
    ret
