#!/usr/bin/env bash
# Re-translate cpp/extracted/trigger_td (TIBERIANDAWN/TRIGGER.CPP, TriggerClass).
#
# `TIBERIANDAWN/TRIGGER.CPP` is the TD trigger object: constructor/destructor,
# Init, the three Spring overloads, Remove, the INI readers/writers, the name
# tables, As_Target, the pool operators and Do_All_To_Hunt. The unit includes
# `function.h`, the whole object model; measured, its live lines reach only
# the house/team/object/map surface flattened in triggerstub.h, with TARGET
# the shipped 16-bit unsigned short and KIND_TRIGGER 10.
#
#   1. `tools/prepare_trigger_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, every member
#      present, both TUs at 0 errors, shipped constants pinned.
#   2. `tools/patch_trigger_td_output.py` asserts the shipped shape, restores
#      the constructor/destructor the normaliser dropped, lowers new/delete
#      onto the pool, and defines the globals and recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_trigger_td.py" cpp/extracted/trigger_td
find "$root/cpp/extracted/trigger_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/trigger_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/trigger_td", "file": "trigger.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","trigger.cpp","-o","trigger.o"]}]
JSON2
rm -f trigger.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o trigger.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/trigger_td/trigger.raw.rs /tmp/cnc_trigger_td.1.rs
python3 tools/patch_trigger_td_output.py /tmp/cnc_trigger_td.1.rs /tmp/cnc_trigger_td.2.rs
mkdir -p rust/cnc_trigger_td/src rust/cnc_trigger_td/generated
cp /tmp/cnc_trigger_td.2.rs rust/cnc_trigger_td/src/generated.rs
cp cpp/extracted/trigger_td/trigger.raw.rs rust/cnc_trigger_td/generated/trigger.raw.rs
rm -f cpp/extracted/trigger_td/compile_commands.json cpp/extracted/trigger_td/trigger.raw.rs cpp/extracted/trigger_td/trigger.o
echo "done"
