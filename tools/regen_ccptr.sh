#!/usr/bin/env bash
# Re-translate cpp/extracted/ccptr (the save/load-safe smart pointer).
#
# `REDALERT/CCPTR.CPP` is a template translation unit: a template class plus
# thirty-one explicit instantiations over the game object model. Two things are
# solved here.
#
#   1. **`function.h` is routed at the module's own header.** Measured, the
#      unit reaches only the heap (`FixedIHeapClass::Length()`/`operator[]`),
#      `NoInitClass`, the object's `ID` and `Name()`, and `stricmp`. Those live
#      in `ccptrstub.h`, with each game class flattened to that shape;
#      `ccptrstub.cpp` supplies the heap for the C++ harness.
#   2. **The template is translated concretely.** `cpp2rust` has no template
#      support (measured: translating the shipped file exits with
#      `ERROR: empty output file`), so `ccptr_translate.cpp` is the same class
#      over one concrete object shape and the two shipped member bodies
#      verbatim. The shipped template stays in `ccptr.h`, and that is what the
#      C++ side of `cpp/harness/ccptr_diff.cpp` compiles.
#
# `tools/prepare_ccptr.py` runs first and asserts the extraction is still
# prepared: the umbrella gone, the stub's closure exact, all thirty-one
# instantiations and all three bodies present, and every translation unit
# compiling with the harness flags.
#
# `tools/patch_ccptr_output.py` is the post-step: the unit's only arithmetic
# (`operator >`) is a comparison helper the normaliser strips, so it is
# re-emitted with the shipped `stricmp` body; the heap's two used members get
# their definitions; and the shipped default constructor's `ID(-1)` is restored.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccptr.py" cpp/extracted/ccptr
find "$root/cpp/extracted/ccptr" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ccptr
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/ccptr", "file": "ccptr_translate.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","ccptr_translate.cpp","-o","ccptr_translate.o"]}]
JSON
rm -f ccptr.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccptr.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccptr/ccptr.raw.rs /tmp/cnc_ccptr.1.rs
python3 tools/patch_ccptr_output.py /tmp/cnc_ccptr.1.rs /tmp/cnc_ccptr.2.rs
cp /tmp/cnc_ccptr.2.rs rust/cnc_ccptr/src/generated.rs
cp cpp/extracted/ccptr/ccptr.raw.rs rust/cnc_ccptr/generated/ccptr.raw.rs
rm -f cpp/extracted/ccptr/compile_commands.json cpp/extracted/ccptr/ccptr.raw.rs ccptr_translate.o
echo "done"
