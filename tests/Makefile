# Copyright (c) 2026 Tobias Erichsen
# SPDX-License-Identifier: MIT
NAME=rtcheck
LDHAS_ARG_PROCESSING=1
LDHAS_EXIT_HANDLER=1
include $(shell agondev-config --makefile)

include ../runtime.mk
TEST_OPT ?= -O2
CFLAGS := $(filter-out -Oz,$(CFLAGS)) $(TEST_OPT)

.PHONY: host trace adl indcall bdivu bdivu-adl fatfs fatfs-adl kbmap kbmap-adl
host:
	@mkdir -p $(OBJDIR)
	gcc -std=c99 -O2 -Wall -Wextra -fsanitize=undefined -fno-sanitize-recover=all \
	    -idirafter ../include src/format.c ../src/textformat.c -o $(OBJDIR)/format
	$(OBJDIR)/format

trace: $(BINARY)
	rustc --edition=2021 -O --extern ez80=$(EZ80_LIB) trace.rs -o $(OBJDIR)/trace

indcall: trace
	$(OBJDIR)/trace $(BINARY)

bdivu: | $(BINDIR)
	$(MAKE) NAME=rtdivz SRCDIR=bdivu TEST_OPT=-Oz OBJDIR=$(OBJDIR)/divz BINDIR=$(BINDIR) all
	$(MAKE) NAME=rtdiv2 SRCDIR=bdivu TEST_OPT=-O2 OBJDIR=$(OBJDIR)/div2 BINDIR=$(BINDIR) all

bdivu-adl: bdivu trace
	$(OBJDIR)/trace $(BINDIR)/rtdivz.bin --bdivu
	$(OBJDIR)/trace $(BINDIR)/rtdiv2.bin --bdivu

fatfs:
	$(MAKE) NAME=rtfat SRCDIR=fatfs OBJDIR=$(OBJDIR)/fatfs BINDIR=$(BINDIR) all

fatfs-adl: fatfs trace
	$(OBJDIR)/trace $(BINDIR)/rtfat.bin --fatfs

kbmap:
	$(MAKE) NAME=rtkbmap SRCDIR=kbmap OBJDIR=$(OBJDIR)/kbmap BINDIR=$(BINDIR) all

kbmap-adl: kbmap trace
	$(OBJDIR)/trace $(BINDIR)/rtkbmap.bin --kbmap

adl: trace bdivu-adl fatfs-adl kbmap-adl
	python3 startup.py $(OBJDIR) $(BINARY)
