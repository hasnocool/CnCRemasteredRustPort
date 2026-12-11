// Differential harness for `CellClass` (REDALERT/CELL.CPP, rust/cnc_cell)
// -- WAIVED, documented blocker (not wired into run.sh).
//
// The C++ side is complete (cpp/extracted/cell/cell.cpp over
// cellstub.cpp, mirroring the wired cell_td harness), but the Rust
// crate exposes no C ABI boundary at all: rust/cnc_cell/src/lib.rs and
// generated.rs contain zero #[no_mangle] items and zero
// extern "C" functions (verified by grep), unlike cnc_cell_td whose
// cnc_cell_td_* ABI drives cell_td_diff.cpp. A differential harness
// therefore has nothing to link the Rust side through, and adding the
// ABI is Rust-lane work (rust/ sources are outside this lane).
//
// To wire once the ABI lands: mirror cell_td_diff.cpp's drive pattern
// (world reset via the stub recorders, fresh CellClass per case,
// occupier/overlapper/tiberium/zone sweeps) against cnc_cell_* entry
// points, following the cell_td entry in run.sh for flags:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/cell cpp/harness/cell_diff.cpp \
//     cpp/extracted/cell/cell.cpp cpp/extracted/cell/cellstub.cpp \
//     rust/target/release/libcnc_cell.a -lpthread -ldl -lm \
//     -o /tmp/cnc_cell_diff
//
// This file intentionally contains no test main: a trivially-passing
// stub would inflate the suite count in run.sh's summary. It exists so
// the gap is tracked in-tree next to the other harnesses.
