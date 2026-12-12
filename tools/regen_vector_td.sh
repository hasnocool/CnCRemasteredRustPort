#!/usr/bin/env bash
# Re-translate cpp/extracted/vector_td (TIBERIANDAWN/VECTOR.CPP, BooleanVectorClass).
#
# Measured: 77 own live lines, class set ['BooleanVectorClass']. The shipped
# VectorClass<T> templates are compiled out and kept verbatim; the live class's
# VectorClass<unsigned char> member is the concrete ByteVector in
# vectorstub.h, and JSHELL's bit primitives are spelled in C and Rust.
#
#   1. `tools/prepare_vector_td.py` runs first and asserts the extraction is still
#      prepared: umbrella routed, dead template block preserved, class and stub
#      carried, 0 compile errors.
#   2. `tools/patch_vector_td_output.py` re-emits the stripped copy
#      constructor/assignment/destructor and appends the bit primitives.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_vector_td.py" cpp/extracted/vector_td
find "$root/cpp/extracted/vector_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/vector_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/vector_td", "file": "vector.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","vector.cpp","-o","vector.o"]}]
JSON2
rm -f vector.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o vector.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/vector_td/vector.raw.rs /tmp/cnc_vector_td.1.rs
python3 tools/patch_vector_td_output.py /tmp/cnc_vector_td.1.rs /tmp/cnc_vector_td.2.rs
mkdir -p rust/cnc_vector_td/src rust/cnc_vector_td/generated
cp /tmp/cnc_vector_td.2.rs rust/cnc_vector_td/src/generated.rs
cp cpp/extracted/vector_td/vector.raw.rs rust/cnc_vector_td/generated/vector.raw.rs
rm -f cpp/extracted/vector_td/compile_commands.json cpp/extracted/vector_td/vector.raw.rs cpp/extracted/vector_td/vector.o
echo "done"
