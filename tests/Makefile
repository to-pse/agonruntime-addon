# Copyright (c) 2026 Tobias Erichsen
# SPDX-License-Identifier: MIT
NAME=rtcheck
LDHAS_ARG_PROCESSING=1
LDHAS_EXIT_HANDLER=1
include $(shell agondev-config --makefile)

include ../runtime.mk
CFLAGS := $(filter-out -Oz,$(CFLAGS)) -O2

.PHONY: host trace adl indcall fatfs fatfs-adl kbmap kbmap-adl
host:
	@mkdir -p $(OBJDIR)
	gcc -std=c99 -O2 -Wall -Wextra -fsanitize=undefined -fno-sanitize-recover=all \
	    -idirafter ../include src/format.c ../src/textformat.c -o $(OBJDIR)/format
	$(OBJDIR)/format

trace: $(BINARY)
	rustc --edition=2021 -O --extern ez80=$(EZ80_LIB) trace.rs -o $(OBJDIR)/trace

indcall: trace
	$(OBJDIR)/trace $(BINARY)

fatfs:
	$(MAKE) NAME=rtfat SRCDIR=fatfs OBJDIR=$(OBJDIR)/fatfs BINDIR=$(BINDIR) all

fatfs-adl: fatfs trace
	$(OBJDIR)/trace $(BINDIR)/rtfat.bin --fatfs

kbmap:
	$(MAKE) NAME=rtkbmap SRCDIR=kbmap OBJDIR=$(OBJDIR)/kbmap BINDIR=$(BINDIR) all

kbmap-adl: kbmap trace
	$(OBJDIR)/trace $(BINDIR)/rtkbmap.bin --kbmap

adl: trace fatfs-adl kbmap-adl
	python3 startup.py $(OBJDIR) $(BINARY)
