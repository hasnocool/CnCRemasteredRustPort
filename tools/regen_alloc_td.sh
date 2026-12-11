#!/usr/bin/env bash
# Re-translate cpp/extracted/alloc_td (Tiberian Dawn's ALLOC.CPP).
#
# ALLOC.CPP is wrapped whole in `#if (0)` (ALLOC.CPP:40-EOF), so the measured
# live unit is 0 own live lines with an empty class set: no function, no
# global, no type. The translation is only the init marker.
#
# tools/prepare_alloc_td.py runs first and asserts the extraction is still
# prepared: the header routed at allocstub.h, the single `#if (0)` guard,
# the empty closure, and 0 compile errors.
#
# tools/patch_alloc_td_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_alloc_td.py" cpp/extracted/alloc_td

cd cpp/extracted/alloc_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/alloc_td", "file": "alloc.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","alloc.cpp","-o","alloc.o"]}]
JSON2
rm -f alloc.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o alloc.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/alloc_td/alloc.raw.rs /tmp/cnc_alloc_td.1.rs
python3 tools/patch_alloc_td_output.py /tmp/cnc_alloc_td.1.rs /tmp/cnc_alloc_td.2.rs
mkdir -p rust/cnc_alloc_td/src rust/cnc_alloc_td/generated
cp /tmp/cnc_alloc_td.2.rs rust/cnc_alloc_td/src/generated.rs
cp cpp/extracted/alloc_td/alloc.raw.rs rust/cnc_alloc_td/generated/alloc.raw.rs
rm -f cpp/extracted/alloc_td/compile_commands.json cpp/extracted/alloc_td/alloc.raw.rs cpp/extracted/alloc_td/alloc.o
echo "done"
