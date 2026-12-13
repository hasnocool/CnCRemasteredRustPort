#!/usr/bin/env bash
# Re-translate cpp/extracted/building (`BuildingClass`, Red Alert).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_building.py" cpp/extracted/building
find cpp/extracted/building \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/building
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/building", "file": "building.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","building.cpp","-o","building.o"]}]
JSON2
rm -f building.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o building.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/building/building.raw.rs /tmp/cnc_building.1.rs --bitfields cpp/extracted/building/bitfields.json
python3 tools/patch_building_output.py /tmp/cnc_building.1.rs /tmp/cnc_building.2.rs
cp /tmp/cnc_building.2.rs rust/cnc_building/src/generated.rs
# Committed generated.rs is rustfmt-normalized (ae46a18). lib.rs pulls it
# in via include!(), so cargo fmt skips it; run rustfmt on the file itself
# so regen reproduces the committed file byte-for-byte.
rustfmt --edition 2021 rust/cnc_building/src/generated.rs
cp cpp/extracted/building/building.raw.rs rust/cnc_building/generated/building.raw.rs
rm -f cpp/extracted/building/compile_commands.json cpp/extracted/building/building.raw.rs cpp/extracted/building/building.o
echo "done"
