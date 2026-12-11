#!/usr/bin/env bash
# Re-translate cpp/extracted/bench (Red Alert's benchmark unit).
#
# BENCH.CPP is wrapped whole in `#if (0)` (BENCH.CPP:40-165) and BENCH.H
# likewise (BENCH.H:38-120), so the measured live unit is 0 own live lines
# with an empty class set: no function, no global, no type. The translation
# is only the init marker.
#
# tools/prepare_bench.py runs first and asserts the extraction is still
# prepared: the header routed at benchstub.h, the single `#if (0)` guard in
# both files, the empty closure, and 0 compile errors.
#
# tools/patch_bench_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bench.py" cpp/extracted/bench

cd cpp/extracted/bench
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/bench", "file": "bench.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","bench.cpp","-o","bench.o"]}]
JSON2
rm -f bench.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bench.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bench/bench.raw.rs /tmp/cnc_bench.1.rs
python3 tools/patch_bench_output.py /tmp/cnc_bench.1.rs /tmp/cnc_bench.2.rs
cp /tmp/cnc_bench.2.rs rust/cnc_bench/src/generated.rs
mkdir -p rust/cnc_bench/generated
cp cpp/extracted/bench/bench.raw.rs rust/cnc_bench/generated/bench.raw.rs
rm -f cpp/extracted/bench/compile_commands.json cpp/extracted/bench/bench.raw.rs cpp/extracted/bench/bench.o
echo "done"