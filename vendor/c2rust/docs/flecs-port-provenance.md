# Linux experiment compiler port to Flecs

- Flecs starting point: `QuasarRay/flecs:flecs-rs-dev` at `c5c543d94471c2a59f3784b1f21fa344984ed99c`.
- Compiler: the SHA-256-verified archive and ordered patches 001–030 from `QuasarRay/c2rust:linux-validation` at `56e5a00ce3e7f9214322d87ff3511ae4f3a472e9`. Existing Flecs-only files are retained. The vendored refactoring engine is unmodified by the import.
- The final Linux branch tip `7cb8fd66b60fc656b79f2ed4013296a4a3d6be68` adds an asm-goto tied-output candidate. It is preserved byte for byte in [pending/031-prove-x86-asm-goto-tied-output.patch](pending/031-prove-x86-asm-goto-tied-output.patch), not enabled before its hosted regression result is known.
- The Linux defect ledger and fixtures remain with the translator. Runtime acceptance for the work in this repository is the unchanged original Flecs v4.2.0 suite linked against the Rust library. An emitted Rust file, compiler test, or Rust-only build is not equivalent to this gate.
