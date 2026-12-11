#!/usr/bin/env bash
# Re-translate cpp/extracted/mpu (Red Alert's MPU unit).
#
# MPU.CPP's only body, Get_CPU_Clock, sits under `#ifdef __BORLANDC__`
# (MPU.CPP:38-45), which the shipped clang build does not define, and
# MPU.H wraps the declaration in `#if (0)` (MPU.H:57-66), so the measured
# live unit is 0 own live lines with an empty class set: no function, no
# global, no type. The translation is only the init marker.
#
# tools/prepare_mpu.py runs first and asserts the extraction is still
# prepared: the header routed at mpustub.h, the Borland guard in mpu.cpp,
# the single `#if (0)` guard in mpu.h, the empty closure, and 0 compile
# errors.
#
# tools/patch_mpu_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mpu.py" cpp/extracted/mpu

cd cpp/extracted/mpu
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/mpu", "file": "mpu.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","mpu.cpp","-o","mpu.o"]}]
JSON2
rm -f mpu.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mpu.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mpu/mpu.raw.rs /tmp/cnc_mpu.1.rs
python3 tools/patch_mpu_output.py /tmp/cnc_mpu.1.rs /tmp/cnc_mpu.2.rs
cp /tmp/cnc_mpu.2.rs rust/cnc_mpu/src/generated.rs
mkdir -p rust/cnc_mpu/generated
cp cpp/extracted/mpu/mpu.raw.rs rust/cnc_mpu/generated/mpu.raw.rs
rm -f cpp/extracted/mpu/compile_commands.json cpp/extracted/mpu/mpu.raw.rs cpp/extracted/mpu/mpu.o
echo "done"
