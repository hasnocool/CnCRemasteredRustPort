#!/usr/bin/env bash
# Re-translate cpp/extracted/dialog_td (`DIALOG.CPP`, Tiberian Dawn).
#
# Closure: dialog.cpp and dialogstub.h -- the TD text/box/window enums and
# colour indices, the twelve-row ButtonColors inputs, the six-pixel metric
# shim, the font/palette setters, the page layer, the texture fill and the
# mix-file lookup. `dialogstub.cpp` is the harness's recorder TU and is not
# translated.
#
# `tools/prepare_dialog_td.py` runs first and asserts the extraction is still
# prepared: function.h routed at the stub, 0 compile errors, all eight
# definitions present, every closure name reached, the stub carrying exactly
# that closure.
#
# `tools/patch_dialog_td_output.py` rebinds the closure globals and the
# CNC_Record_* calls onto the crate.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dialog_td.py" cpp/extracted/dialog_td

cd cpp/extracted/dialog_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dialog_td", "file": "dialog.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DTIBERIANDAWN_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","dialog.cpp","-o","dialog.o"]}]
JSON2
rm -f dialog.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dialog.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dialog_td/dialog.raw.rs /tmp/cnc_dialog_td.1.rs
python3 tools/patch_dialog_td_output.py /tmp/cnc_dialog_td.1.rs /tmp/cnc_dialog_td.2.rs
cp /tmp/cnc_dialog_td.2.rs rust/cnc_dialog_td/src/generated.rs
mkdir -p rust/cnc_dialog_td/generated
cp cpp/extracted/dialog_td/dialog.raw.rs rust/cnc_dialog_td/generated/dialog_td.raw.rs
rm -f cpp/extracted/dialog_td/compile_commands.json cpp/extracted/dialog_td/dialog.raw.rs cpp/extracted/dialog_td/dialog.o
echo "done"
