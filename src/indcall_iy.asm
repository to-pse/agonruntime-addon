; Copyright (c) 2026 Tobias Erichsen
; SPDX-License-Identifier: MIT
;
; Independent eZ80 ADL helper for compiler-generated CALL __indcall.
; IY holds the 24-bit target. CALL already stacked the caller's return
; address above the arguments. Transfer control without a second frame
; or any register/flag changes; the callee returns directly to the caller.

	.assume	adl=1
	.section .text,"ax",@progbits
	.globl	__indcall
	.type	__indcall, @function
__indcall:
	jp	(iy)
	.size	__indcall, .-__indcall
