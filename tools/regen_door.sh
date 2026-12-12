#!/usr/bin/env bash
# Re-translate cpp/extracted/door (`DoorClass`).
#
# Two things had to be solved before this unit would translate at all, and the
# pre-pass does both:
#
#   1. `function.h` is routed at `doorstub.h`, which supplies `FrameTimerClass`
#      and the `Frame` global that `JSHELL.H` reaches `<conio.h>` -- the DOS
#      console header -- for. The module uses neither `getch` nor `kbhit`.
#   2. `FTIMER.H` carries a genuine C++ defect: `TTimerClass<T>` and
#      `CDTimerClass<T>` derive from `BasicTimerClass<T>` and reach its
#      `Started` and `Timer` members unqualified. A dependent base's members
#      must be reached through `this->`, and no conforming compiler accepts the
#      shipped spelling. Measured: 18 errors, every one the same shape
#      (`ftimer.h:317:6: error: use of undeclared identifier 'Started'`), and 0
#      after `tools/prepare_door.py` qualifies exactly the 16 lines the compiler
#      names.
#
# `tools/prepare_door.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the stub, the qualification held, and every
# one of the module's five members still present.
#
# `tools/patch_door_output.py` is the second post-step, and its assertions are
# the unit's shape: the door, the stage and both timers present; the base's
# fields flattened into the countdown timer's layout (cpp2rust emits the derived
# struct with only its own fields but the method bodies it *did* translate
# reach a base member); the countdown timer's own bodies restored (cpp2rust
# skips every function whose member-init list names a base, which left six call
# sites dangling); and the door's shipped default constructor restored, which
# the normaliser drops along with the rest of `DefaultConstructibleUnsafe`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_door.py" cpp/extracted/door
find "$root/cpp/extracted/door" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/door
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/door", "file": "door.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","door.cpp","-o","door.o"]},
{"directory": "$root/cpp/extracted/door", "file": "doorstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","doorstub.cpp","-o","doorstub.o"]}]
JSON2
rm -f door.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o door.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/door/door.raw.rs /tmp/cnc_door.1.rs --hierarchy cpp/extracted/door/hierarchy.json
python3 tools/patch_door_output.py /tmp/cnc_door.1.rs /tmp/cnc_door.2.rs
cp /tmp/cnc_door.2.rs rust/cnc_door/src/generated.rs
cp cpp/extracted/door/door.raw.rs rust/cnc_door/generated/door.raw.rs
rm -f cpp/extracted/door/compile_commands.json cpp/extracted/door/door.raw.rs door.o
echo "done"