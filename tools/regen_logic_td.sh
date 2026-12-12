#!/usr/bin/env bash
# Re-translate cpp/extracted/logic_td (`LogicClass`, the Tiberian Dawn game
# logic dispatcher).
#
# Closure: logic.cpp, its logic.h, and logicstub.h -- the flattened
# `LayerClass`/`DynamicVectorClass<ObjectClass *>` base (`Count`,
# `operator[]`), the reached `ObjectClass` surface (the four concrete
# subclasses share it), `HouseClass`'s flags and eight scan words, the
# `TeamClass`/`FactoryClass`/`MapClass` virtual entries, the
# `TFixedIHeapClass` `Count`/`Ptr` surface, and the timer/`IRandom` inputs.
# `logicstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_logic_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `layer.h` gone, the three MSVC
# enum increments re-spelled, the extraction compiles to 0 errors under the
# compile_commands flags, every closure name is reached, and the stub carries
# exactly that closure with the shipped constants (`GAME_NORMAL` 0,
# `HOUSE_GOOD` 0, `HOUSE_NEUTRAL` 2, `HOUSE_JP` 3, `HOUSE_MULTI1` 4,
# `HOUSE_MULTI6` 9, `HOUSE_COUNT` 10, `HOUSE_FIRST` 0, `TICKS_PER_SECOND` 15,
# `TICKS_PER_MINUTE` 900).
#
# `tools/patch_logic_td_output.py` is the second post-step. It asserts the
# shape and every shipped operation, aliases the four empty subclasses to the
# shared `ObjectClass` closure and `LogicClass` to the reached vector, defines
# the external globals with fixture defaults, and routes the external calls
# (`IRandom`, `MapClass`'s two entries, the three `AI` dispatch targets and
# `HouseClass::As_Pointer`) onto the crate recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_logic_td.py" cpp/extracted/logic_td
find "$root/cpp/extracted/logic_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/logic_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/logic_td", "file": "logic.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","logic.cpp","-o","logic.o"]}]
JSON2
rm -f logic.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o logic.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/logic_td/logic.raw.rs /tmp/cnc_logic_td.1.rs
python3 tools/patch_logic_td_output.py /tmp/cnc_logic_td.1.rs /tmp/cnc_logic_td.2.rs
cp /tmp/cnc_logic_td.2.rs rust/cnc_logic_td/src/generated.rs
mkdir -p rust/cnc_logic_td/generated
cp cpp/extracted/logic_td/logic.raw.rs rust/cnc_logic_td/generated/logic_td.raw.rs
rm -f cpp/extracted/logic_td/compile_commands.json cpp/extracted/logic_td/logic.raw.rs cpp/extracted/logic_td/logic.o
echo "done"
