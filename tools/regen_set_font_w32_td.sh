#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_set_font_w32_td.py" cpp/extracted/set_font_w32_td
cd cpp/extracted/set_font_w32_td
python3 - <<'PYEOF'
import json, os
def args(file):
    ap = os.path.join(os.getcwd(), file)
    return ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem",os.path.join(os.getcwd(),"..","..","win32shim"),"-c",ap,"-o",ap+".o"]
files = ["set_fontstub.cpp", "set_font.cpp"]
json.dump([{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files], open("compile_commands.json","w"), indent=1)
PYEOF
rm -f set_font.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o set_font.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/set_font_w32_td/set_font.raw.rs /tmp/cnc_set_font_w32_td.1.rs
python3 tools/patch_set_font_w32_td_output.py /tmp/cnc_set_font_w32_td.1.rs /tmp/cnc_set_font_w32_td.2.rs
mkdir -p rust/cnc_set_font_w32_td/src rust/cnc_set_font_w32_td/generated
cp /tmp/cnc_set_font_w32_td.2.rs rust/cnc_set_font_w32_td/src/generated.rs
cp cpp/extracted/set_font_w32_td/set_font.raw.rs rust/cnc_set_font_w32_td/generated/set_font.raw.rs
rm -f cpp/extracted/set_font_w32_td/compile_commands.json cpp/extracted/set_font_w32_td/set_font.raw.rs cpp/extracted/set_font_w32_td/set_fontstub.cpp.o cpp/extracted/set_font_w32_td/set_font.cpp.o
echo "done"
