#!/usr/bin/env bash
# Re-translate cpp/extracted/colrlist_td (`ColorListClass`, the Tiberian Dawn
# colour list box).
#
# Closure: colrlist.cpp, its colrlist.h, and colrliststub.h -- the flattened
# `ControlClass`/`ListClass` base (shipped constructors, both `Add_Item`
# overloads, `Remove_Item`, `Flag_To_Redraw`, the reached `DynamicVectorClass`
# surface) plus the display/input inputs (`Conquer_Clip_Text_Print`,
# `LogicPage`'s rectangles, `Text_String`, the font-derived line height).
# `colrliststub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_colrlist_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `list.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure with the shipped input
# constants (`TPF_6PT_GRAD` 0x0006, `TPF_BRIGHT_COLOR` 0x2000, `TBLACK` 0,
# `BLACK` 12, `LTGREY` 14, `WHITE` 15, `TXT_NONE` 0, `LEFTPRESS` 1,
# `LEFTRELEASE` 4, `KEYBOARD` 0x100).
#
# `tools/patch_colrlist_td_output.py` is the second post-step. It asserts the
# shape and every shipped constant, rebuilds the flattened two-level layout,
# restores both dropped base constructors and the shipped destructor, and
# rebinds the base `Add_Item`/`Remove_Item` calls the flattening made
# recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_colrlist_td.py" cpp/extracted/colrlist_td

cd cpp/extracted/colrlist_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/colrlist_td", "file": "colrlist.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","colrlist.cpp","-o","colrlist.o"]}]
JSON2
rm -f colrlist.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o colrlist.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/colrlist_td/colrlist.raw.rs /tmp/cnc_colrlist_td.1.rs
python3 tools/patch_colrlist_td_output.py /tmp/cnc_colrlist_td.1.rs /tmp/cnc_colrlist_td.2.rs
cp /tmp/cnc_colrlist_td.2.rs rust/cnc_colrlist_td/src/generated.rs
mkdir -p rust/cnc_colrlist_td/generated
cp cpp/extracted/colrlist_td/colrlist.raw.rs rust/cnc_colrlist_td/generated/colrlist.raw.rs
rm -f cpp/extracted/colrlist_td/compile_commands.json cpp/extracted/colrlist_td/colrlist.raw.rs cpp/extracted/colrlist_td/colrlist.o
echo "done"
