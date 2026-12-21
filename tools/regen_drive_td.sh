#!/usr/bin/env bash
# Re-translate cpp/extracted/drive_td (TD `DriveClass`).
# Closure: drive.cpp, its foot.h, and footstub.h -- the flattened
# TechnoClass chain plus the recorder hooks. `footstub.cpp` is the
# harness's second TU and is not translated.
#
# `tools/prepare_drive_td.py` runs first and asserts the deterministic
# extraction, 0 compile errors, closure reach, and all shipped bodies.
# `tools/patch_drive_td_output.py` is the second post-step and asserts the
# shape before restoring base fields, routing the recorder hooks and
# publishing the methods.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_drive_td.py" cpp/extracted/drive_td
find "$root/cpp/extracted/drive_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/drive_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/drive_td", "file": "drive.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","drive.cpp","-o","foot.o"]}]
JSON2
rm -f drive.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o drive.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/drive_td/drive.raw.rs /tmp/cnc_drive_td.1.rs --bitfields cpp/extracted/drive_td/bitfields.json
python3 tools/patch_drive_td_output.py /tmp/cnc_drive_td.1.rs /tmp/cnc_drive_td.2.rs
cp /tmp/cnc_drive_td.2.rs rust/cnc_drive_td/src/generated.rs
cp cpp/extracted/drive_td/drive.raw.rs rust/cnc_drive_td/generated/drive.raw.rs
rm -f cpp/extracted/drive_td/compile_commands.json cpp/extracted/drive_td/drive.raw.rs
echo "done"
