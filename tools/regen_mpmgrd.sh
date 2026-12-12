#!/usr/bin/env bash
# Re-translate cpp/extracted/mpmgrd (`MPlayerManClass` from MPMGRD.CPP).
# Closure: mpmgrd.cpp, its mpmgrd.h, and mpmgrdstub.h -- the de-virtualised
# `ConnManClass`, the VxD node/game-definition records and the eight MGen/LPC
# entry points. `mpmgrdstub.cpp` is the harness's synthetic queue and is not
# translated.
#
# `tools/prepare_mpmgrd.py` runs first and asserts the extraction is still
# prepared: `connmgr.h` routed at the stub, the absent DOS headers gone, every
# shipped `unsigned long` pinned to 32 bits, every member and queue constant
# present, and 0 compile errors on both TUs.
#
# `tools/patch_mpmgrd_output.py` is the second post-step and asserts the shape,
# restores the constructor the normaliser drops, and routes the suffixed
# MGen/LPC calls at the crate's `#[no_mangle]` spellings.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mpmgrd.py" cpp/extracted/mpmgrd
find "$root/cpp/extracted/mpmgrd" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/mpmgrd
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/mpmgrd", "file": "mpmgrd.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","mpmgrd.cpp","-o","mpmgrd.o"]}]
JSON
rm -f mpmgrd.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mpmgrd.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mpmgrd/mpmgrd.raw.rs /tmp/cnc_mpmgrd.1.rs
python3 tools/patch_mpmgrd_output.py /tmp/cnc_mpmgrd.1.rs /tmp/cnc_mpmgrd.2.rs
cp /tmp/cnc_mpmgrd.2.rs rust/cnc_mpmgrd/src/generated.rs
cp cpp/extracted/mpmgrd/mpmgrd.raw.rs rust/cnc_mpmgrd/generated/mpmgrd.raw.rs
rm -f cpp/extracted/mpmgrd/compile_commands.json cpp/extracted/mpmgrd/mpmgrd.raw.rs cpp/extracted/mpmgrd/mpmgrd.o
echo "done"
