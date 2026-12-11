#!/usr/bin/env bash
# Re-translate cpp/extracted/class (Red Alert's CLASS unit).
#
# CLASS.CPP is 16 lines of copyright comment only, with no include,
# declaration, or definition, and there is no CLASS.H, so the measured
# live unit is 0 own live lines with an empty class set: no function, no
# global, no type. The translation is only the init marker.
#
# tools/prepare_class.py runs first and asserts the extraction is still
# prepared: the header routed at classstub.h, copyright-only source, the
# empty closure, and 0 compile errors.
#
# tools/patch_class_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_class.py" cpp/extracted/class

cd cpp/extracted/class
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/class", "file": "class.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","class.cpp","-o","class.o"]}]
JSON2
rm -f class.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o class.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/class/class.raw.rs /tmp/cnc_class.1.rs
python3 tools/patch_class_output.py /tmp/cnc_class.1.rs /tmp/cnc_class.2.rs
cp /tmp/cnc_class.2.rs rust/cnc_class/src/generated.rs
mkdir -p rust/cnc_class/generated
cp cpp/extracted/class/class.raw.rs rust/cnc_class/generated/class.raw.rs
rm -f cpp/extracted/class/compile_commands.json cpp/extracted/class/class.raw.rs cpp/extracted/class/class.o
echo "done"
