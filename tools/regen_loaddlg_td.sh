#!/usr/bin/env bash
# Re-translate cpp/extracted/loaddlg_td (`LoadOptionsClass`, the Tiberian Dawn
# load/save/delete dialog).
#
#   1. `tools/prepare_loaddlg_td.py` runs first and asserts the extraction is
#      still prepared: `function.h` routed at `loaddlg.h`, the stub after the
#      guard, every member present, the stub carrying exactly the closure and
#      its externs defined in the recorder TU, 0 compile errors.
#   2. cpp2rust translates both TUs in the directory (`loaddlg.cpp` and
#      `loaddlgstub.cpp`), then `tools/normalize_cpp2rust.py` makes the output
#      standalone.
#   3. `tools/patch_loaddlg_td_output.py` asserts the shipped values and call
#      sites, then flattens the five gadget base prefixes and the graphic
#      buffer's viewport prefix, restores the five base initialisers, casts
#      every flattened base call, and routes the `SAVEGAME.%03d` sprintf onto
#      the crate's fixed shim.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_loaddlg_td.py" cpp/extracted/loaddlg_td
find "$root/cpp/extracted/loaddlg_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/loaddlg_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/loaddlg_td", "file": "loaddlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","loaddlg.cpp","-o","loaddlg.o"]},
 {"directory": "$root/cpp/extracted/loaddlg_td", "file": "loaddlgstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","loaddlgstub.cpp","-o","loaddlgstub.o"]}]
JSON2
rm -f loaddlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o loaddlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/loaddlg_td/loaddlg.raw.rs /tmp/cnc_loaddlg_td.1.rs --hierarchy cpp/extracted/loaddlg_td/hierarchy.json
python3 tools/patch_loaddlg_td_output.py /tmp/cnc_loaddlg_td.1.rs /tmp/cnc_loaddlg_td.2.rs
cp /tmp/cnc_loaddlg_td.2.rs rust/cnc_loaddlg_td/src/generated.rs
mkdir -p rust/cnc_loaddlg_td/generated
cp cpp/extracted/loaddlg_td/loaddlg.raw.rs rust/cnc_loaddlg_td/generated/loaddlg_td.raw.rs
rm -f cpp/extracted/loaddlg_td/compile_commands.json cpp/extracted/loaddlg_td/loaddlg.raw.rs cpp/extracted/loaddlg_td/loaddlg.o cpp/extracted/loaddlg_td/loaddlgstub.o
echo "done"
