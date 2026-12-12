#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_ipxmgr_td.py" cpp/extracted/ipxmgr_td
find "$root/cpp/extracted/ipxmgr_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/ipxmgr_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipxmgr_td", "file": "ipxmgr_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","ipxmgr_td.cpp","-o","ipxmgr_td.o"]}]
JSON2
rm -f ipxmgr_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipxmgr_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipxmgr_td/ipxmgr_td.raw.rs /tmp/cnc_ipxmgr_td.1.rs
python3 tools/patch_ipxmgr_td_output.py /tmp/cnc_ipxmgr_td.1.rs /tmp/cnc_ipxmgr_td.2.rs
mkdir -p rust/cnc_ipxmgr_td/src rust/cnc_ipxmgr_td/generated
cp /tmp/cnc_ipxmgr_td.2.rs rust/cnc_ipxmgr_td/src/generated.rs
cp cpp/extracted/ipxmgr_td/ipxmgr_td.raw.rs rust/cnc_ipxmgr_td/generated/ipxmgr_td.raw.rs
rm -f cpp/extracted/ipxmgr_td/compile_commands.json cpp/extracted/ipxmgr_td/ipxmgr_td.raw.rs cpp/extracted/ipxmgr_td/ipxmgr_td.o
echo "done"
