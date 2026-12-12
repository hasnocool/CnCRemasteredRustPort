#!/usr/bin/env bash
# Re-translate cpp/extracted/bullet_td (`BulletClass`, Tiberian Dawn).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bullet_td.py" cpp/extracted/bullet_td
find "$root/cpp/extracted/bullet_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/bullet_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/bullet_td", "file": "bullet_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","bullet_td.cpp","-o","bullet_td.o"]},
{"directory": "$root/cpp/extracted/bullet_td", "file": "bulletstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","bulletstub.cpp","-o","bulletstub.o"]}]
JSON2
rm -f bullet_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bullet_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bullet_td/bullet_td.raw.rs /tmp/cnc_bullet_td.1.rs
python3 tools/patch_bullet_td_output.py /tmp/cnc_bullet_td.1.rs /tmp/cnc_bullet_td.2.rs
mkdir -p rust/cnc_bullet_td/src rust/cnc_bullet_td/generated
cp /tmp/cnc_bullet_td.2.rs rust/cnc_bullet_td/src/generated.rs
cp cpp/extracted/bullet_td/bullet_td.raw.rs rust/cnc_bullet_td/generated/bullet_td.raw.rs
rm -f cpp/extracted/bullet_td/compile_commands.json cpp/extracted/bullet_td/bullet_td.raw.rs bullet_td.o
echo "done"
