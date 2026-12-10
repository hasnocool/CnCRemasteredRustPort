#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_drawrect_w32.py" cpp/extracted/drawrect_w32
cd cpp/extracted/drawrect_w32
python3 - <<'PYEOF'
import json, os
def args(file):
    ap = os.path.join(os.getcwd(), file)
    return ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem",os.path.join(os.getcwd(),"..","..","win32shim"),"-c",ap,"-o",ap+".o"]
files = ["drawrectstub.cpp", "drawrect.cpp"]
json.dump([{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files], open("compile_commands.json","w"), indent=1)
PYEOF
rm -f drawrect.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o drawrect.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/drawrect_w32/drawrect.raw.rs /tmp/cnc_drawrect_w32.1.rs
python3 tools/patch_drawrect_w32_output.py /tmp/cnc_drawrect_w32.1.rs /tmp/cnc_drawrect_w32.2.rs
mkdir -p rust/cnc_drawrect_w32/src rust/cnc_drawrect_w32/generated
cp /tmp/cnc_drawrect_w32.2.rs rust/cnc_drawrect_w32/src/generated.rs
cp cpp/extracted/drawrect_w32/drawrect.raw.rs rust/cnc_drawrect_w32/generated/drawrect.raw.rs
rm -f cpp/extracted/drawrect_w32/compile_commands.json cpp/extracted/drawrect_w32/drawrect.raw.rs cpp/extracted/drawrect_w32/drawrectstub.cpp.o cpp/extracted/drawrect_w32/drawrect.cpp.o
echo "done"
