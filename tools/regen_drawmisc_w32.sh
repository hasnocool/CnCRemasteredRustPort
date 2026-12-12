#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_drawmisc_w32.py" cpp/extracted/drawmisc_w32
find "$root/cpp/extracted/drawmisc_w32" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/drawmisc_w32
ROOT="$root" python3 -c "import json,os; root=os.environ.get('ROOT',''); data=[{'directory': root + '/cpp/extracted/drawmisc_w32', 'file': 'drawmisc.cpp', 'arguments': ['clang','-x','c++','-std=gnu++14','-fms-extensions','-w','-DTRUE_FALSE_DEFINED','-I.','-isystem', root + '/cpp/win32shim','-c','drawmisc.cpp','-o','drawmisc.o']}]; open('compile_commands.json','w').write(json.dumps(data))"
"$cpp2rust" --model=unsafe --dir=. -o drawmisc.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/drawmisc_w32/drawmisc.raw.rs /tmp/cnc_drawmisc_w32.1.rs
python3 tools/patch_drawmisc_w32_output.py /tmp/cnc_drawmisc_w32.1.rs /tmp/cnc_drawmisc_w32.2.rs
mkdir -p rust/cnc_drawmisc_w32/src rust/cnc_drawmisc_w32/generated
cp /tmp/cnc_drawmisc_w32.2.rs rust/cnc_drawmisc_w32/src/generated.rs
cp cpp/extracted/drawmisc_w32/drawmisc.raw.rs rust/cnc_drawmisc_w32/generated/drawmisc.raw.rs
rm -f cpp/extracted/drawmisc_w32/compile_commands.json cpp/extracted/drawmisc_w32/drawmisc.raw.rs cpp/extracted/drawmisc_w32/drawmisc.o
echo "done"
