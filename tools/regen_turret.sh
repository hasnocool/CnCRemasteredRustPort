#!/usr/bin/env bash
# Re-translate cpp/extracted/turret (`TurretClass`, Red Alert).
# Closure: turret.cpp, its turret.h, and turretstub.h -- the de-virtualised
# DriveClass plus the forward recorder. `turretstub.cpp` is the harness's second
# TU and is not translated.
#
# `tools/prepare_turret.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `drive.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, the shipped three bodies and one base call survive, and the stub
# carries exactly that closure (UNIT_NONE -1, HOUSE_NONE -1, CELL int16_t, the
# base's TrackNumber -1 / TrackIndex 0 and the cleared flags).
#
# `tools/patch_turret_output.py` is the second post-step and asserts the shape
# and every shipped field before it restores the base initialiser, the base
# default construction and the recorder route, and publishes the constructors.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_turret.py" cpp/extracted/turret

cd cpp/extracted/turret
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/turret", "file": "turret.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","turret.cpp","-o","turret.o"]}]
JSON2
rm -f turret.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o turret.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/turret/turret.raw.rs /tmp/cnc_turret.1.rs
python3 tools/patch_turret_output.py /tmp/cnc_turret.1.rs /tmp/cnc_turret.2.rs
cp /tmp/cnc_turret.2.rs rust/cnc_turret/src/generated.rs
cp cpp/extracted/turret/turret.raw.rs rust/cnc_turret/generated/turret.raw.rs
rm -f cpp/extracted/turret/compile_commands.json cpp/extracted/turret/turret.raw.rs cpp/extracted/turret/turret.o
echo "done"
