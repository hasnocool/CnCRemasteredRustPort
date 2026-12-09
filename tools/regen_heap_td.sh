#!/usr/bin/env bash
# Re-translate cpp/extracted/heap_td (TIBERIANDAWN/HEAP.CPP, FixedHeapClass and
# FixedIHeapClass).
#
# Measured: 118 own live lines, class set [FixedHeapClass, FixedIHeapClass].
# The closure is HEAP.H itself plus the two vectors the heap drives:
# BooleanVectorClass (per-block flags, carried over a plain bool array with the
# shipped First_False scan) and DynamicVectorClass<void *> (the active-block
# list, with the shipped tail-shifting Delete). The two template interfaces in
# HEAP.H are not instantiated and are dropped from the extracted header.
#
#   1. `tools/prepare_heap_td.py` runs first and asserts the extraction is
#      still prepared: routing, classes, vectors, 0 compile errors.
#   2. `tools/patch_heap_td_output.py` restores the derived constructor and the
#      destructor, rebinds the five base calls that cpp2rust emitted as
#      self-recursion, and spells the `delete[]` as the `Vec<c_char>` the
#      allocation made.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_heap_td.py" cpp/extracted/heap_td

cd cpp/extracted/heap_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/heap_td", "file": "heap.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","heap.cpp","-o","heap.o"]}]
JSON2
rm -f heap.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o heap.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/heap_td/heap.raw.rs /tmp/cnc_heap_td.1.rs
python3 tools/patch_heap_td_output.py /tmp/cnc_heap_td.1.rs /tmp/cnc_heap_td.2.rs
mkdir -p rust/cnc_heap_td/src rust/cnc_heap_td/generated
cp /tmp/cnc_heap_td.2.rs rust/cnc_heap_td/src/generated.rs
cp cpp/extracted/heap_td/heap.raw.rs rust/cnc_heap_td/generated/heap.raw.rs
rm -f cpp/extracted/heap_td/compile_commands.json cpp/extracted/heap_td/heap.raw.rs cpp/extracted/heap_td/heap.o
echo "done"
