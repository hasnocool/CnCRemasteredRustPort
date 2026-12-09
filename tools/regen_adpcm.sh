#!/usr/bin/env bash
# Re-translate cpp/extracted/adpcm (the SOS ADPCM decoder).
#
# `REDALERT/ADPCM.CPP` includes `function.h`, the umbrella that pulls in the
# whole object model. Measured: 44 own live lines under both flag sets with an
# empty class set. The live code is two functions over the shipped
# `_SOS_COMPRESS_INFO`, `IndexTable` and `DiffTable`; the closure is supplied by
# `adpcmstub.h`, transcribed from `REDALERT/WIN32LIB/SOSCOMP.H`, `ITABLE.CPP`
# and `DTABLE.CPP`.
#
# `tools/prepare_adpcm.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the stub, both functions present, the closure
# types and tables reached, and the extraction compiling to 0 errors.
#
# `tools/patch_adpcm_output.py` is the second post-step, and its assertions are
# the whole codec: all 1424 entries of each table, the struct's twenty fields,
# and the two function signatures.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_adpcm.py" cpp/extracted/adpcm

cd cpp/extracted/adpcm
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/adpcm", "file": "adpcm.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","adpcm.cpp","-o","adpcm.o"]}]
JSON2
rm -f adpcm.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o adpcm.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/adpcm/adpcm.raw.rs /tmp/cnc_adpcm.1.rs
python3 tools/patch_adpcm_output.py /tmp/cnc_adpcm.1.rs /tmp/cnc_adpcm.2.rs
cp /tmp/cnc_adpcm.2.rs rust/cnc_adpcm/src/generated.rs
cp cpp/extracted/adpcm/adpcm.raw.rs rust/cnc_adpcm/generated/adpcm.raw.rs
rm -f cpp/extracted/adpcm/compile_commands.json cpp/extracted/adpcm/adpcm.raw.rs adpcm.o
echo "done"