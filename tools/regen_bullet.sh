#!/usr/bin/env bash
# Re-translate cpp/extracted/bullet (`BulletClass`, Red Alert).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bullet.py" cpp/extracted/bullet
find "$root/cpp/extracted/bullet" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/bullet
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/bullet", "file": "bullet.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","bullet.cpp","-o","bullet.o"]},
{"directory": "$root/cpp/extracted/bullet", "file": "bulletstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","bulletstub.cpp","-o","bulletstub.o"]}]
JSON2
rm -f bullet.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bullet.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bullet/bullet.raw.rs /tmp/cnc_bullet.1.rs
python3 tools/patch_bullet_output.py /tmp/cnc_bullet.1.rs /tmp/cnc_bullet.2.rs
mkdir -p rust/cnc_bullet/src rust/cnc_bullet/generated
cp /tmp/cnc_bullet.2.rs rust/cnc_bullet/src/generated.rs
cp cpp/extracted/bullet/bullet.raw.rs rust/cnc_bullet/generated/bullet.raw.rs
rm -f cpp/extracted/bullet/compile_commands.json cpp/extracted/bullet/bullet.raw.rs bullet.o
echo "done"
