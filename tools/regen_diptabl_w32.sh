#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_diptabl_w32.py" cpp/extracted/diptabl_w32
cd cpp/extracted/diptabl_w32
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/diptabl_w32", "file": "diptabl.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","diptabl.cpp","-o","diptabl.o"]}]
JSON2
rm -f diptabl.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o diptabl.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/diptabl_w32/diptabl.raw.rs /tmp/cnc__diptabl_w32.1.rs
python3 tools/patch_diptabl_w32_output.py /tmp/cnc__diptabl_w32.1.rs /tmp/cnc__diptabl_w32.2.rs
mkdir -p rust/cnc__diptabl_w32/src rust/cnc__diptabl_w32/generated
cp /tmp/cnc__diptabl_w32.2.rs rust/cnc__diptabl_w32/src/generated.rs
cp cpp/extracted/diptabl_w32/diptabl.raw.rs rust/cnc__diptabl_w32/generated/diptabl.raw.rs
rm -f cpp/extracted/diptabl_w32/compile_commands.json cpp/extracted/diptabl_w32/diptabl.raw.rs cpp/extracted/diptabl_w32/diptabl.o
echo "done"
