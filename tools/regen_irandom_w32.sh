#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_irandom_w32.py" cpp/extracted/irandom_w32
cd cpp/extracted/irandom_w32
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/irandom_w32", "file": "irandom.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","irandom.cpp","-o","irandom.o"]}]
JSON2
rm -f irandom.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o irandom.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/irandom_w32/irandom.raw.rs /tmp/cnc_irandom_w32.1.rs
python3 tools/patch_irandom_w32_output.py /tmp/cnc_irandom_w32.1.rs /tmp/cnc_irandom_w32.2.rs
mkdir -p rust/cnc_irandom_w32/src rust/cnc_irandom_w32/generated
cp /tmp/cnc_irandom_w32.2.rs rust/cnc_irandom_w32/src/generated.rs
cp cpp/extracted/irandom_w32/irandom.raw.rs rust/cnc_irandom_w32/generated/irandom.raw.rs
rm -f cpp/extracted/irandom_w32/compile_commands.json cpp/extracted/irandom_w32/irandom.raw.rs cpp/extracted/irandom_w32/irandom.o
echo "done"
