#!/usr/bin/env bash
# Re-translate cpp/extracted/terrain_td (Red Alert `TerrainClass`).
# Closure: terrain.cpp, its terrain.h, and terrainstub.h -- the flattened
# ObjectClass/StageClass pool/Map/INI closure plus recorder hooks.
# `terrainstub.cpp` is the harness's second TU and is not translated.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_terrain_td.py" cpp/extracted/terrain_td
find "$root/cpp/extracted/terrain_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/terrain_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/terrain_td", "file": "terrain.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","terrain.cpp","-o","terrain.o"]}]
JSON2
rm -f terrain.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o terrain.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/terrain_td/terrain.raw.rs /tmp/cnc_terrain_td.1.rs
python3 tools/patch_terrain_td_output.py /tmp/cnc_terrain_td.1.rs /tmp/cnc_terrain_td.2.rs
mkdir -p rust/cnc_terrain_td/generated rust/cnc_terrain_td/src
cp /tmp/cnc_terrain_td.2.rs rust/cnc_terrain_td/src/generated.rs
cp cpp/extracted/terrain_td/terrain.raw.rs rust/cnc_terrain_td/generated/terrain.raw.rs
rm -f cpp/extracted/terrain_td/compile_commands.json cpp/extracted/terrain_td/terrain.raw.rs cpp/extracted/terrain_td/terrain.o
echo "done"
