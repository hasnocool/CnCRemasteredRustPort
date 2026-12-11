#!/usr/bin/env bash
# Re-translate cpp/extracted/nullmgr_td (Tiberian Dawn's null-modem manager unit).
#
# NULLMGR.CPP is wrapped whole in `#if (0)` (line 57 to the closing
# `#endif` at end of file), so the measured live unit is 0 own live lines
# with an empty class set: no function, no global, no type. NULLMGR.H
# is live declarations only (`NullModemClass`), with no definitions, so
# it adds no live code to the .CPP unit. The translation is only the
# init marker.
#
# tools/prepare_nullmgr_td.py runs first and asserts the extraction is
# still prepared: the .CPP umbrella includes and the header routed at
# nullmgrtdstub.h, the `#if (0)` guard in nullmgr_td.cpp, the live
# header declaration, the empty closure, and 0 compile errors.
#
# tools/patch_nullmgr_td_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_nullmgr_td.py" cpp/extracted/nullmgr_td

cd cpp/extracted/nullmgr_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/nullmgr_td", "file": "nullmgr_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","nullmgr_td.cpp","-o","nullmgr_td.o"]}]
JSON2
rm -f nullmgr_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o nullmgr_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/nullmgr_td/nullmgr_td.raw.rs /tmp/cnc_nullmgr_td.1.rs
python3 tools/patch_nullmgr_td_output.py /tmp/cnc_nullmgr_td.1.rs /tmp/cnc_nullmgr_td.2.rs
cp /tmp/cnc_nullmgr_td.2.rs rust/cnc_nullmgr_td/src/generated.rs
mkdir -p rust/cnc_nullmgr_td/generated
cp cpp/extracted/nullmgr_td/nullmgr_td.raw.rs rust/cnc_nullmgr_td/generated/nullmgr_td.raw.rs
rm -f cpp/extracted/nullmgr_td/compile_commands.json cpp/extracted/nullmgr_td/nullmgr_td.raw.rs cpp/extracted/nullmgr_td/nullmgr_td.o
echo "done"
