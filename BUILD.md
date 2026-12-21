# Building agonruntime-addon

Use GNU Make, standard Unix tools and the Linux
[agondev v0.23 SDK](https://github.com/AgonPlatform/agondev/releases/tag/v0.23).
Put its `bin/` first on `PATH`. Check `agondev-config --prefix` and
`agondev-config --makefile` against that installation; `--version` alone
identifies the config utility. Target: eZ80 ADL, MOS 3.0+.

## Standalone build

```sh
make clean
make runtime
```

`make` defaults to `runtime`. Under `obj/agonruntime-addon-<version>/`
it builds `src/setflag.o`, `startup/{crt0,arg_processing,static_exit}.o`
and a local `libagon.a` containing `textformat.o` followed by the members
of [sources.mk](sources.mk) in order. This builds link inputs only.

## Application integration

Pin a submodule or copy the complete source tree to
`third_party/agonruntime-addon/`, outside the application's `src/`.
In the application Makefile, set both switches before the SDK rules and
include the runtime immediately afterwards, before expanding `CFLAGS`:

```make
NAME := mygame
LDHAS_ARG_PROCESSING := 1
LDHAS_EXIT_HANDLER := 1
include $(shell agondev-config --makefile)
include third_party/agonruntime-addon/runtime.mk
```

Build the application with `make`. The fragment locates itself and uses
the application's `OBJDIR` for private runtime outputs. Use separate object
directories for build variants. It selects local headers and `linker.conf`
and replaces the SDK library search with explicit runtime inputs after
application libraries. Keep SDK archives and `-l agon` out of `LIBS`;
unprovided symbols must fail the link. Do not compile duplicate startup,
`setflag` or formatter sources.

Include `<stdio.h>` for `printf` and `snprintf`, or `"textformat.h"` for
incremental helpers. Keep both `-fno-builtin-*` formatter flags. Rebuild
all callers together: `TextFormat` includes output state.

## Relinking

Edit the bundled runtime sources, then run `make clean` and `make` in the
application root with the same configuration. Also clean after changing
the SDK or runtime revision. Inspect `$(BINDIR)/$(NAME).map`: the four
direct objects and archive must come from `$(RT_DIR)`. Check `__setflag`
in `src/setflag.o` and, when used, `_printf` and `_snprintf` in
`libagon.a(textformat.o)`. Install the final `$(NAME).bin` on the target
according to the application instructions. Ship a complete, buildable
snapshot including submodule contents and [notices](README.md#distribution).
