#!/usr/bin/env bash
# Re-translate cpp/extracted/drop (`DropListClass`, the Red Alert drop-down
# list box).
#
# Closure: drop.cpp, its drop.h, and dropstub.h -- the flattened
# `EditClass`/`ControlClass`/`GadgetClass`/`LinkClass` chain plus the
# `ShapeButtonClass`/`ListClass` children and the reached `GaugeClass`/
# `SliderClass` scroll slice, every body transcribed from the shipped sources.
# `dropstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_drop.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `list.h`/`edit.h` gone, the
# extraction compiles to 0 errors under the compile_commands flags, every
# closure name survives, and the stub carries the shipped constants
# (`RESFACTOR` 2, `ALPHANUMERIC` 7, `LEFTPRESS`/`LEFTRELEASE`/`KEYBOARD`,
# `KN_BUTTON` 0x8000, `TPF_CENTER` 0x0100).
#
# `tools/patch_drop_output.py` is the second post-step. It asserts the shape
# and every shipped constant, rebuilds the flattened layouts, restores every
# dropped base constructor, casts the inherited call sites, restores the
# unit's copy constructor and assignment operator, and routes the font/print
# closure inputs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_drop.py" cpp/extracted/drop

cd cpp/extracted/drop
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/drop", "file": "drop.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","drop.cpp","-o","drop.o"]}]
JSON2
rm -f drop.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o drop.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/drop/drop.raw.rs /tmp/cnc_drop.1.rs
python3 tools/patch_drop_output.py /tmp/cnc_drop.1.rs /tmp/cnc_drop.2.rs
cp /tmp/cnc_drop.2.rs rust/cnc_drop/src/generated.rs
mkdir -p rust/cnc_drop/generated
cp cpp/extracted/drop/drop.raw.rs rust/cnc_drop/generated/drop.raw.rs
rm -f cpp/extracted/drop/compile_commands.json cpp/extracted/drop/drop.raw.rs cpp/extracted/drop/drop.o
echo "done"
