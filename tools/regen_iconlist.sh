#!/usr/bin/env bash
# Re-translate cpp/extracted/iconlist (Red Alert's icon list unit).
#
# ICONLIST.CPP sits whole under `#ifdef WOLAPI_INTEGRATION`
# (ICONLIST.CPP:16-907) and ICONLIST.H likewise (ICONLIST.H:16-190), so
# the measured live unit is 0 own live lines with an empty class set:
# no function, no global, no type. The translation is only the init marker.
#
# tools/prepare_iconlist.py runs first and asserts the extraction is still
# prepared: the header routed at iconliststub.h, the single
# WOLAPI_INTEGRATION guard in both files, the empty closure, and 0
# compile errors.
#
# tools/patch_iconlist_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_iconlist.py" cpp/extracted/iconlist

cd cpp/extracted/iconlist
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/iconlist", "file": "iconlist.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","iconlist.cpp","-o","iconlist.o"]}]
JSON2
rm -f iconlist.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o iconlist.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/iconlist/iconlist.raw.rs /tmp/cnc_iconlist.1.rs
python3 tools/patch_iconlist_output.py /tmp/cnc_iconlist.1.rs /tmp/cnc_iconlist.2.rs
cp /tmp/cnc_iconlist.2.rs rust/cnc_iconlist/src/generated.rs
mkdir -p rust/cnc_iconlist/generated
cp cpp/extracted/iconlist/iconlist.raw.rs rust/cnc_iconlist/generated/iconlist.raw.rs
rm -f cpp/extracted/iconlist/compile_commands.json cpp/extracted/iconlist/iconlist.raw.rs cpp/extracted/iconlist/iconlist.o
echo "done"
