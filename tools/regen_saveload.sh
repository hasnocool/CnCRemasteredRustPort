#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_saveload.py" cpp/extracted/saveload
cd cpp/extracted/saveload
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/saveload", "file": "saveload.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","saveload.cpp","-o","saveload.o"]}]
JSON2
rm -f saveload.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o saveload.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/saveload/saveload.raw.rs /tmp/cnc_saveload.1.rs
python3 tools/patch_saveload_output.py /tmp/cnc_saveload.1.rs /tmp/cnc_saveload.2.rs
mkdir -p rust/cnc_saveload/src rust/cnc_saveload/generated
cp /tmp/cnc_saveload.2.rs rust/cnc_saveload/src/generated.rs
cp cpp/extracted/saveload/saveload.raw.rs rust/cnc_saveload/generated/saveload.raw.rs
rm -f cpp/extracted/saveload/compile_commands.json cpp/extracted/saveload/saveload.raw.rs cpp/extracted/saveload/saveload.o
echo "done"
