#!/usr/bin/env bash
# Re-translate cpp/extracted/wol_dnld (Red Alert's WOL download dialog unit).
#
# WOL_DNLD.CPP is wrapped whole in `#ifdef WOLAPI_INTEGRATION`
# (WOL_DNLD.CPP:16-260), and that macro is never defined in the shipped
# build, so the measured live unit is 0 own live lines with an empty
# class set: no function, no global, no type. The translation is only
# the init marker.
#
# tools/prepare_wol_dnld.py runs first and asserts the extraction is still
# prepared: the header routed at wol_dnldstub.h, the single
# `#ifdef WOLAPI_INTEGRATION` guard in wol_dnld.cpp, the empty closure,
# and 0 compile errors.
#
# tools/patch_wol_dnld_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wol_dnld.py" cpp/extracted/wol_dnld

cd cpp/extracted/wol_dnld
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/wol_dnld", "file": "wol_dnld.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","wol_dnld.cpp","-o","wol_dnld.o"]}]
JSON2
rm -f wol_dnld.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wol_dnld.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wol_dnld/wol_dnld.raw.rs /tmp/cnc_wol_dnld.1.rs
python3 tools/patch_wol_dnld_output.py /tmp/cnc_wol_dnld.1.rs /tmp/cnc_wol_dnld.2.rs
cp /tmp/cnc_wol_dnld.2.rs rust/cnc_wol_dnld/src/generated.rs
mkdir -p rust/cnc_wol_dnld/generated
cp cpp/extracted/wol_dnld/wol_dnld.raw.rs rust/cnc_wol_dnld/generated/wol_dnld.raw.rs
rm -f cpp/extracted/wol_dnld/compile_commands.json cpp/extracted/wol_dnld/wol_dnld.raw.rs cpp/extracted/wol_dnld/wol_dnld.o
echo "done"
