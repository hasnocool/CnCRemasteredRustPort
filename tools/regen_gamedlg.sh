#!/usr/bin/env bash
# Re-translate cpp/extracted/gamedlg (`GameControlsClass`, the Red Alert
# game-controls dialog).
#
# The unit is the single `Process` member: the fixed 232x141 window at
# RESFACTOR 1, the two sliders and three text buttons, the redraw pass
# (`Map.Flag_To_Redraw`/`Map.Render`), the scheme-coloured labels, the input
# switch, the `Session.Type` save rule and the visual/sound launches.
#
#   1. `gamedlg.cpp` is routed at `gamedlg.h`, which includes `gamedlgstub.h`.
#      The stub carries the de-virtualised gadget hierarchy (the shipped
#      constructors, `Add_Tail`/`Draw_All`/`Draw_Me`, the slider state and the
#      two button classes), the `Map`/`Session` surface, the text metrics and
#      the recorders; `gamedlgstub.cpp` is the second TU (not translated).
#   2. `tools/prepare_gamedlg.py` asserts the extraction is still prepared and
#      both TUs compile with 0 errors.
#   3. `tools/patch_gamedlg_output.py` asserts the shipped Red Alert values,
#      consumes the lowered extern globals and routes the stub-defined extern
#      calls onto the crate's recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_gamedlg.py" cpp/extracted/gamedlg

cd cpp/extracted/gamedlg
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/gamedlg", "file": "gamedlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","gamedlg.cpp","-o","gamedlg.o"]}]
JSON2
rm -f gamedlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o gamedlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/gamedlg/gamedlg.raw.rs /tmp/cnc_gamedlg.1.rs
python3 tools/patch_gamedlg_output.py /tmp/cnc_gamedlg.1.rs /tmp/cnc_gamedlg.2.rs
cp /tmp/cnc_gamedlg.2.rs rust/cnc_gamedlg/src/generated.rs
mkdir -p rust/cnc_gamedlg/generated
cp cpp/extracted/gamedlg/gamedlg.raw.rs rust/cnc_gamedlg/generated/gamedlg.raw.rs
rm -f cpp/extracted/gamedlg/compile_commands.json cpp/extracted/gamedlg/gamedlg.raw.rs cpp/extracted/gamedlg/gamedlg.o
echo "done"
