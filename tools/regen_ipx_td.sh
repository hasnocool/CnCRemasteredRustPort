#!/usr/bin/env bash
# Re-translate cpp/extracted/ipx_td (TIBERIANDAWN/IPX.CPP) into rust/cnc_ipx_td.
# Byte-stable from the checked-in extraction. Shipped defines leave
# NOT_FOR_WIN95 undefined, under which only IPX_SPX_Installed's
# `return (IPX_Initialise());` is live (4 own live lines measured); all
# DOS bodies are compiled out and kept verbatim in the extraction.
# `ipxstub.cpp` (the IPX_Initialise recorder) is translated first. No
# patch pass needed.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_ipx_td.py" cpp/extracted/ipx_td
find "$root/cpp/extracted/ipx_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd "$root/cpp/extracted/ipx_td"
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipx_td", "file": "ipxstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","ipxstub.cpp","-o","ipxstub.o"]},
 {"directory": "$root/cpp/extracted/ipx_td", "file": "ipx.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","ipx.cpp","-o","ipx.cpp.o"]}]
JSON2
rm -f ipx.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipx.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipx_td/ipx.raw.rs /tmp/cnc_ipx_td.1.rs
mkdir -p rust/cnc_ipx_td/src rust/cnc_ipx_td/generated
cp /tmp/cnc_ipx_td.1.rs rust/cnc_ipx_td/src/generated.rs
cp cpp/extracted/ipx_td/ipx.raw.rs rust/cnc_ipx_td/generated/ipx.raw.rs
rm -f cpp/extracted/ipx_td/compile_commands.json cpp/extracted/ipx_td/ipx.raw.rs cpp/extracted/ipx_td/ipxstub.o cpp/extracted/ipx_td/ipx.cpp.o
echo "done"
