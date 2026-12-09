#!/usr/bin/env bash
# Re-translate cpp/extracted/bbdata_td (`BulletTypeClass`, Tiberian Dawn).
#
# Closure: bbdata.cpp, its bbdata.h, and the two stub files -- the unit's
# nineteen static table entries, the `Pointers` array, the twenty-argument
# constructor and `One_Time`, plus the flattened `AbstractTypeClass` /
# `ObjectTypeClass` bases, the five enumerations, the de-virtualised
# `RawFileClass` / `FileClass`, the name-token `MixFileClass::Retrieve` and the
# shipped `Load_Alloc_Data` body in `bbdatastub.cpp`.
#
# `tools/prepare_bbdata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `bbdata.h`, the nineteen shipped entries,
# the extraction compiling to 0 errors, and a probe over every pinned
# enumeration, layout boundary, table entry, constructor write and `One_Time`
# image token.
#
# `tools/patch_bbdata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bbdata_td.py" cpp/extracted/bbdata_td

cd cpp/extracted/bbdata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/bbdata_td", "file": "bbdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","bbdata.cpp","-o","bbdata.o"]},
 {"directory": "$root/cpp/extracted/bbdata_td", "file": "bbdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","bbdatastub.cpp","-o","bbdatastub.o"]}]
JSON
rm -f bbdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bbdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bbdata_td/bbdata.raw.rs /tmp/cnc_bbdata_td.1.rs
python3 tools/patch_bbdata_td_output.py /tmp/cnc_bbdata_td.1.rs /tmp/cnc_bbdata_td.2.rs
cp /tmp/cnc_bbdata_td.2.rs rust/cnc_bbdata_td/src/generated.rs
cp cpp/extracted/bbdata_td/bbdata.raw.rs rust/cnc_bbdata_td/generated/bbdata_td.raw.rs
rm -f cpp/extracted/bbdata_td/compile_commands.json cpp/extracted/bbdata_td/bbdata.raw.rs cpp/extracted/bbdata_td/bbdata.o cpp/extracted/bbdata_td/bbdatastub.o
echo "done"
