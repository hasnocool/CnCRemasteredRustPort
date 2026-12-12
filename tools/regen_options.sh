#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"; cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found" >&2; exit 1; }
python3 "$root/tools/prepare_options.py" cpp/extracted/options
cd cpp/extracted/options
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/options", "file": "options.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","options.cpp","-o","options.o"]}]
JSON2
rm -f options.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o options.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/options/options.raw.rs /tmp/cnc_options.1.rs --bitfields cpp/extracted/options/bitfields.json
python3 tools/patch_options_output.py /tmp/cnc_options.1.rs /tmp/cnc_options.2.rs
cp /tmp/cnc_options.2.rs rust/cnc_options/src/generated.rs
mkdir -p rust/cnc_options/generated
cp cpp/extracted/options/options.raw.rs rust/cnc_options/generated/options.raw.rs
rm -f cpp/extracted/options/compile_commands.json cpp/extracted/options/options.raw.rs cpp/extracted/options/options.o
echo "done"
