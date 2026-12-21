# SPDX-License-Identifier: MIT
# Standalone archive build; application builds include runtime.mk directly.
OBJDIR := obj
CC := ez80-none-elf-clang
ASM := ez80-none-elf-as
AR := ez80-none-elf-ar
V := @

include runtime.mk

.PHONY: clean
clean:
	$(RM) -r $(RT_DIR)
