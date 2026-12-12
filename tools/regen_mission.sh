#!/usr/bin/env bash
# Re-translate cpp/extracted/mission (`MissionClass`/`MissionControlClass`,
# Red Alert).
#
# `REDALERT/MISSION.CPP` is the mission state machine and the mission-control
# table entry: the rtti/id constructor, eighteen mission-delay stubs, the
# accessors, the AI switch, the queue/override pair, the recruitable test, and
# the control constructor/name/INI reader. The unit includes `function.h`, the
# whole object model; measured, its live lines reach only `ObjectClass`
# (RTTI/`What_Am_I`, `Height`, `Strength`, the base `AI`), `CCINIClass`'s three
# readers, the enums, `fixed`, the `Missions`/`MissionControl` tables, `Frame`
# and `stricmp`.
#
#   1. `function.h` is routed at `mission.h`, which includes `missionstub.h`
#      after its guard. The stub de-virtualises `ObjectClass`, flattens
#      `CDTimerClass<FrameTimerClass>` to its reached fields, supplies the
#      `fixed` members the delay helpers use, and pins the enums and clock.
#   2. The eight shipped `assert` calls are replaced with the release build's
#      `NDEBUG` no-op; the bodies stay verbatim.
#   3. `missionstub.cpp` is the harness's second TU and is not translated: it
#      defines `Frame`, `stricmp`, the 23-slot `Missions` table, the
#      `MissionControl` table and the `CCINIClass` fixture readers.
#
# `tools/prepare_mission.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, the
# `MissionControl` extern after the class, both TUs at 0 errors, every member
# present, the closure reached, and the pinned constants (mission/rtti
# numbering, TICKS_PER_SECOND 15, four-byte `cnc_long`/`TARGET`).
#
# `tools/patch_mission_output.py` is the second post-step. It asserts the
# shipped shape -- the numbering, the 450-frame stubs, the delay helpers, the
# AI order, the queue/override semantics, the INI reader -- before it publishes
# the fields and methods, restores the base construction and upcasts, restores
# the shipped control default, defines the globals and the INI fixture.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mission.py" cpp/extracted/mission
find "$root/cpp/extracted/mission" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/mission
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/mission", "file": "mission.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","mission.cpp","-o","mission.o"]}]
JSON2
rm -f mission.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mission.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mission/mission.raw.rs /tmp/cnc_mission.1.rs --bitfields cpp/extracted/mission/bitfields.json
python3 tools/patch_mission_output.py /tmp/cnc_mission.1.rs /tmp/cnc_mission.2.rs
cp /tmp/cnc_mission.2.rs rust/cnc_mission/src/generated.rs
cp cpp/extracted/mission/mission.raw.rs rust/cnc_mission/generated/mission.raw.rs
rm -f cpp/extracted/mission/compile_commands.json cpp/extracted/mission/mission.raw.rs cpp/extracted/mission/mission.o
echo "done"
