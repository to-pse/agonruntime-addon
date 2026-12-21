# Working on agonruntime-addon

- Read [HANDOVER.md](HANDOVER.md) and [BUILD.md](BUILD.md) first.
  Keep the runtime independent of games, higher-level libraries and SDK
  runtime archives. Keep the source lists explicit and ordered.
- Preserve the eZ80 ADL calling convention, startup and exit semantics,
  formatter limits and compiler workarounds. Require target evidence for
  ABI changes; host results alone do not validate generated ADL code.
- Keep public documentation in English. Update [provenance](README.md#provenance-and-terms)
  with source changes. Preserve notices, license texts and relink instructions.
  Keep internal reviews and reports local; raise unresolved rights questions
  with the maintainer before publication.
- Report the checks actually run and distinguish compilation from execution.
  Keep local paths and generated products out of Git. Commit, push, tag or
  publish only on request.
