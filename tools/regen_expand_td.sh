#!/usr/bin/env bash
# Re-translate cpp/extracted/expand_td (`Expansion_Present` / `Expansion_Dialog`
# / `Bonus_Dialog`, Tiberian Dawn).
#
# Closure: expand.cpp, its expand.h, and expandstub.h -- the de-virtualised
# GadgetClass/ControlClass/ToggleClass/TextButtonClass/ListClass surface, the
# shipped Set_Scenario_Name and the `[Basic]`/`Name` INI read. `expandstub.cpp`
# is the harness's second TU and is not translated.
#
# `tools/prepare_expand_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the shipped `NEWMENU` define
# restored, both TUs compiling to 0 errors under the compile_commands flags, the
# closed-form behaviour values, and that the stub carries exactly the closure.
#
# `tools/patch_expand_td_output.py` is the second post-step: it flattens the
# five class layouts, restores the four base constructor chains, rebinds the
# three de-virtualised dispatch points, adds the EListClass forwarding surface,
# routes the closure seams, and defines the eleven extern globals.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_expand_td.py" cpp/extracted/expand_td
find "$root/cpp/extracted/expand_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/expand_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/expand_td", "file": "expand.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","expand.cpp","-o","expand.o"]}]
JSON2
rm -f expand.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o expand.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/expand_td/expand.raw.rs /tmp/cnc_expand_td.1.rs
python3 tools/patch_expand_td_output.py /tmp/cnc_expand_td.1.rs /tmp/cnc_expand_td.2.rs
cp /tmp/cnc_expand_td.2.rs rust/cnc_expand_td/src/generated.rs
cp cpp/extracted/expand_td/expand.raw.rs rust/cnc_expand_td/generated/expand.raw.rs
rm -f cpp/extracted/expand_td/compile_commands.json cpp/extracted/expand_td/expand.raw.rs cpp/extracted/expand_td/expand.o
echo "done"
