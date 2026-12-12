#!/usr/bin/env bash
# Re-translate cpp/extracted/noseqcon_td (NonSequencedConnClass).
# Closure: noseqcon.cpp, its noseqcon.h, and noseqconstub.h -- the reached
# slices of ConnectionClass and CommBufferClass with their shipped bodies.
# noseqconstub.cpp is the harness's recorder TU and is not translated.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_noseqcon_td.py" cpp/extracted/noseqcon_td

cd cpp/extracted/noseqcon_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/noseqcon_td", "file": "noseqcon.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWWLIB32_H","-I.","-isystem","$root/cpp/win32shim","-c","noseqcon.cpp","-o","noseqcon.o"]}]
JSON
rm -f noseqcon.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o noseqcon.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/noseqcon_td/noseqcon.raw.rs /tmp/cnc_noseqcon_td.1.rs --hierarchy cpp/extracted/noseqcon_td/hierarchy.json
python3 tools/patch_noseqcon_td_output.py /tmp/cnc_noseqcon_td.1.rs /tmp/cnc_noseqcon_td.2.rs
cp /tmp/cnc_noseqcon_td.2.rs rust/cnc_noseqcon_td/src/generated.rs
cp cpp/extracted/noseqcon_td/noseqcon.raw.rs rust/cnc_noseqcon_td/generated/noseqcon.raw.rs
rm -f cpp/extracted/noseqcon_td/compile_commands.json cpp/extracted/noseqcon_td/noseqcon.raw.rs cpp/extracted/noseqcon_td/noseqcon.o
echo "done"
