#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_alloc_w32_td.py" cpp/extracted/alloc_w32_td
find "$root/cpp/extracted/alloc_w32_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/alloc_w32_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/alloc_w32_td", "file": "alloc.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","alloc.cpp","-o","alloc.o"]}]
JSON2
rm -f alloc.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o alloc.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/alloc_w32_td/alloc.raw.rs /tmp/cnc_alloc_w32_td.1.rs
python3 tools/patch_alloc_w32_td_output.py /tmp/cnc_alloc_w32_td.1.rs /tmp/cnc_alloc_w32_td.2.rs
mkdir -p rust/cnc_alloc_w32_td/src rust/cnc_alloc_w32_td/generated
cp /tmp/cnc_alloc_w32_td.2.rs rust/cnc_alloc_w32_td/src/generated.rs
cp cpp/extracted/alloc_w32_td/alloc.raw.rs rust/cnc_alloc_w32_td/generated/alloc.raw.rs
rm -f cpp/extracted/alloc_w32_td/compile_commands.json cpp/extracted/alloc_w32_td/alloc.raw.rs cpp/extracted/alloc_w32_td/alloc.o
echo "done"
