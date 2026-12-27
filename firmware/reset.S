// Virtual board only. Reset PC 0, ROM 4 KiB, mailbox at 0x10000.
// Input words: magic, E count, P count, then two sorted arrays of MHz.
// Output words at +0x200: status, maximum E MHz, maximum P MHz.
.section .text,"ax"
.global _start
_start:
    mov x0, #0x10000
    add x1, x0, #0x200
    stp wzr, wzr, [x1, #4]
    mov w2, #1
    ldr w3, [x0], #4
    mov w4, #0x314d
    cmp w3, w4
    b.ne finish
    ldp w5, w6, [x0], #8
    mov w2, #2
    sub w3, w5, #1
    cmp w3, #31
    b.hi finish
    sub w3, w6, #1
    cmp w3, #31
    b.hi finish
    mov w2, #3
    bl cluster
    mov w7, w4
    mov w5, w6
    bl cluster
    stp w7, w4, [x1, #4]
    mov w2, #0
finish:
    str w2, [x1]
    dsb sy
halt:
    wfi
    b halt
cluster:
    mov w4, #0
next:
    ldr w3, [x0], #4
    cmp w3, w4
    b.ls finish
    mov w4, w3
    subs w5, w5, #1
    b.ne next
    ret
