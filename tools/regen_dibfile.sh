#!/usr/bin/env bash
# Re-translate cpp/extracted/dibfile (Red Alert's DIB file unit).
#
# DIBFILE.CPP is wrapped whole in `#if (0)` (DIBFILE.CPP:45-702), so the
# measured live unit is 0 own live lines with an empty class set: no
# function, no global, no type. The translation is only the init marker.
#
# tools/prepare_dibfile.py runs first and asserts the extraction is still
# prepared: the header routed at dibfilestub.h, the single `#if (0)` guard,
# the empty closure, and 0 compile errors.
#
# tools/patch_dibfile_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dibfile.py" cpp/extracted/dibfile

cd cpp/extracted/dibfile
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dibfile", "file": "dibfile.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","dibfile.cpp","-o","dibfile.o"]}]
JSON2
rm -f dibfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dibfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dibfile/dibfile.raw.rs /tmp/cnc_dibfile.1.rs
python3 tools/patch_dibfile_output.py /tmp/cnc_dibfile.1.rs /tmp/cnc_dibfile.2.rs
cp /tmp/cnc_dibfile.2.rs rust/cnc_dibfile/src/generated.rs
mkdir -p rust/cnc_dibfile/generated
cp cpp/extracted/dibfile/dibfile.raw.rs rust/cnc_dibfile/generated/dibfile.raw.rs
rm -f cpp/extracted/dibfile/compile_commands.json cpp/extracted/dibfile/dibfile.raw.rs cpp/extracted/dibfile/dibfile.o
echo "done"
