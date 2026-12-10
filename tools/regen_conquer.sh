#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_conquer.py" cpp/extracted/conquer
cd cpp/extracted/conquer
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/conquer", "file": "conquer.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","conquer.cpp","-o","conquer.o"]}]
JSON2
rm -f conquer.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o conquer.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/conquer/conquer.raw.rs /tmp/cnc_conquer.1.rs
python3 tools/patch_conquer_output.py /tmp/cnc_conquer.1.rs /tmp/cnc_conquer.2.rs
mkdir -p rust/cnc_conquer/src rust/cnc_conquer/generated
cp /tmp/cnc_conquer.2.rs rust/cnc_conquer/src/generated.rs
cp cpp/extracted/conquer/conquer.raw.rs rust/cnc_conquer/generated/conquer.raw.rs
rm -f cpp/extracted/conquer/compile_commands.json cpp/extracted/conquer/conquer.raw.rs cpp/extracted/conquer/conquer.o
echo "done"
