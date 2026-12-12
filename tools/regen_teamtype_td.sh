#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_teamtype_td.py" cpp/extracted/teamtype_td
find "$root/cpp/extracted/teamtype_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/teamtype_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/teamtype_td", "file": "teamtype_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","teamtype_td.cpp","-o","teamtype_td.o"]}]
JSON2
rm -f teamtype_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o teamtype_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/teamtype_td/teamtype_td.raw.rs /tmp/cnc_teamtype_td.1.rs
python3 tools/patch_teamtype_td_output.py /tmp/cnc_teamtype_td.1.rs /tmp/cnc_teamtype_td.2.rs
mkdir -p rust/cnc_teamtype_td/src rust/cnc_teamtype_td/generated
cp /tmp/cnc_teamtype_td.2.rs rust/cnc_teamtype_td/src/generated.rs
cp cpp/extracted/teamtype_td/teamtype_td.raw.rs rust/cnc_teamtype_td/generated/teamtype_td.raw.rs
rm -f cpp/extracted/teamtype_td/compile_commands.json cpp/extracted/teamtype_td/teamtype_td.raw.rs cpp/extracted/teamtype_td/teamtype_td.o
echo "done"
