#!/usr/bin/env bash
# Re-translate cpp/extracted/ini_td (the TD scenario loader/saver from
# TIBERIANDAWN/INI.CPP).
#
# Closure: `ini.cpp` and its header, plus `inistub.h` -- the TD types at
# shipped widths under the shipped build pins (USE_RA_AI/NEWMENU/
# CHEAT_KEYS), the shipped inline helpers, and the de-virtualised
# scenario surface with the CNC_Ini_* recorder state. `inistub.cpp` is
# harness-only state and is not a translation unit.
#
#   1. `tools/prepare_ini_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, every member present, both TUs at
#      0 errors, shipped pins pinned.
#   2. `tools/patch_ini_td_output.py` is the post-step: it asserts the
#      shipped shape and defines the stub globals/recordings in Rust.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ini_td.py" cpp/extracted/ini_td
find "$root/cpp/extracted/ini_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ini_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ini_td", "file": "ini.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","ini.cpp","-o","ini.o"]}]
JSON2
rm -f ini.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ini.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ini_td/ini.raw.rs /tmp/cnc_ini_td.1.rs
python3 tools/patch_ini_td_output.py /tmp/cnc_ini_td.1.rs /tmp/cnc_ini_td.2.rs
mkdir -p rust/cnc_ini_td/src rust/cnc_ini_td/generated
cp /tmp/cnc_ini_td.2.rs rust/cnc_ini_td/src/generated.rs
cp cpp/extracted/ini_td/ini.raw.rs rust/cnc_ini_td/generated/ini.raw.rs
rm -f cpp/extracted/ini_td/compile_commands.json cpp/extracted/ini_td/ini.raw.rs cpp/extracted/ini_td/ini.o
echo "done"
