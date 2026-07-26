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
    pushq   %rdi
    pushq   %rbx
    sub     $8, %rsp
    movzbq  (%rdi), %rax        # ptr in rdi
    mov     %al, 7(%rsp)
    # instead call libc write(int fd, const void* buf, size_t count)
    # SysV: fd in rdi, buf in rsi, count in rdx
    mov     $1, %edi            # fd=1
    lea     7(%rsp), %rsi       # buf
    mov     $1, %rdx            # count
    call    _write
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
    mov     %rdi, %rsi        # buf = dst pointer
    xor     %edi, %edi        # fd = 0
    mov     $1, %rdx          # count = 1
    call    _read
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

    add     %rax, %rax                 # rax = new_len = old_len*2
    pushq   %rax
    mov     %rax, ribbon_len(%rip)
    dec     %rax
    mov     %rax, ribbon_len_1(%rip)
    inc     %rax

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
