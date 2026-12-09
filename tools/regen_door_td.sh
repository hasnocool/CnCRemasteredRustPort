#!/usr/bin/env bash
# Re-translate cpp/extracted/door_td (`DoorClass`, the Tiberian Dawn twin).
#
# The TD twin is not the Red Alert one, and the difference is the point of the
# pre-pass:
#
#   1. `function.h` is routed at `doorstub.h`, which supplies the only name the
#      unit's live lines reach: `STAGE.H`'s `StageClass`.
#   2. TD's `STAGE.H` carries its clock in plain bytes (`unsigned short Stage`,
#      `unsigned char StageTimer`, `unsigned char Rate`) and does not
#      instantiate `CDTimerClass<FrameTimerClass>`, so the Red Alert closure's
#      `FrameTimerClass`, `Frame` global and `<conio.h>` problem do not exist.
#   3. The TD `FTIMER.H` has no dependent-base defect: it is 88 lines and
#      declares only `TCountDownTimerClass` with direct member access. Measured:
#      **0 compile errors**, and **0 of Red Alert's 16 QUALIFICATION sites are in
#      range** -- the 19-to-0 record is Red Alert's, not this twin's.
#
# `tools/prepare_door_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the stub, the stub carrying exactly
# `stage.h`, no Red Alert timer spelling in the closure, every module and stage
# member present, and 0 compile errors under the compile_commands.json flags.
#
# `tools/patch_door_td_output.py` is the post-step, and its assertions are the
# unit's shape and the twin's constants: the door, the stage and all nine
# definitions present with one overload each; the state values 0..3; the shipped
# widths (`Stage` u16, `StageTimer`/`Rate`/`Stages` u8) and `Set_Rate`'s
# `unsigned char` parameter. It then publishes the fields and restores the two
# shipped default constructors the normaliser drops.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_door_td.py" cpp/extracted/door_td

cd cpp/extracted/door_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/door_td", "file": "door.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","door.cpp","-o","door.o"]}]
JSON2
rm -f door.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o door.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/door_td/door.raw.rs /tmp/cnc_door_td.1.rs
python3 tools/patch_door_td_output.py /tmp/cnc_door_td.1.rs /tmp/cnc_door_td.2.rs
cp /tmp/cnc_door_td.2.rs rust/cnc_door_td/src/generated.rs
cp cpp/extracted/door_td/door.raw.rs rust/cnc_door_td/generated/door.raw.rs
rm -f cpp/extracted/door_td/compile_commands.json cpp/extracted/door_td/door.raw.rs door.o
echo "done"
