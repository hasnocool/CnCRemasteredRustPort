#!/usr/bin/env bash
# Re-translate cpp/extracted/hdata_td (`HouseTypeClass`, the Tiberian Dawn
# house-type table).
#
# Closure: hdata.cpp, its hdata.h (TYPE.H:137-225 verbatim, no base), and
# hdatastub.h -- `HousesType`, `PlayerColorType`, the four text ids and the
# seven 256-byte remap tables the statics point at, plus `stricmp`.
# `hdatastub.cpp` is the harness's second TU (the shipped table bytes and the
# CRT compare) and is not translated.
#
# `tools/prepare_hdata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `hdata.h`, the enum loop written as a cast
# (MSVC accepted `house++`, clang does not), both TUs compiling to 0 errors,
# every closure name reached, and a probe over the two enumerations, the text
# ids, all ten static houses and `One_Time`.
#
# `tools/patch_hdata_td_output.py` is the second post-step. It asserts the
# shape and every shipped constant, rebinds the seven remap tables (parsed out
# of `hdatastub.cpp`) and `stricmp` onto the crate, and appends the table bytes.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_hdata_td.py" cpp/extracted/hdata_td

cd cpp/extracted/hdata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/hdata_td", "file": "hdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","hdata.cpp","-o","hdata.o"]}]
JSON
rm -f hdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o hdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/hdata_td/hdata.raw.rs /tmp/cnc_hdata_td.1.rs
python3 tools/patch_hdata_td_output.py /tmp/cnc_hdata_td.1.rs /tmp/cnc_hdata_td.2.rs
cp /tmp/cnc_hdata_td.2.rs rust/cnc_hdata_td/src/generated.rs
mkdir -p rust/cnc_hdata_td/generated
cp cpp/extracted/hdata_td/hdata.raw.rs rust/cnc_hdata_td/generated/hdata.raw.rs
rm -f cpp/extracted/hdata_td/compile_commands.json cpp/extracted/hdata_td/hdata.raw.rs cpp/extracted/hdata_td/hdata.o
echo "done"
