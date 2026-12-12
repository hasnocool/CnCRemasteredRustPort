#!/usr/bin/env bash
# Re-translate cpp/extracted/turret_td (TD `TurretClass`).
# Closure: turret.cpp, its turret.h, and turretstub.h -- the flattened
# DriveClass/FacingClass/Coord_Move closure plus the recorder hooks.
# `turretstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_turret_td.py` runs first and asserts the deterministic
# extraction, 0 compile errors, closure reach, and all eleven shipped bodies.
# `tools/patch_turret_td_output.py` is the second post-step and asserts the
# shape before routing the recorder hooks and publishing the methods.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_turret_td.py" cpp/extracted/turret_td
find "$root/cpp/extracted/turret_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/turret_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/turret_td", "file": "turret.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","turret.cpp","-o","turret.o"]}]
JSON2
rm -f turret.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o turret.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/turret_td/turret.raw.rs /tmp/cnc_turret_td.1.rs
python3 tools/patch_turret_td_output.py /tmp/cnc_turret_td.1.rs /tmp/cnc_turret_td.2.rs
cp /tmp/cnc_turret_td.2.rs rust/cnc_turret_td/src/generated.rs
cp cpp/extracted/turret_td/turret.raw.rs rust/cnc_turret_td/generated/turret.raw.rs
rm -f cpp/extracted/turret_td/compile_commands.json cpp/extracted/turret_td/turret.raw.rs cpp/extracted/turret_td/turret.o
echo "done"
