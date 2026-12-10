#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_miscasm.py" cpp/extracted/miscasm
cd cpp/extracted/miscasm
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/miscasm", "file": "miscasm.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","miscasm.cpp","-o","miscasm.o"]}]
JSON2
rm -f miscasm.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o miscasm.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/miscasm/miscasm.raw.rs /tmp/cnc_miscasm.1.rs
python3 tools/patch_miscasm_output.py /tmp/cnc_miscasm.1.rs /tmp/cnc_miscasm.2.rs
mkdir -p rust/cnc_miscasm/src rust/cnc_miscasm/generated
cp /tmp/cnc_miscasm.2.rs rust/cnc_miscasm/src/generated.rs
cp cpp/extracted/miscasm/miscasm.raw.rs rust/cnc_miscasm/generated/miscasm.raw.rs
rm -f cpp/extracted/miscasm/compile_commands.json cpp/extracted/miscasm/miscasm.raw.rs cpp/extracted/miscasm/miscasm.o
echo "done"
