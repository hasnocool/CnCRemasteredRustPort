#!/usr/bin/env bash
# Re-translate cpp/extracted/wol_gsup (`bSpecialAftermathScenario`,
# `ScenarioIndex_From_Filename`).
#
# The unit's whole class is inside `#ifdef WOLAPI_INTEGRATION`, which the shipped
# project never defines; measured, the live code is the sixteen-line tail below
# the region and its only external name is `strcmp`. The closure is therefore
# `wol_gsup.cpp` plus `wol_gsup.h`, with `wol_gsupstub.h` carrying the
# measurement and the host's `<string.h>` supplying `strcmp` -- the stub does
# not re-declare it, because doing so next to the system header is a
# redeclaration error.
#
# `tools/prepare_wol_gsup.py` runs first and asserts the extraction is still
# prepared: the `#ifdef WOLAPI_INTEGRATION` region present and off, the
# `#if (0)` that disables the filename lookup present, both functions and all
# seven descriptions present, 0 compile errors, and the live tail still sixteen
# lines.
#
# `tools/patch_wol_gsup_output.py` is the second post-step, and its assertions
# are the unit's shape: both functions, the seven description literals, and
# `ScenarioIndex_From_Filename` answering -1 -- the shipped answer, because the
# lookup is `#if (0)`'d out.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wol_gsup.py" cpp/extracted/wol_gsup

cd cpp/extracted/wol_gsup
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/wol_gsup", "file": "wol_gsup.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","wol_gsup.cpp","-o","wol_gsup.o"]}]
JSON2
rm -f wol_gsup.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wol_gsup.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wol_gsup/wol_gsup.raw.rs /tmp/cnc_wol_gsup.1.rs
python3 tools/patch_wol_gsup_output.py /tmp/cnc_wol_gsup.1.rs /tmp/cnc_wol_gsup.2.rs
cp /tmp/cnc_wol_gsup.2.rs rust/cnc_wol_gsup/src/generated.rs
cp cpp/extracted/wol_gsup/wol_gsup.raw.rs rust/cnc_wol_gsup/generated/wol_gsup.raw.rs
rm -f cpp/extracted/wol_gsup/compile_commands.json cpp/extracted/wol_gsup/wol_gsup.raw.rs cpp/extracted/wol_gsup/wol_gsup.o
echo "done"
