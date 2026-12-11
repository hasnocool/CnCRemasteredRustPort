#!/usr/bin/env bash
# Re-translate cpp/extracted/anim (`AnimClass`, Red Alert).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_anim.py" cpp/extracted/anim
find "$root/cpp/extracted/anim" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/anim
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/anim", "file": "anim.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","anim.cpp","-o","anim.o"]},
{"directory": "$root/cpp/extracted/anim", "file": "animstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","animstub.cpp","-o","animstub.o"]}]
JSON2
rm -f anim.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o anim.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/anim/anim.raw.rs /tmp/cnc_anim.1.rs
python3 tools/patch_anim_output.py /tmp/cnc_anim.1.rs /tmp/cnc_anim.2.rs
mkdir -p rust/cnc_anim/src rust/cnc_anim/generated
cp /tmp/cnc_anim.2.rs rust/cnc_anim/src/generated.rs
cp cpp/extracted/anim/anim.raw.rs rust/cnc_anim/generated/anim.raw.rs
rm -f cpp/extracted/anim/compile_commands.json cpp/extracted/anim/anim.raw.rs anim.o
echo "done"
