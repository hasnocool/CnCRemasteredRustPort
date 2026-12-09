#!/usr/bin/env bash
# Re-translate cpp/extracted/trigger (`TriggerClass`, Red Alert).
#
# `REDALERT/TRIGGER.CPP` is the trigger object: constructor/destructor, Init,
# Spring, the pool new/delete, As_Target, Find_Or_Make and Detach. The unit
# includes `function.h`, the whole object model; measured, its live lines reach
# only `TriggerTypeClass`'s fields and `Attaches_To`, `ObjectClass::Trigger`,
# the event/action recorders, the three trigger pools, the house heap, the map,
# the two trigger-ID counters and `Detach_This_From_All`.
#
#   1. `function.h` is routed at `trigger.h`, which includes `triggerstub.h`
#      after its guard. The stub de-virtualises the trigger type, the object
#      back-pointer and the pools, and supplies the event/action recorders.
#   2. The three shipped `assert` calls are replaced with the release build's
#      `NDEBUG` no-op; the bodies stay verbatim.
#   3. `triggerstub.cpp` is the harness's second TU and is not translated: it
#      defines the clock, the ID counters, the three pools, the house heap, the
#      map, the game-active flag and the detach recorder.
#
# `tools/prepare_trigger.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned constants
# (RTTI, event/action, attach, multi-style and persistance values).
#
# `tools/patch_trigger_output.py` is the second post-step. It asserts the
# shipped shape -- the enumerations, the layouts, Spring's order, As_Target and
# Detach -- before it restores the constructor's `IsActive` hand-off, restores
# the destructor the normaliser dropped, lowers `new`/`delete` onto the pool,
# and defines the globals and the detach recorder.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_trigger.py" cpp/extracted/trigger

cd cpp/extracted/trigger
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/trigger", "file": "trigger.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","trigger.cpp","-o","trigger.o"]}]
JSON2
rm -f trigger.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o trigger.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/trigger/trigger.raw.rs /tmp/cnc_trigger.1.rs
python3 tools/patch_trigger_output.py /tmp/cnc_trigger.1.rs /tmp/cnc_trigger.2.rs
cp /tmp/cnc_trigger.2.rs rust/cnc_trigger/src/generated.rs
cp cpp/extracted/trigger/trigger.raw.rs rust/cnc_trigger/generated/trigger.raw.rs
rm -f cpp/extracted/trigger/compile_commands.json cpp/extracted/trigger/trigger.raw.rs cpp/extracted/trigger/trigger.o
echo "done"
