#!/usr/bin/env bash
# Re-translate cpp/extracted/cdata_td (`TemplateTypeClass`, Tiberian Dawn).
#
# Closure: cdata.cpp, its cdata.h, and the two stub files -- the 217 static
# table entries, the 216-entry `Pointers` array, the nine-argument constructor,
# `From_Name`, `Occupy_List`, `Init`, the two creation routines and the empty
# `One_Time`, plus the flattened `AbstractTypeClass` / `ObjectTypeClass` bases,
# the five enumerations, the theater suffix table, the name-token
# `MixFileClass::Retrieve` and the deterministic icon control map.
#
# `tools/prepare_cdata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `cdata.h`, the two enum loops rewritten, the
# 217 shipped entries, both TUs compiling to 0 errors, and a probe over the
# pinned enumerations, layout, table entries, `From_Name`, `Init` tokens,
# occupy list and creation records.
#
# `tools/patch_cdata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefixes
# and the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cdata_td.py" cpp/extracted/cdata_td

cd cpp/extracted/cdata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/cdata_td", "file": "cdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","cdata.cpp","-o","cdata.o"]},
 {"directory": "$root/cpp/extracted/cdata_td", "file": "cdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","cdatastub.cpp","-o","cdatastub.o"]}]
JSON
rm -f cdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cdata_td/cdata.raw.rs /tmp/cnc_cdata_td.1.rs
python3 tools/patch_cdata_td_output.py /tmp/cnc_cdata_td.1.rs /tmp/cnc_cdata_td.2.rs
cp /tmp/cnc_cdata_td.2.rs rust/cnc_cdata_td/src/generated.rs
cp cpp/extracted/cdata_td/cdata.raw.rs rust/cnc_cdata_td/generated/cdata_td.raw.rs
rm -f cpp/extracted/cdata_td/compile_commands.json cpp/extracted/cdata_td/cdata.raw.rs cpp/extracted/cdata_td/cdata.o cpp/extracted/cdata_td/cdatastub.o
echo "done"
