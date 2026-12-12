#!/usr/bin/env bash
# Re-translate cpp/extracted/expand (`Expansion_CS_Present` / `Expansion_Dialog`,
# Red Alert).
#
# Closure: expand.cpp, its expand.h, and expandstub.h -- the de-virtualised
# GadgetClass/ControlClass/ToggleClass/TextButtonClass/ListClass surface, the
# shipped `ScenarioClass::Set_Scenario_Name` and the `[Basic]`/`Name` INI read.
# `expandstub.cpp` is the harness's second TU and is not translated.
#
# The shipped defines are `TRUE_FALSE_DEFINED`, `ENGLISH`, `WIN32` and `NDEBUG`
# (`RedAlert.vcxproj:71`); the extraction therefore compiles with `-DWIN32`, so
# the fixed 560x300 layout is the live body and `FIXIT_CSII`/`FIXIT_VERSION_3`
# stay out.
#
# `tools/prepare_expand.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, both TUs compiling to 0 errors
# under the compile_commands flags, the closed-form behaviour values, and that
# the stub carries exactly the closure.
#
# `tools/patch_expand_output.py` is the post-step: it flattens the five class
# layouts, restores the four base constructor chains, rebinds the three
# de-virtualised dispatch points, adds the EListClass forwarding surface, routes
# the closure seams, and defines the eight extern globals.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_expand.py" cpp/extracted/expand
find "$root/cpp/extracted/expand" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/expand
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/expand", "file": "expand.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","expand.cpp","-o","expand.o"]}]
JSON2
rm -f expand.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o expand.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/expand/expand.raw.rs /tmp/cnc_expand.1.rs
python3 tools/patch_expand_output.py /tmp/cnc_expand.1.rs /tmp/cnc_expand.2.rs
cp /tmp/cnc_expand.2.rs rust/cnc_expand/src/generated.rs
cp cpp/extracted/expand/expand.raw.rs rust/cnc_expand/generated/expand.raw.rs
rm -f cpp/extracted/expand/compile_commands.json cpp/extracted/expand/expand.raw.rs cpp/extracted/expand/expand.o
echo "done"
