#!/usr/bin/env bash
# Re-translate cpp/extracted/foot (RA `FootClass`).
# Closure: foot.cpp, its foot.h/techno.h, and footstub.h -- the flattened
# TechnoClass chain plus the recorder hooks. `footstub.cpp` is the
# harness's second TU and is not translated.
#
# `tools/prepare_foot.py` runs first and asserts the deterministic
# extraction, 0 compile errors, closure reach, and all shipped bodies; it
# also scans FOOT.H's 13 `unsigned :1` flags (IsScanLimited..
# IsMovingOntoBridge) into `cpp/extracted/foot/bitfields.json`, which
# `normalize_cpp2rust.py --bitfields` lowers to one packed `Bits` word.
# `tools/patch_foot_output.py` is the second post-step and asserts the
# shape before restoring base fields, routing the recorder hooks and
# publishing the methods.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_foot.py" cpp/extracted/foot
find cpp/extracted/foot \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/foot
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/foot", "file": "foot.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","foot.cpp","-o","foot.o"]}]
JSON2
rm -f foot.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o foot.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/foot/foot.raw.rs /tmp/cnc_foot.1.rs --bitfields cpp/extracted/foot/bitfields.json
python3 tools/patch_foot_output.py /tmp/cnc_foot.1.rs /tmp/cnc_foot.2.rs
cp /tmp/cnc_foot.2.rs rust/cnc_foot/src/generated.rs
cp cpp/extracted/foot/foot.raw.rs rust/cnc_foot/generated/foot.raw.rs
rm -f cpp/extracted/foot/compile_commands.json cpp/extracted/foot/foot.raw.rs
echo "done"
