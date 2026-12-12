#!/usr/bin/env bash
# Re-translate cpp/extracted/heap (REDALERT/HEAP.CPP: FixedHeapClass,
# FixedIHeapClass and the TFixedIHeapClass save/load interface).
#
# Measured: 213 own live lines, class set [FixedHeapClass, FixedIHeapClass,
# TFixedIHeapClass, 31 game classes]. The closure is HEAP.H itself plus the two
# vectors the heap drives (BooleanVectorClass over a plain bool array with the
# shipped First_False scan; DynamicVectorClass<void *> with the shipped
# tail-shifting Delete), the two save/load recorders (Pipe::Put / Straw::Get),
# the NoInitClass tag, and the thirty-one game classes flattened to one pinned
# opaque record width.
#
#   1. `tools/prepare_heap.py` runs first and asserts the extraction is still
#      prepared: routing, classes, the shipped bodies, the 31 unique
#      instantiations, the stub's exact closure, the translation body equal to
#      the shipped slice, and 0 compile errors.
#   2. The shipped file is a template unit (`cpp2rust` has no template support,
#      measured on ccptr), so the translator sees `heap_translate.cpp`: the two
#      non-template classes and the four save/load bodies over one concrete
#      record, verbatim apart from the template parameter.
#   3. `tools/patch_heap_output.py` restores the base prefix `TFixedIHeapClass`
#      lost, both derived constructors, the twelve base calls cpp2rust emitted
#      as self-recursion, the destructor, the in-place placement new in `Load`,
#      the tag constructor's no-op, and spells the `delete[]` as the
#      `Vec<c_char>` the allocation made.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_heap.py" cpp/extracted/heap

cd cpp/extracted/heap
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/heap", "file": "heap_translate.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","heap_translate.cpp","-o","heap_translate.o"]}]
JSON
rm -f heap.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o heap.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/heap/heap.raw.rs /tmp/cnc_heap.1.rs --bitfields cpp/extracted/heap/bitfields.json
python3 tools/patch_heap_output.py /tmp/cnc_heap.1.rs /tmp/cnc_heap.2.rs
mkdir -p rust/cnc_heap/src rust/cnc_heap/generated
cp /tmp/cnc_heap.2.rs rust/cnc_heap/src/generated.rs
cp cpp/extracted/heap/heap.raw.rs rust/cnc_heap/generated/heap.raw.rs
rm -f cpp/extracted/heap/compile_commands.json cpp/extracted/heap/heap.raw.rs cpp/extracted/heap/heap_translate.o
echo "done"
