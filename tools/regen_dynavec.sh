#!/usr/bin/env bash
# Re-translate cpp/extracted/dynavec (Red Alert's dynamic vector unit).
#
# DYNAVEC.CPP is wrapped whole in `#if (0)` (DYNAVEC.CPP:40-300), so the
# measured live unit is 0 own live lines with an empty class set: no
# function, no global, no type. The translation is only the init marker.
#
# tools/prepare_dynavec.py runs first and asserts the extraction is still
# prepared: the shim header routed at dynavecstub.h, the single `#if (0)`
# guard, the empty closure, and 0 compile errors.
#
# tools/patch_dynavec_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dynavec.py" cpp/extracted/dynavec

cd cpp/extracted/dynavec
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dynavec", "file": "dynavec.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","dynavec.cpp","-o","dynavec.o"]}]
JSON2
rm -f dynavec.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dynavec.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dynavec/dynavec.raw.rs /tmp/cnc_dynavec.1.rs
python3 tools/patch_dynavec_output.py /tmp/cnc_dynavec.1.rs /tmp/cnc_dynavec.2.rs
cp /tmp/cnc_dynavec.2.rs rust/cnc_dynavec/src/generated.rs
mkdir -p rust/cnc_dynavec/generated
cp cpp/extracted/dynavec/dynavec.raw.rs rust/cnc_dynavec/generated/dynavec.raw.rs
rm -f cpp/extracted/dynavec/compile_commands.json cpp/extracted/dynavec/dynavec.raw.rs cpp/extracted/dynavec/dynavec.o
echo "done"
