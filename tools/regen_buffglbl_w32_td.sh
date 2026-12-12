#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_buffglbl_w32_td.py" cpp/extracted/buffglbl_w32_td
find "$root/cpp/extracted/buffglbl_w32_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/buffglbl_w32_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/buffglbl_w32_td", "file": "buffglbl.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","buffglbl.cpp","-o","buffglbl.o"]}]
JSON2
rm -f buffglbl.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o buffglbl.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/buffglbl_w32_td/buffglbl.raw.rs /tmp/cnc_buffglbl_w32_td.1.rs
python3 tools/patch_buffglbl_w32_td_output.py /tmp/cnc_buffglbl_w32_td.1.rs /tmp/cnc_buffglbl_w32_td.2.rs
mkdir -p rust/cnc_buffglbl_w32_td/src rust/cnc_buffglbl_w32_td/generated
cp /tmp/cnc_buffglbl_w32_td.2.rs rust/cnc_buffglbl_w32_td/src/generated.rs
cp cpp/extracted/buffglbl_w32_td/buffglbl.raw.rs rust/cnc_buffglbl_w32_td/generated/buffglbl.raw.rs
rm -f cpp/extracted/buffglbl_w32_td/compile_commands.json cpp/extracted/buffglbl_w32_td/buffglbl.raw.rs cpp/extracted/buffglbl_w32_td/buffglbl.o
echo "done"
