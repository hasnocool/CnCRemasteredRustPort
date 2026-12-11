#!/usr/bin/env bash
# Re-translate cpp/extracted/sendfile (Red Alert's sendfile unit).
#
# SENDFILE.CPP is wrapped whole in `#if (0)//PG` (SENDFILE.CPP:42-EOF),
# so the measured live unit is 0 own live lines
# with an empty class set: no function, no global, no type. The translation
# is only the init marker.
#
# tools/prepare_sendfile.py runs first and asserts the extraction is still
# prepared: the header routed at sendfilestub.h, the single `#if (0)` guard,
# the empty closure, and 0 compile errors.
#
# tools/patch_sendfile_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sendfile.py" cpp/extracted/sendfile

cd cpp/extracted/sendfile
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/sendfile", "file": "sendfile.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","sendfile.cpp","-o","sendfile.o"]}]
JSON2
rm -f sendfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sendfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sendfile/sendfile.raw.rs /tmp/cnc_sendfile.1.rs
python3 tools/patch_sendfile_output.py /tmp/cnc_sendfile.1.rs /tmp/cnc_sendfile.2.rs
cp /tmp/cnc_sendfile.2.rs rust/cnc_sendfile/src/generated.rs
mkdir -p rust/cnc_sendfile/generated
cp cpp/extracted/sendfile/sendfile.raw.rs rust/cnc_sendfile/generated/sendfile.raw.rs
rm -f cpp/extracted/sendfile/compile_commands.json cpp/extracted/sendfile/sendfile.raw.rs cpp/extracted/sendfile/sendfile.o
echo "done"