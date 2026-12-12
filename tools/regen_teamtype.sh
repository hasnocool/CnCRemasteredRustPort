#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_teamtype.py" cpp/extracted/teamtype
find "$root/cpp/extracted/teamtype" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/teamtype
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/teamtype", "file": "teamtype.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","teamtype.cpp","-o","teamtype.o"]}]
JSON2
rm -f teamtype.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o teamtype.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/teamtype/teamtype.raw.rs /tmp/cnc_teamtype.1.rs
python3 tools/patch_teamtype_output.py /tmp/cnc_teamtype.1.rs /tmp/cnc_teamtype.2.rs
mkdir -p rust/cnc_teamtype/src rust/cnc_teamtype/generated
cp /tmp/cnc_teamtype.2.rs rust/cnc_teamtype/src/generated.rs
cp cpp/extracted/teamtype/teamtype.raw.rs rust/cnc_teamtype/generated/teamtype.raw.rs
rm -f cpp/extracted/teamtype/compile_commands.json cpp/extracted/teamtype/teamtype.raw.rs cpp/extracted/teamtype/teamtype.o
echo "done"
