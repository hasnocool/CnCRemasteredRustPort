#!/usr/bin/env bash
# Re-translate cpp/extracted/ipx (REDALERT/IPX.CPP) into rust/cnc_ipx.
# Byte-stable from the checked-in extraction. Shipped defines include
# WIN32, under which only IPX_SPX_Installed's `return false;` is live
# (4 own live lines measured); all DOS bodies are compiled out and kept
# verbatim in the extraction. No patch pass needed.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_ipx.py" cpp/extracted/ipx
cd "$root/cpp/extracted/ipx"
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipx", "file": "ipx.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","ipx.cpp","-o","ipx.cpp.o"]}]
JSON2
rm -f ipx.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipx.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipx/ipx.raw.rs /tmp/cnc_ipx.1.rs
mkdir -p rust/cnc_ipx/src rust/cnc_ipx/generated
cp /tmp/cnc_ipx.1.rs rust/cnc_ipx/src/generated.rs
cp cpp/extracted/ipx/ipx.raw.rs rust/cnc_ipx/generated/ipx.raw.rs
rm -f cpp/extracted/ipx/compile_commands.json cpp/extracted/ipx/ipx.raw.rs
echo "done"
