#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_conquer_td.py" cpp/extracted/conquer_td
find "$root/cpp/extracted/conquer_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/conquer_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/conquer_td", "file": "conquer_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","conquer_td.cpp","-o","conquer_td.o"]}]
JSON2
rm -f conquer_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o conquer_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/conquer_td/conquer_td.raw.rs /tmp/cnc_conquer_td.1.rs --hierarchy cpp/extracted/conquer_td/hierarchy.json
python3 tools/patch_conquer_td_output.py /tmp/cnc_conquer_td.1.rs /tmp/cnc_conquer_td.2.rs
mkdir -p rust/cnc_conquer_td/src rust/cnc_conquer_td/generated
cp /tmp/cnc_conquer_td.2.rs rust/cnc_conquer_td/src/generated.rs
cp cpp/extracted/conquer_td/conquer_td.raw.rs rust/cnc_conquer_td/generated/conquer_td.raw.rs
rm -f cpp/extracted/conquer_td/compile_commands.json cpp/extracted/conquer_td/conquer_td.raw.rs cpp/extracted/conquer_td/conquer_td.o
echo "done"
