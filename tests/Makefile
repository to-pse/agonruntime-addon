# Copyright (c) 2026 Tobias Erichsen
# SPDX-License-Identifier: MIT
NAME=rtcheck
LDHAS_ARG_PROCESSING=1
LDHAS_EXIT_HANDLER=1
include $(shell agondev-config --makefile)

include ../runtime.mk
CFLAGS := $(filter-out -Oz,$(CFLAGS)) -O2

.PHONY: host adl
host:
	@mkdir -p $(OBJDIR)
	gcc -std=c99 -O2 -Wall -Wextra -fsanitize=undefined -fno-sanitize-recover=all \
	    -idirafter ../include src/format.c ../src/textformat.c -o $(OBJDIR)/format
	$(OBJDIR)/format

adl: $(BINARY)
	rustc --edition=2021 -O --extern ez80=$(EZ80_LIB) trace.rs -o $(OBJDIR)/trace
	python3 startup.py $(OBJDIR) $(BINARY)
