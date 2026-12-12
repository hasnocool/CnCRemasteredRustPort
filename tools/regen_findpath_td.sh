#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_findpath_td.py" cpp/extracted/findpath_td
find "$root/cpp/extracted/findpath_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/findpath_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/findpath_td", "file": "findpath_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","findpath_td.cpp","-o","findpath_td.o"]}]
JSON2
rm -f findpath_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o findpath_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/findpath_td/findpath_td.raw.rs /tmp/cnc_findpath_td.1.rs
python3 tools/patch_findpath_td_output.py /tmp/cnc_findpath_td.1.rs /tmp/cnc_findpath_td.2.rs
mkdir -p rust/cnc_findpath_td/src rust/cnc_findpath_td/generated
cp /tmp/cnc_findpath_td.2.rs rust/cnc_findpath_td/src/generated.rs
cp cpp/extracted/findpath_td/findpath_td.raw.rs rust/cnc_findpath_td/generated/findpath_td.raw.rs
rm -f cpp/extracted/findpath_td/compile_commands.json cpp/extracted/findpath_td/findpath_td.raw.rs cpp/extracted/findpath_td/findpath_td.o
echo "done"
