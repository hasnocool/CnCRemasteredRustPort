#!/usr/bin/env bash
# Re-translate cpp/extracted/bbdata (`BulletTypeClass`, Red Alert).
#
# Closure: bbdata.cpp, its bbdata.h, and bbdatastub.h -- the unit's six bodies
# plus the flattened `ObjectTypeClass` base, `RTTIType`/`BulletType`/`ArmorType`,
# the bounded `TFixedIHeapClass<BulletTypeClass>`, the four `CCINIClass` readers
# `Read_INI` reaches, and the name-token `MFCD::Retrieve`. One TU; no second
# translation unit is touched.
#
# `tools/prepare_bbdata.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `bbdata.h`, the narrowed `BulletTypes`
# global, the de-virtualised `Read_INI`, the shipped NDEBUG branch, the
# extraction compiling to 0 errors, and a probe over every pinned enumeration,
# layout boundary and constructor/INI value.
#
# `tools/patch_bbdata_output.py` is the second post-step and asserts the shape
# and every shipped constant, then restores the heap's default constructor
# (the normaliser drops cpp2rust's `DefaultConstructibleUnsafe` impl) and
# removes the residual `libcc2rs::register_static_destructor`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bbdata.py" cpp/extracted/bbdata

cd cpp/extracted/bbdata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/bbdata", "file": "bbdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","bbdata.cpp","-o","bbdata.o"]}]
JSON
rm -f bbdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bbdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bbdata/bbdata.raw.rs /tmp/cnc_bbdata.1.rs
python3 tools/patch_bbdata_output.py /tmp/cnc_bbdata.1.rs /tmp/cnc_bbdata.2.rs
cp /tmp/cnc_bbdata.2.rs rust/cnc_bbdata/src/generated.rs
cp cpp/extracted/bbdata/bbdata.raw.rs rust/cnc_bbdata/generated/bbdata.raw.rs
rm -f cpp/extracted/bbdata/compile_commands.json cpp/extracted/bbdata/bbdata.raw.rs cpp/extracted/bbdata/bbdata.o
echo "done"
