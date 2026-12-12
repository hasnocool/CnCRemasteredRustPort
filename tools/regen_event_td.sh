#!/usr/bin/env bash
# Re-translate cpp/extracted/event_td (TIBERIANDAWN/EVENT.CPP, EventClass).
#
# `TIBERIANDAWN/EVENT.CPP` is the TD event object: the ten constructors, the
# EventLength/EventNames tables and Execute. The unit includes `function.h`
# and `ccdde.h`, the whole object model; measured, its live lines reach only
# the house/object/map/theme/voice surface flattened in eventstub.h, with
# TARGET the shipped 16-bit unsigned short.
#
#   1. `tools/prepare_event_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, every member
#      present, both TUs at 0 errors, shipped constants pinned.
#   2. `tools/patch_event_td_output.py` asserts the shipped shape, packs
#      SpecialClass back to its one-word bitfield, repairs the Is_Ally null
#      test and the switch-scoped `flip` buffer, restores the inline default
#      constructor, and defines the globals and recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_event_td.py" cpp/extracted/event_td
find "$root/cpp/extracted/event_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/event_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/event_td", "file": "event.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","event.cpp","-o","event.o"]}]
JSON2
rm -f event.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o event.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/event_td/event.raw.rs /tmp/cnc_event_td.1.rs
python3 tools/patch_event_td_output.py /tmp/cnc_event_td.1.rs /tmp/cnc_event_td.2.rs
mkdir -p rust/cnc_event_td/src rust/cnc_event_td/generated
cp /tmp/cnc_event_td.2.rs rust/cnc_event_td/src/generated.rs
cp cpp/extracted/event_td/event.raw.rs rust/cnc_event_td/generated/event.raw.rs
rm -f cpp/extracted/event_td/compile_commands.json cpp/extracted/event_td/event.raw.rs cpp/extracted/event_td/event.o
echo "done"
