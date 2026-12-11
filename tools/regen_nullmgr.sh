#!/usr/bin/env bash
# Re-translate cpp/extracted/nullmgr (Red Alert's null-modem manager unit).
#
# NULLMGR.CPP is wrapped whole in `#if (0)//PG` (line 49 to the closing
# `#endif` at line 2617), so the measured live unit is 0 own live lines
# with an empty class set: no function, no global, no type. NULLMGR.H
# is live declarations only (`NullModemClass`), with no definitions, so
# it adds no live code to the .CPP unit. The translation is only the
# init marker.
#
# tools/prepare_nullmgr.py runs first and asserts the extraction is
# still prepared: the header routed at nullmgrstub.h, the `#if (0)//PG`
# guard in nullmgr.cpp, the live header declaration, the empty closure,
# and 0 compile errors.
#
# tools/patch_nullmgr_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_nullmgr.py" cpp/extracted/nullmgr

cd cpp/extracted/nullmgr
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/nullmgr", "file": "nullmgr.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","nullmgr.cpp","-o","nullmgr.o"]}]
JSON2
rm -f nullmgr.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o nullmgr.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/nullmgr/nullmgr.raw.rs /tmp/cnc_nullmgr.1.rs
python3 tools/patch_nullmgr_output.py /tmp/cnc_nullmgr.1.rs /tmp/cnc_nullmgr.2.rs
cp /tmp/cnc_nullmgr.2.rs rust/cnc_nullmgr/src/generated.rs
mkdir -p rust/cnc_nullmgr/generated
cp cpp/extracted/nullmgr/nullmgr.raw.rs rust/cnc_nullmgr/generated/nullmgr.raw.rs
rm -f cpp/extracted/nullmgr/compile_commands.json cpp/extracted/nullmgr/nullmgr.raw.rs cpp/extracted/nullmgr/nullmgr.o
echo "done"
