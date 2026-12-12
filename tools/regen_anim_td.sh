#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_anim_td.py" cpp/extracted/anim_td
find "$root/cpp/extracted/anim_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/anim_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/anim_td", "file": "anim_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","anim_td.cpp","-o","anim_td.o"]},
{"directory": "$root/cpp/extracted/anim_td", "file": "animstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","animstub.cpp","-o","animstub.o"]}]
JSON2
rm -f anim_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o anim_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/anim_td/anim_td.raw.rs /tmp/cnc_anim_td.1.rs
python3 tools/patch_anim_td_output.py /tmp/cnc_anim_td.1.rs /tmp/cnc_anim_td.2.rs
mkdir -p rust/cnc_anim_td/src rust/cnc_anim_td/generated
cp /tmp/cnc_anim_td.2.rs rust/cnc_anim_td/src/generated.rs
cp cpp/extracted/anim_td/anim_td.raw.rs rust/cnc_anim_td/generated/anim_td.raw.rs
rm -f cpp/extracted/anim_td/compile_commands.json cpp/extracted/anim_td/anim_td.raw.rs cpp/extracted/anim_td/anim_td.o cpp/extracted/anim_td/animstub.o
echo "done"
