#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_dipthong_w32.py" cpp/extracted/dipthong_w32
find "$root/cpp/extracted/dipthong_w32" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/dipthong_w32
python3 - <<'PYEOF'
import json, os
def args(file):
    ap = os.path.join(os.getcwd(), file)
    return ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem",os.path.join(os.getcwd(),"..","..","win32shim"),"-c",ap,"-o",ap+".o"]
files = ["dipthongstub.cpp", "dipthong.cpp"]
json.dump([{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files], open("compile_commands.json","w"), indent=1)
PYEOF
rm -f dipthong.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dipthong.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dipthong_w32/dipthong.raw.rs /tmp/cnc_dipthong_w32.1.rs
python3 tools/patch_dipthong_w32_output.py /tmp/cnc_dipthong_w32.1.rs /tmp/cnc_dipthong_w32.2.rs
mkdir -p rust/cnc_dipthong_w32/src rust/cnc_dipthong_w32/generated
cp /tmp/cnc_dipthong_w32.2.rs rust/cnc_dipthong_w32/src/generated.rs
cp cpp/extracted/dipthong_w32/dipthong.raw.rs rust/cnc_dipthong_w32/generated/dipthong.raw.rs
rm -f cpp/extracted/dipthong_w32/compile_commands.json cpp/extracted/dipthong_w32/dipthong.raw.rs cpp/extracted/dipthong_w32/dipthongstub.cpp.o cpp/extracted/dipthong_w32/dipthong.cpp.o
echo "done"
