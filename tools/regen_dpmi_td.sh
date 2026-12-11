#!/usr/bin/env bash
# Re-translate cpp/extracted/dpmi_td (Tiberian Dawn's DPMI unit).
#
# DPMI.CPP is wrapped whole in `#if (0)` (DPMI.CPP:36-172) and DPMI.H is
# only included from inside that dead guard, so the measured live unit is
# 0 own live lines with an empty class set: no function, no global, no
# type. The translation is only the init marker.
#
# tools/prepare_dpmi_td.py runs first and asserts the extraction is still
# prepared: the header routed at dpmistub.h, the single `#if (0)` guard,
# the empty closure, and 0 compile errors.
#
# tools/patch_dpmi_td_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dpmi_td.py" cpp/extracted/dpmi_td

cd cpp/extracted/dpmi_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dpmi_td", "file": "dpmi.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","dpmi.cpp","-o","dpmi.o"]}]
JSON2
rm -f dpmi.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dpmi.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dpmi_td/dpmi.raw.rs /tmp/cnc_dpmi_td.1.rs
python3 tools/patch_dpmi_td_output.py /tmp/cnc_dpmi_td.1.rs /tmp/cnc_dpmi_td.2.rs
cp /tmp/cnc_dpmi_td.2.rs rust/cnc_dpmi_td/src/generated.rs
mkdir -p rust/cnc_dpmi_td/generated
cp cpp/extracted/dpmi_td/dpmi.raw.rs rust/cnc_dpmi_td/generated/dpmi.raw.rs
rm -f cpp/extracted/dpmi_td/compile_commands.json cpp/extracted/dpmi_td/dpmi.raw.rs cpp/extracted/dpmi_td/dpmi.o
echo "done"