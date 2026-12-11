// Differential harness for `cnc_support` -- WAIVED by design (not wired
// into run.sh).
//
// rust/cnc_support is not a translation of any shipped C++ unit: it is
// Rust-only runtime glue for the cpp2rust output (postfix inc/dec
// traits, the goto/goto_block macros, SyncCell, and libcshim's C-library
// shims). There is no extracted C++ counterpart under cpp/extracted/
// (no support/ directory), no generated.rs, and the crate builds no
// staticlib (Cargo.toml declares no crate-type), so there are no
// original-C++ functions to compare against. Fabricating a harness
// would test nothing shipped.
//
// The helpers it provides are exercised indirectly by every wired
// harness that links a translated crate. If a shipped counterpart ever
// appears, replace this waiver with a real differential harness.
