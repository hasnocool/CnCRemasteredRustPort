#!/usr/bin/env bash
# Re-translate cpp/extracted/mapsel_td (TIBERIANDAWN/MAPSEL.CPP).
#
#   1. `tools/prepare_mapsel_td.py` asserts the extraction is still
#      prepared: the TD constants pinned from the shipped headers, the
#      umbrella routed at mapsel_td.h, and the closure present.
#   2. cpp2rust translates mapsel_td.cpp plus mapsel_tdstub.cpp (the
#      recorder/scripted environment, compiled not hand-translated).
#   3. `tools/patch_mapsel_td_output.py` asserts every shipped behaviour
#      before rewriting the translator's flattening artefacts.
#
# Run it twice; `generated.rs` and `generated/mapsel_td.raw.rs` must be
# identical.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mapsel_td.py" cpp/extracted/mapsel_td
find "$root/cpp/extracted/mapsel_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/mapsel_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/mapsel_td", "file": "mapsel_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","mapsel_td.cpp","-o","mapsel_td.o"]},
 {"directory": "$root/cpp/extracted/mapsel_td", "file": "mapsel_tdstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","mapsel_tdstub.cpp","-o","mapsel_tdstub.o"]}]
JSON
rm -f mapsel_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapsel_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapsel_td/mapsel_td.raw.rs /tmp/cnc_mapsel_td.1.rs
python3 tools/patch_mapsel_td_output.py /tmp/cnc_mapsel_td.1.rs /tmp/cnc_mapsel_td.2.rs
mkdir -p rust/cnc_mapsel_td/generated
cp /tmp/cnc_mapsel_td.2.rs rust/cnc_mapsel_td/src/generated.rs
cp cpp/extracted/mapsel_td/mapsel_td.raw.rs rust/cnc_mapsel_td/generated/mapsel_td.raw.rs
rm -f cpp/extracted/mapsel_td/compile_commands.json cpp/extracted/mapsel_td/mapsel_td.raw.rs cpp/extracted/mapsel_td/mapsel_td.o cpp/extracted/mapsel_td/mapsel_tdstub.o
echo "done"
