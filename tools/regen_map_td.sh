#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_map_td.py" cpp/extracted/map_td
find "$root/cpp/extracted/map_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/map_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/map_td", "file": "map_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","map_td.cpp","-o","map_td.o"]}]
JSON
rm -f map_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o map_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/map_td/map_td.raw.rs /tmp/cnc_map_td.1.rs
python3 tools/patch_map_td_output.py /tmp/cnc_map_td.1.rs /tmp/cnc_map_td.2.rs
mkdir -p rust/cnc_map_td/src rust/cnc_map_td/generated
cp /tmp/cnc_map_td.2.rs rust/cnc_map_td/src/generated.rs
cp cpp/extracted/map_td/map_td.raw.rs rust/cnc_map_td/generated/map_td.raw.rs
rm -f cpp/extracted/map_td/compile_commands.json cpp/extracted/map_td/map_td.raw.rs cpp/extracted/map_td/map_td.o
echo "done"
