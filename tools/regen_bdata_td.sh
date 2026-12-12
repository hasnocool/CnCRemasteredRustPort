#!/usr/bin/env bash
# Re-translate cpp/extracted/bdata_td (`BuildingTypeClass`, Tiberian Dawn).
#
# Closure: bdata.cpp, its bdata.h, and the two stub files -- the 65 live
# static records, the 65-entry `Pointers` array, the forty-eight-argument
# constructor, `One_Time`, `From_Name`, `Create_And_Place`, `Create_One_Of`,
# `Legal_Placement`, `Who_Can_Build_Me`, `Init`, `Dimensions`,
# `As_Reference`, `Occupy_List`, `Overlap_List`, `Width`/`Height`,
# `Repair_Cost`/`Repair_Step`, `Bib_And_Offset`, `Max_Pips`, `Full_Name`,
# `Raw_Cost` and `Cost_Of`, plus the flattened `AbstractTypeClass` /
# `ObjectTypeClass` / `TechnoTypeClass` bases.
#
# `tools/prepare_bdata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `bdata.h`, the enum loops rewritten, the
# 65 shipped entries, both TUs compiling to 0 errors, and a probe over the
# pinned enumerations, layout, table entries, `From_Name`, `One_Time`/`Init`
# tokens, dimensions, repair cost/step, full name, cost, pips, bib,
# occupy/overlap lists, legal placement, the factory scan, and the creation
# and unlimbo records.
#
# `tools/patch_bdata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base
# prefixes and the three base constructor calls.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bdata_td.py" cpp/extracted/bdata_td
find "$root/cpp/extracted/bdata_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/bdata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/bdata_td", "file": "bdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","bdata.cpp","-o","bdata.o"]},
 {"directory": "$root/cpp/extracted/bdata_td", "file": "bdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","bdatastub.cpp","-o","bdatastub.o"]}]
JSON
rm -f bdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bdata_td/bdata.raw.rs /tmp/cnc_bdata_td.1.rs
python3 tools/patch_bdata_td_output.py /tmp/cnc_bdata_td.1.rs /tmp/cnc_bdata_td.2.rs
mkdir -p rust/cnc_bdata_td/src rust/cnc_bdata_td/generated
cp /tmp/cnc_bdata_td.2.rs rust/cnc_bdata_td/src/generated.rs
cp cpp/extracted/bdata_td/bdata.raw.rs rust/cnc_bdata_td/generated/bdata_td.raw.rs
rm -f cpp/extracted/bdata_td/compile_commands.json cpp/extracted/bdata_td/bdata.raw.rs cpp/extracted/bdata_td/bdata.o cpp/extracted/bdata_td/bdatastub.o
echo "done"
