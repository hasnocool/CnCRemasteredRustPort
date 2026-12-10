#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_miscasm_td.py" cpp/extracted/miscasm_td
cd cpp/extracted/miscasm_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/miscasm_td", "file": "miscasm_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","miscasm_td.cpp","-o","miscasm_td.o"]}]
JSON2
rm -f miscasm_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o miscasm_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/miscasm_td/miscasm_td.raw.rs /tmp/cnc_miscasm_td.1.rs
python3 tools/patch_miscasm_td_output.py /tmp/cnc_miscasm_td.1.rs /tmp/cnc_miscasm_td.2.rs
mkdir -p rust/cnc_miscasm_td/src rust/cnc_miscasm_td/generated
cp /tmp/cnc_miscasm_td.2.rs rust/cnc_miscasm_td/src/generated.rs
cp cpp/extracted/miscasm_td/miscasm_td.raw.rs rust/cnc_miscasm_td/generated/miscasm_td.raw.rs
rm -f cpp/extracted/miscasm_td/compile_commands.json cpp/extracted/miscasm_td/miscasm_td.raw.rs cpp/extracted/miscasm_td/miscasm_td.o
echo "done"
