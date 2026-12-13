#!/usr/bin/env bash
# Re-translate cpp/extracted/object (`ObjectClass` + `ObjectTypeClass`, Red Alert).
#
# `REDALERT/OBJECT.CPP` (2505 lines, 799 own live lines) includes
# `function.h`, the whole object model. `OBJECT.H` declares ObjectClass
# over AbstractClass; the ObjectTypeClass bodies live at the end of the
# same TU.
#
#   1. `function.h` is routed at `object.h`, which includes `objectstub.h`
#      after its guard. The stub restores the shipped defines
#      (`FIXIT_CSII`, `FIXIT_ANTS`) and de-virtualises the foreign object
#      model as recorders, keeping every shipped body. Foreign derived recorders
#      (Stage..Radio..Techno/Foot/Infantry/Aircraft/Building, Anim) live in
#      `objectderived.h`, included after the ObjectClass definition.
#   2. `objectstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_object.py` runs first and asserts the extraction is still
# prepared. `tools/patch_object_output.py` is the second post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_object.py" cpp/extracted/object
find "$root/cpp/extracted/object" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/object
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/object", "file": "object.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-Wno-non-pod-varargs","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","object.cpp","-o","object.o"]}]
JSON2
rm -f object.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o object.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/object/object.raw.rs /tmp/cnc_object.1.rs --bitfields cpp/extracted/object/bitfields.json
python3 tools/patch_object_output.py /tmp/cnc_object.1.rs /tmp/cnc_object.2.rs
cp /tmp/cnc_object.2.rs rust/cnc_object/src/generated.rs
cp cpp/extracted/object/object.raw.rs rust/cnc_object/generated/object.raw.rs
rm -f cpp/extracted/object/compile_commands.json cpp/extracted/object/object.raw.rs cpp/extracted/object/object.o
echo "done"
