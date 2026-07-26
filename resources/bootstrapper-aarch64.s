.globl _main 
_main:
  stp   x29, x30, [sp, #-0x10]!
  mov   x29, sp
  bl    init_ribbon
  bl    bf2c
  mov   sp, x29
  ldp   x29, x30, [sp], #0x10
  ret
