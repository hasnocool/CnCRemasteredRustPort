#!/usr/bin/env bash
# Re-translate cpp/extracted/seqconn (Red Alert's sequenced-connection unit).
#
# SEQCONN.CPP is wrapped whole in `#if (0)//PG` (SEQCONN.CPP:42-560), so the
# measured live unit is 0 own live lines with an empty class set: no
# function, no global, no type. The translation is only the init marker.
# SEQCONN.H declares SequencedConnClass unguarded, but with no live
# definition it contributes nothing to the translation unit.
#
# tools/prepare_seqconn.py runs first and asserts the extraction is still
# prepared: the header routed at seqconnstub.h, the single `#if (0)` guard
# in seqconn.cpp, the empty closure, and 0 compile errors.
#
# tools/patch_seqconn_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_seqconn.py" cpp/extracted/seqconn

cd cpp/extracted/seqconn
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/seqconn", "file": "seqconn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","seqconn.cpp","-o","seqconn.o"]}]
JSON2
rm -f seqconn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o seqconn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/seqconn/seqconn.raw.rs /tmp/cnc_seqconn.1.rs
python3 tools/patch_seqconn_output.py /tmp/cnc_seqconn.1.rs /tmp/cnc_seqconn.2.rs
cp /tmp/cnc_seqconn.2.rs rust/cnc_seqconn/src/generated.rs
mkdir -p rust/cnc_seqconn/generated
cp cpp/extracted/seqconn/seqconn.raw.rs rust/cnc_seqconn/generated/seqconn.raw.rs
rm -f cpp/extracted/seqconn/compile_commands.json cpp/extracted/seqconn/seqconn.raw.rs cpp/extracted/seqconn/seqconn.o
echo "done"
