#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_radar_td.py" cpp/extracted/radar_td
find "$root/cpp/extracted/radar_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/radar_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/radar_td", "file": "radar_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","radar_td.cpp","-o","radar_td.o"]},
 {"directory": "$root/cpp/extracted/radar_td", "file": "radarstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","radarstub.cpp","-o","radarstub.o"]}]
JSON
rm -f radar_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o radar_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/radar_td/radar_td.raw.rs /tmp/cnc_radar_td.1.rs --bitfields cpp/extracted/radar_td/bitfields.json
python3 tools/patch_radar_td_output.py /tmp/cnc_radar_td.1.rs /tmp/cnc_radar_td.2.rs
mkdir -p rust/cnc_radar_td/src rust/cnc_radar_td/generated
cp /tmp/cnc_radar_td.2.rs rust/cnc_radar_td/src/generated.rs
cp cpp/extracted/radar_td/radar_td.raw.rs rust/cnc_radar_td/generated/radar_td.raw.rs
rm -f cpp/extracted/radar_td/compile_commands.json cpp/extracted/radar_td/radar_td.raw.rs cpp/extracted/radar_td/radar_td.o cpp/extracted/radar_td/radarstub.o
echo "done"
