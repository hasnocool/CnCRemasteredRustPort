#!/usr/bin/env bash
# Re-translate cpp/extracted/techno (`TechnoClass` + `TechnoTypeClass`, Red Alert).
#
# `REDALERT/TECHNO.CPP` (6971 lines, 2804 own live lines) includes
# `function.h`, the whole object model. `TECHNO.H` declares TechnoClass
# (Radio/Flasher/Stage/Cargo/Door bases) plus the statics BodyShape; the
# TechnoTypeClass bodies live at the end of the same TU.
#
#   1. `function.h` is routed at `techno.h`, which includes `technostub.h`
#      after its guard. The stub restores the shipped defines
#      (`FIXIT_CSII`, `FIXIT_ANTS`) and de-virtualises the foreign object
#      model as recorders, keeping every shipped body. Derived classes
#      (Foot/Drive/Unit/Infantry/Aircraft/Vessel/Building) live in
#      `technoderived.h`, included after the TechnoClass definition.
#   2. `technostub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_techno.py` runs first and asserts the extraction is still
# prepared. `tools/patch_techno_output.py` is the second post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_techno.py" cpp/extracted/techno
find "$root/cpp/extracted/techno" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/techno
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/techno", "file": "techno.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-Wno-non-pod-varargs","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","techno.cpp","-o","techno.o"]}]
JSON2
rm -f techno.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o techno.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/techno/techno.raw.rs /tmp/cnc_techno.1.rs --bitfields cpp/extracted/techno/bitfields.json
python3 tools/patch_techno_output.py /tmp/cnc_techno.1.rs /tmp/cnc_techno.2.rs
cp /tmp/cnc_techno.2.rs rust/cnc_techno/src/generated.rs
cp cpp/extracted/techno/techno.raw.rs rust/cnc_techno/generated/techno.raw.rs
rm -f cpp/extracted/techno/compile_commands.json cpp/extracted/techno/techno.raw.rs cpp/extracted/techno/techno.o
echo "done"
