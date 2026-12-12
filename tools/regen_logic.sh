#!/usr/bin/env bash
# Re-translate cpp/extracted/logic (`LogicClass`, the Red Alert game-logic
# dispatcher).
#
# Closure: logic.cpp, its logic.h, and logicstub.h -- the flattened
# `LayerClass`/`DynamicVectorClass<ObjectClass *>` base (`Count`,
# `operator[]`, `Delete`), the reached `ObjectClass` surface, `HouseClass`'s
# flags and scan calls, `TriggerClass::Spring`, the `ScenarioClass`
# timer/flags surface, the `SessionClass` player vector, the `MapClass` display
# entries, the `SpecialClass`/`RulesClass` values, the
# `TeamClass`/`FactoryClass` virtual entries, `ChronalVortexClass::AI`, the
# `TFixedIHeapClass` `Count`/`Ptr` surface, and the enums and constants the
# unit spells. `logicstub.cpp` is the harness's second TU and is not
# translated.
#
# `tools/prepare_logic.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `vortex.h` gone, the three MSVC
# enum increments re-spelled, the extraction compiles to 0 errors under the
# compile_commands flags, every closure name is reached, and the stub carries
# exactly that closure with the shipped constants (HOUSE_GOOD 8, HOUSE_BAD 9,
# HOUSE_NEUTRAL 10, HOUSE_JP 11, HOUSE_MULTI1 12, HOUSE_MULTI6 17,
# HOUSE_COUNT 20, HOUSE_FIRST 0, GAME_NORMAL 0, GAME_GLYPHX_MULTIPLAYER 8,
# TEVENT_GLOBAL_SET 27, TEVENT_GLOBAL_CLEAR 28, TEVENT_ALL_BRIDGES_DESTROYED
# 31, TEVENT_TIME 13, TEVENT_MISSION_TIMER_EXPIRED 14, VOX_TIME_1 85,
# VOX_TIME_40 77, VOC_KABOOM15 51, WARHEAD_AP 2, BENCH_AI 3,
# TICKS_PER_SECOND 15, TICKS_PER_MINUTE 900, RTTI_TRIGGER 26).
#
# `tools/patch_logic_output.py` is the second post-step. It asserts the shape
# and every shipped operation, aliases `LogicClass` to the reached vector,
# defines the external globals with fixture defaults, and routes the external
# calls onto the crate recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_logic.py" cpp/extracted/logic
find "$root/cpp/extracted/logic" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/logic
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/logic", "file": "logic.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","logic.cpp","-o","logic.o"]}]
JSON2
rm -f logic.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o logic.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/logic/logic.raw.rs /tmp/cnc_logic.1.rs
python3 tools/patch_logic_output.py /tmp/cnc_logic.1.rs /tmp/cnc_logic.2.rs
cp /tmp/cnc_logic.2.rs rust/cnc_logic/src/generated.rs
mkdir -p rust/cnc_logic/generated
cp cpp/extracted/logic/logic.raw.rs rust/cnc_logic/generated/logic.raw.rs
rm -f cpp/extracted/logic/compile_commands.json cpp/extracted/logic/logic.raw.rs cpp/extracted/logic/logic.o
echo "done"
