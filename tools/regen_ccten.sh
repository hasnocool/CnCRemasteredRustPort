#!/usr/bin/env bash
# Re-translate cpp/extracted/ccten (`CCTEN.CPP`, the TEN connection control).
#
# `TEN` is 0 in the shipped build (`REDALERT/DEFINES.H:186`), so the unit is
# the nine `#else`/empty fallbacks and one TU. `tools/prepare_ccten.py` routes
# function.h at ccten.h, pins `TEN 0`, drops the dead TEN include block and
# asserts 0 errors. `tools/patch_ccten_output.py` asserts the exact nine-body
# shape before writing `generated.rs`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccten.py" cpp/extracted/ccten

cd cpp/extracted/ccten
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/ccten", "file": "ccten.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","ccten.cpp","-o","ccten.o"]}]
JSON
rm -f ccten.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccten.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccten/ccten.raw.rs /tmp/cnc_ccten.1.rs
python3 tools/patch_ccten_output.py /tmp/cnc_ccten.1.rs /tmp/cnc_ccten.2.rs
mkdir -p rust/cnc_ccten/generated
cp /tmp/cnc_ccten.2.rs rust/cnc_ccten/src/generated.rs
cp cpp/extracted/ccten/ccten.raw.rs rust/cnc_ccten/generated/ccten.raw.rs
rm -f cpp/extracted/ccten/compile_commands.json cpp/extracted/ccten/ccten.raw.rs cpp/extracted/ccten/ccten.o
echo "done"
