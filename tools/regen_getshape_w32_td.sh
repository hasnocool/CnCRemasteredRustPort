#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_getshape_w32_td.py" cpp/extracted/getshape_w32_td
cd cpp/extracted/getshape_w32_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/getshape_w32_td", "file": "getshape.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","getshape.cpp","-o","getshape.o"]}]
JSON2
rm -f getshape.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o getshape.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/getshape_w32_td/getshape.raw.rs /tmp/cnc_getshape_w32_td.1.rs
python3 tools/patch_getshape_w32_td_output.py /tmp/cnc_getshape_w32_td.1.rs /tmp/cnc_getshape_w32_td.2.rs
mkdir -p rust/cnc_getshape_w32_td/src rust/cnc_getshape_w32_td/generated
cp /tmp/cnc_getshape_w32_td.2.rs rust/cnc_getshape_w32_td/src/generated.rs
cp cpp/extracted/getshape_w32_td/getshape.raw.rs rust/cnc_getshape_w32_td/generated/getshape.raw.rs
rm -f cpp/extracted/getshape_w32_td/compile_commands.json cpp/extracted/getshape_w32_td/getshape.raw.rs cpp/extracted/getshape_w32_td/getshape.o
echo "done"
