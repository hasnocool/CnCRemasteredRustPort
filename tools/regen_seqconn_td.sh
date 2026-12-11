#!/usr/bin/env bash
# Re-translate cpp/extracted/seqconn_td (Tiberian Dawn's sequenced-connection unit).
#
# SEQCONN.CPP includes `function.h` at line 43 before the `#if (0)` guard
# at line 46 (`// PG_TO_FIX`), which wraps the rest of the file to line
# 561, so the measured live unit is 0 own live lines with an empty class
# set: no function, no global, no type. The translation is only the init
# marker. SEQCONN.H declares SequencedConnClass unguarded, but with no
# live definition it contributes nothing to the translation unit.
#
# tools/prepare_seqconn_td.py runs first and asserts the extraction is
# still prepared: the header and the pre-guard include routed at
# seqconnstub.h, the single `#if (0)` guard in seqconn.cpp, the empty
# closure, and 0 compile errors.
#
# tools/patch_seqconn_td_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_seqconn_td.py" cpp/extracted/seqconn_td

cd cpp/extracted/seqconn_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/seqconn_td", "file": "seqconn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","seqconn.cpp","-o","seqconn.o"]}]
JSON2
rm -f seqconn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o seqconn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/seqconn_td/seqconn.raw.rs /tmp/cnc_seqconn_td.1.rs
python3 tools/patch_seqconn_td_output.py /tmp/cnc_seqconn_td.1.rs /tmp/cnc_seqconn_td.2.rs
cp /tmp/cnc_seqconn_td.2.rs rust/cnc_seqconn_td/src/generated.rs
mkdir -p rust/cnc_seqconn_td/generated
cp cpp/extracted/seqconn_td/seqconn.raw.rs rust/cnc_seqconn_td/generated/seqconn.raw.rs
rm -f cpp/extracted/seqconn_td/compile_commands.json cpp/extracted/seqconn_td/seqconn.raw.rs cpp/extracted/seqconn_td/seqconn.o
echo "done"
