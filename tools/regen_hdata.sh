#!/usr/bin/env bash
# Re-translate cpp/extracted/hdata (`HouseTypeClass`, Red Alert).
#
# `tools/prepare_hdata.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `hdata.h`, the clang enum cast, the twenty
# shipped statics, both TUs compiling with 0 errors, and a probe over every
# pinned layout, enumeration, house object, remap identity, From_Name and
# Read_INI.
#
# `tools/patch_hdata_output.py` is the second post-step. It flattens the
# AbstractTypeClass prefix, restores the shipped base-constructor call and the
# twenty heap allocations, and publishes the closure state (HouseTypes, the
# eleven ColorRemaps entries and stricmp).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_hdata.py" cpp/extracted/hdata

cd cpp/extracted/hdata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/hdata", "file": "hdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","hdata.cpp","-o","hdata.o"]}]
JSON
rm -f hdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o hdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/hdata/hdata.raw.rs /tmp/cnc_hdata.1.rs
python3 tools/patch_hdata_output.py /tmp/cnc_hdata.1.rs /tmp/cnc_hdata.2.rs
cp /tmp/cnc_hdata.2.rs rust/cnc_hdata/src/generated.rs
mkdir -p rust/cnc_hdata/generated
cp cpp/extracted/hdata/hdata.raw.rs rust/cnc_hdata/generated/hdata.raw.rs
rm -f cpp/extracted/hdata/compile_commands.json cpp/extracted/hdata/hdata.raw.rs cpp/extracted/hdata/hdata.o
echo "done"
