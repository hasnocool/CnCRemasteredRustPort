#!/usr/bin/env bash
# Re-translate cpp/extracted/scenario_td (TIBERIANDAWN/SCENARIO.CPP).
# Closure: scenario.cpp + scenstub.h (recorder closure). scenstub.cpp is
# the harness's second TU and is not translated.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_scenario_td.py" cpp/extracted/scenario_td
find "$root/cpp/extracted/scenario_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/scenario_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/scenario_td", "file": "scenario.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DTIBERIANDAWN_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","scenario.cpp","-o","scenario.o"]}]
JSON2
rm -f scenario.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o scenario.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/scenario_td/scenario.raw.rs /tmp/cnc_scenario_td.1.rs
python3 tools/patch_scenario_td_output.py /tmp/cnc_scenario_td.1.rs /tmp/cnc_scenario_td.2.rs
mkdir -p rust/cnc_scenario_td/generated rust/cnc_scenario_td/src
cp /tmp/cnc_scenario_td.2.rs rust/cnc_scenario_td/src/generated.rs
cp cpp/extracted/scenario_td/scenario.raw.rs rust/cnc_scenario_td/generated/scenario.raw.rs
rm -f cpp/extracted/scenario_td/compile_commands.json cpp/extracted/scenario_td/scenario.raw.rs cpp/extracted/scenario_td/scenario.o
echo "done"
