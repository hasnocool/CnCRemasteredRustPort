#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_saveload_td.py" cpp/extracted/saveload_td
find "$root/cpp/extracted/saveload_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/saveload_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/saveload_td", "file": "saveload_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","saveload_td.cpp","-o","saveload_td.o"]}]
JSON2
rm -f saveload_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o saveload_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/saveload_td/saveload_td.raw.rs /tmp/cnc_saveload_td.1.rs --hierarchy cpp/extracted/saveload_td/hierarchy.json
python3 tools/patch_saveload_td_output.py /tmp/cnc_saveload_td.1.rs /tmp/cnc_saveload_td.2.rs
mkdir -p rust/cnc_saveload_td/src rust/cnc_saveload_td/generated
cp /tmp/cnc_saveload_td.2.rs rust/cnc_saveload_td/src/generated.rs
cp cpp/extracted/saveload_td/saveload_td.raw.rs rust/cnc_saveload_td/generated/saveload_td.raw.rs
rm -f cpp/extracted/saveload_td/compile_commands.json cpp/extracted/saveload_td/saveload_td.raw.rs cpp/extracted/saveload_td/saveload_td.o
echo "done"
