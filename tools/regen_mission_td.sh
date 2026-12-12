#!/usr/bin/env bash
# Re-translate cpp/extracted/mission_td (`MissionClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/MISSION.CPP` is the mission state machine: the default
# constructor, nineteen mission-delay stubs, the mission accessors, the AI
# switch, the queue/override pair and the 22-slot name table. The unit includes
# `function.h`, the whole object model; measured, its live lines reach only its
# base `ObjectClass` (`AI`, `Strength`), the mission enum, the countdown timer,
# the clock and `stricmp`.
#
#   1. `function.h` is routed at `mission.h`, which includes `missionstub.h`
#      after its guard. The stub de-virtualises `ObjectClass` to the two
#      reached members, supplies `FTIMER.H`'s countdown timer with four-byte
#      counters, and pins the mission enum and the clock.
#   2. `missionstub.cpp` is the harness's second TU and is not translated: it
#      defines `Frame`, `stricmp`, and the two undeclared pointer fixups the
#      class's vtable needs.
#   3. The two globals are defined in Rust by the patch script and in C++ by
#      the stub TU, so both sides run against the same state.
#
# `tools/prepare_mission_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member and the 22-slot table present, the closure reached, and
# the pinned constants (mission numbering, TICKS_PER_SECOND 15, four-byte
# `cnc_long`, 16-bit `TARGET`).
#
# `tools/patch_mission_td_output.py` is the second post-step. It asserts the
# shipped shape -- the mission numbering, the name table, the 450-frame delay
# of every stub, the AI order, the queue/override semantics -- before it
# publishes the fields and methods, restores the default constructor the
# normaliser dropped, defines `Frame`/`stricmp`, and restores the base upcast.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mission_td.py" cpp/extracted/mission_td
find "$root/cpp/extracted/mission_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/mission_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/mission_td", "file": "mission.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","mission.cpp","-o","mission.o"]}]
JSON2
rm -f mission_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mission_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mission_td/mission_td.raw.rs /tmp/cnc_mission_td.1.rs
python3 tools/patch_mission_td_output.py /tmp/cnc_mission_td.1.rs /tmp/cnc_mission_td.2.rs
cp /tmp/cnc_mission_td.2.rs rust/cnc_mission_td/src/generated.rs
cp cpp/extracted/mission_td/mission_td.raw.rs rust/cnc_mission_td/generated/mission_td.raw.rs
rm -f cpp/extracted/mission_td/compile_commands.json cpp/extracted/mission_td/mission_td.raw.rs cpp/extracted/mission_td/mission.o
echo "done"
