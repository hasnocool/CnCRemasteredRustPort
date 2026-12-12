#!/usr/bin/env bash
# Re-translate cpp/extracted/ccfile (`CCFileClass`, the Red Alert copy).
#
# Closure: `ccfile.cpp` plus its own `ccfile.h`, `ccfilestub.h` (the raw file
# layer over stdio, the synthetic `MixFileClass::Offset` probe, the
# `function.h` globals) and `ccfilestub.cpp` (the shipped `Buffer` bodies and
# the probe).
#
# `tools/prepare_ccfile.py` runs first and asserts the extraction is still
# prepared: the umbrella and the four base headers routed at the stub, the
# non-template `MixFileClass`, `long` pinned to 32 bits, every member present,
# and 0 compile errors.
#
# `tools/patch_ccfile_output.py` is the post-step. It asserts the shipped shape
# -- the flattened base fields, one of every method, the mixfile probe -- before
# it:
#
#   * casts the qualified base receivers to `*mut CDFileClass` (C++'s offset
#     zero, which the flattened `#[repr(C)]` struct gives),
#   * restores the default constructor and the `Handles[10]` initialiser,
#   * renames the filename constructor to the spelling its call sites use,
#   * restores the two `new(&Data) ::Buffer` placement constructions,
#   * spells `Buffer::Reset`'s `delete[]` with the allocation length,
#   * routes the `libc` spellings onto `cnc_support::libcshim`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccfile.py" cpp/extracted/ccfile
find "$root/cpp/extracted/ccfile" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ccfile
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-isystem", os.path.join(root, "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["ccfile.cpp", "ccfilestub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f ccfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccfile/ccfile.raw.rs /tmp/cnc_ccfile.1.rs
python3 tools/patch_ccfile_output.py /tmp/cnc_ccfile.1.rs /tmp/cnc_ccfile.2.rs
cp /tmp/cnc_ccfile.2.rs rust/cnc_ccfile/src/generated.rs
cp cpp/extracted/ccfile/ccfile.raw.rs rust/cnc_ccfile/generated/ccfile.raw.rs
rm -f cpp/extracted/ccfile/compile_commands.json cpp/extracted/ccfile/ccfile.raw.rs \
      cpp/extracted/ccfile/ccfile.cpp.o cpp/extracted/ccfile/ccfilestub.cpp.o
echo "done"
