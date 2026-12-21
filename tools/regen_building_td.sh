#!/usr/bin/env bash
# Re-translate cpp/extracted/building_td (`BuildingClass`, Tiberian Dawn).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_building_td.py" cpp/extracted/building_td
find cpp/extracted/building_td \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/building_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/building_td", "file": "building.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","building.cpp","-o","building.o"]}]
JSON2
rm -f building_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o building_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/building_td/building_td.raw.rs /tmp/cnc_building_td.1.rs --bitfields cpp/extracted/building_td/bitfields.json
python3 tools/patch_building_td_output.py /tmp/cnc_building_td.1.rs /tmp/cnc_building_td.2.rs
cp /tmp/cnc_building_td.2.rs rust/cnc_building_td/src/generated.rs
cp cpp/extracted/building_td/building_td.raw.rs rust/cnc_building_td/generated/building_td.raw.rs
rm -f cpp/extracted/building_td/compile_commands.json cpp/extracted/building_td/building_td.raw.rs cpp/extracted/building_td/building.o
echo "done"
