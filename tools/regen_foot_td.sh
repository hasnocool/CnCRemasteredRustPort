#!/usr/bin/env bash
# Re-translate cpp/extracted/foot_td (TD `FootClass`).
# Closure: foot.cpp, its foot.h, and footstub.h -- the flattened
# TechnoClass chain plus the recorder hooks. `footstub.cpp` is the
# harness's second TU and is not translated.
#
# `tools/prepare_foot_td.py` runs first and asserts the deterministic
# extraction, 0 compile errors, closure reach, and all 41 shipped bodies.
# `tools/patch_foot_td_output.py` is the second post-step and asserts the
# shape before restoring base fields, routing the recorder hooks and
# publishing the methods.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_foot_td.py" cpp/extracted/foot_td
find cpp/extracted/foot_td \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/foot_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/foot_td", "file": "foot.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","foot.cpp","-o","foot.o"]}]
JSON2
rm -f foot.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o foot.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/foot_td/foot.raw.rs /tmp/cnc_foot_td.1.rs --bitfields cpp/extracted/foot_td/bitfields.json
python3 tools/patch_foot_td_output.py /tmp/cnc_foot_td.1.rs /tmp/cnc_foot_td.2.rs
cp /tmp/cnc_foot_td.2.rs rust/cnc_foot_td/src/generated.rs
cp cpp/extracted/foot_td/foot.raw.rs rust/cnc_foot_td/generated/foot.raw.rs
rm -f cpp/extracted/foot_td/compile_commands.json cpp/extracted/foot_td/foot.raw.rs
echo "done"
