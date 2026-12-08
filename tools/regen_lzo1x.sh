#!/usr/bin/env bash
# Re-translate cpp/extracted/lzo1x_c and cpp/extracted/lzo1x_d (the LZO1X-1
# compressor and decompressor) and regenerate the checked-in Rust.
#
# The extractions carry a documented source pre-pass: both original functions
# jump forward into the middle of nested loops (`goto match`,
# `goto first_literal_run`, ...), which has no Rust equivalent, so the
# functions are restructured as explicit state machines -- every state named
# for the original label it replaces. cpp/harness/lzo_diff.cpp runs the
# ORIGINAL goto-based source (from the prepared tree) as its reference and
# checks the translation byte for byte, which is the proof of that rewrite.
#
# Two normaliser dependencies are exercised by these modules:
#   * the whitespace-padded `* x .prefix_dec()` shape (fixed generically in
#     normalize_cpp2rust.py -- the `while (--t > 0)` loops are the case);
#   * the `fix_static_lazy_cells` pass is not needed here (no statics).
#
# Requires: clang, cpp2rust (override with CPP2RUST=...), cargo.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

translate_one() {
    local dir="$1" file="$2" out="$3"
    cd "$root/cpp/extracted/$dir"
    python3 - "$file" <<'PY'
import json, os, sys
file = sys.argv[1]
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
]
json.dump(
    [{"directory": os.getcwd(), "file": file, "arguments": args}],
    open("compile_commands.json", "w"), indent=1,
)
PY
    rm -f "$file.raw.rs"
    "$cpp2rust" --model=unsafe --dir=. -o "$file.raw.rs"
    cd "$root"
    python3 tools/normalize_cpp2rust.py "cpp/extracted/$dir/$file.raw.rs" "$out"
    # The state-machine pre-pass must have eliminated every goto: assert it.
    if grep -q 'goto!' "$out"; then
        echo "$out still contains goto! -- the state-machine pre-pass regressed" >&2
        exit 1
    fi
    cp "cpp/extracted/$dir/$file.raw.rs" "$(dirname "$out")/../generated/$file.raw.rs"
    rm -f "cpp/extracted/$dir/compile_commands.json" "cpp/extracted/$dir/$file.raw.rs"
}

echo "==> translating lzo1x_d (decompressor)"
translate_one lzo1x_d lzo1x_d.cpp rust/cnc_lzo1xd/src/generated.rs
echo "==> translating lzo1x_c (compressor)"
translate_one lzo1x_c lzo1x_c.cpp rust/cnc_lzo1xc/src/generated.rs
echo "done"
