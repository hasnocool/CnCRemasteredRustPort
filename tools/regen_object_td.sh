#!/usr/bin/env bash
# Re-translate cpp/extracted/object_td (`ObjectClass`/`ObjectTypeClass`,
# Tiberian Dawn).
#
# `TIBERIANDAWN/OBJECT.CPP` is the ObjectClass base: the type constructor
# and its one-line queries, the object constructor, the coordinate/mission
# defaults, selection, limbo, detach, damage, mark and render. Measured:
# 538 own live lines. The stub de-virtualises ObjectClass (recorder ClassOf
# pointer, Draw_It recorder, *Override fields for the three dispatch
# queries), narrows ObjectTypeClass, and records every foreign runtime it
# reaches (Map, Logic, CurrentObject, the eight object vectors, Special,
# LogicPage, PlayerPtr, the game flags, Modify_Damage, Target_Legal, the
# shape loaders, MonoClass, Unselect_All).
#
# `tools/prepare_object_td.py` runs first and asserts the extraction is
# still prepared. `tools/patch_object_td_output.py` is the second
# post-step: it asserts the shipped shape and constants, publishes the
# fields/methods, restores the constructors the normaliser drops, defines
# the recorder globals and the dispatch-override bodies, and fixes the
# TechnoClass/FootClass upcasts.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_object_td.py" cpp/extracted/object_td
find "$root/cpp/extracted/object_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/object_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/object_td", "file": "object.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","object.cpp","-o","object.o"]},
 {"directory": "$root/cpp/extracted/object_td", "file": "objectstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","objectstub.cpp","-o","objectstub.o"]}]
JSON2
rm -f object_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o object_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/object_td/object_td.raw.rs /tmp/cnc_object_td.1.rs --bitfields cpp/extracted/object_td/bitfields.json
python3 tools/patch_object_td_output.py /tmp/cnc_object_td.1.rs /tmp/cnc_object_td.2.rs
cp /tmp/cnc_object_td.2.rs rust/cnc_object_td/src/generated.rs
mkdir -p rust/cnc_object_td/generated
cp cpp/extracted/object_td/object_td.raw.rs rust/cnc_object_td/generated/object_td.raw.rs
rm -f cpp/extracted/object_td/compile_commands.json cpp/extracted/object_td/object_td.raw.rs cpp/extracted/object_td/object.o cpp/extracted/object_td/objectstub.o
echo "done"
