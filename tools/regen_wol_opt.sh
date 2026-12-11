#!/usr/bin/env bash
# Re-translate cpp/extracted/wol_opt (Red Alert's WW online options dialog unit).
#
# WOL_OPT.CPP is wrapped whole in `#ifdef WOLAPI_INTEGRATION`
# (WOL_OPT.CPP:16-254), a macro no shipped build defines, so the measured
# live unit is 0 own live lines with an empty class set: no function, no
# global, no type. The translation is only the init marker.
#
# tools/prepare_wol_opt.py runs first and asserts the extraction is still
# prepared: the stub routed at wol_optstub.h, the single
# `#ifdef WOLAPI_INTEGRATION` guard, the empty closure, and 0 compile
# errors.
#
# tools/patch_wol_opt_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wol_opt.py" cpp/extracted/wol_opt

cd cpp/extracted/wol_opt
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/wol_opt", "file": "wol_opt.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","wol_opt.cpp","-o","wol_opt.o"]}]
JSON2
rm -f wol_opt.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wol_opt.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wol_opt/wol_opt.raw.rs /tmp/cnc_wol_opt.1.rs
python3 tools/patch_wol_opt_output.py /tmp/cnc_wol_opt.1.rs /tmp/cnc_wol_opt.2.rs
cp /tmp/cnc_wol_opt.2.rs rust/cnc_wol_opt/src/generated.rs
mkdir -p rust/cnc_wol_opt/generated
cp cpp/extracted/wol_opt/wol_opt.raw.rs rust/cnc_wol_opt/generated/wol_opt.raw.rs
rm -f cpp/extracted/wol_opt/compile_commands.json cpp/extracted/wol_opt/wol_opt.raw.rs cpp/extracted/wol_opt/wol_opt.o
echo "done"
