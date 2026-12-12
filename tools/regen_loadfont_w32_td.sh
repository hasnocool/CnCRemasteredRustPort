#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_loadfont_w32_td.py" cpp/extracted/loadfont_w32_td
find "$root/cpp/extracted/loadfont_w32_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/loadfont_w32_td
python3 - <<'PYEOF'
import json, os
def args(file):
    ap = os.path.join(os.getcwd(), file)
    return ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem",os.path.join(os.getcwd(),"..","..","win32shim"),"-c",ap,"-o",ap+".o"]
files = ["loadfontstub.cpp", "loadfont.cpp"]
json.dump([{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files], open("compile_commands.json","w"), indent=1)
PYEOF
rm -f loadfont.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o loadfont.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/loadfont_w32_td/loadfont.raw.rs /tmp/cnc_loadfont_w32_td.1.rs
python3 tools/patch_loadfont_w32_td_output.py /tmp/cnc_loadfont_w32_td.1.rs /tmp/cnc_loadfont_w32_td.2.rs
mkdir -p rust/cnc_loadfont_w32_td/src rust/cnc_loadfont_w32_td/generated
cp /tmp/cnc_loadfont_w32_td.2.rs rust/cnc_loadfont_w32_td/src/generated.rs
cp cpp/extracted/loadfont_w32_td/loadfont.raw.rs rust/cnc_loadfont_w32_td/generated/loadfont.raw.rs
rm -f cpp/extracted/loadfont_w32_td/compile_commands.json cpp/extracted/loadfont_w32_td/loadfont.raw.rs cpp/extracted/loadfont_w32_td/loadfontstub.cpp.o cpp/extracted/loadfont_w32_td/loadfont.cpp.o
echo "done"
