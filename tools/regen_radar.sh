#!/usr/bin/env bash
# Re-translate cpp/extracted/radar (REDALERT/RADAR.CPP).
#
#   1. `tools/prepare_radar.py` asserts the extraction is still
#      prepared: the RA constants pinned from the shipped headers, the
#      umbrella routed at radar.h, and the closure present.
#   2. cpp2rust translates radar.cpp plus radarstub.cpp (the recorder /
#      scripted pools, compiled not hand-translated).
#   3. `tools/patch_radar_output.py` asserts every shipped behaviour
#      before rewriting the translator's flattening artefacts.
#
# Run it twice; `generated.rs` and `generated/radar.raw.rs` must be
# identical.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_radar.py" cpp/extracted/radar
find "$root/cpp/extracted/radar" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/radar
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/radar", "file": "radar.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","radar.cpp","-o","radar.o"]},
 {"directory": "$root/cpp/extracted/radar", "file": "radarstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","radarstub.cpp","-o","radarstub.o"]}]
JSON
rm -f radar.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o radar.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/radar/radar.raw.rs /tmp/cnc_radar.1.rs --bitfields cpp/extracted/radar/bitfields.json
python3 tools/patch_radar_output.py /tmp/cnc_radar.1.rs /tmp/cnc_radar.2.rs
mkdir -p rust/cnc_radar/generated
cp /tmp/cnc_radar.2.rs rust/cnc_radar/src/generated.rs
cp cpp/extracted/radar/radar.raw.rs rust/cnc_radar/generated/radar.raw.rs
rm -f cpp/extracted/radar/compile_commands.json cpp/extracted/radar/radar.raw.rs cpp/extracted/radar/radar.o cpp/extracted/radar/radarstub.o
echo "done"
