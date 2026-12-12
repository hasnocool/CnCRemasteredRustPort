#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_buffglbl_w32.py" cpp/extracted/buffglbl_w32
find "$root/cpp/extracted/buffglbl_w32" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/buffglbl_w32
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/buffglbl_w32", "file": "buffglbl.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","buffglbl.cpp","-o","buffglbl.o"]}]
JSON2
rm -f buffglbl.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o buffglbl.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/buffglbl_w32/buffglbl.raw.rs /tmp/cnc_buffglbl_w32.1.rs
python3 tools/patch_buffglbl_w32_output.py /tmp/cnc_buffglbl_w32.1.rs /tmp/cnc_buffglbl_w32.2.rs
mkdir -p rust/cnc_buffglbl_w32/src rust/cnc_buffglbl_w32/generated
cp /tmp/cnc_buffglbl_w32.2.rs rust/cnc_buffglbl_w32/src/generated.rs
cp cpp/extracted/buffglbl_w32/buffglbl.raw.rs rust/cnc_buffglbl_w32/generated/buffglbl.raw.rs
rm -f cpp/extracted/buffglbl_w32/compile_commands.json cpp/extracted/buffglbl_w32/buffglbl.raw.rs cpp/extracted/buffglbl_w32/buffglbl.o
echo "done"
