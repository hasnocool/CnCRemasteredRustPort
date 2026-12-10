#!/usr/bin/env bash
# Re-translate cpp/extracted/ioobj_td_td (TIBERIANDAWN/IOOBJ.CPP pointer coding, 585 own live lines).
# Closure: ioobj_td.cpp + ioobjstub.h/ioobjstub.cpp (id registry, FileClass
# cursor, TD hierarchy), stub TU first so suffixes stable.
# Stages: prepare -> compile_commands.json -> rm raw -> cpp2rust ->
# normalize -> patch -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_ioobj_td.py" cpp/extracted/ioobj_td
cd cpp/extracted/ioobj_td
python3 - <<'PY'
import json, os
def args(file):
    return ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem",os.path.join(os.getcwd(),"..","..","win32shim"),"-c",file,"-o",file+".o"]
files=["ioobjstub.cpp","ioobj_td.cpp"]
json.dump([{"directory":os.getcwd(),"file":f,"arguments":args(f)} for f in files], open("compile_commands.json","w"), indent=1)
PY
rm -f ioobj_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ioobj_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ioobj_td/ioobj_td.raw.rs /tmp/cnc_ioobj_td.1.rs
python3 tools/patch_ioobj_td_output.py /tmp/cnc_ioobj_td.1.rs /tmp/cnc_ioobj_td.2.rs
mkdir -p rust/cnc_ioobj_td/generated
cp /tmp/cnc_ioobj_td.2.rs rust/cnc_ioobj_td/src/generated.rs
cp cpp/extracted/ioobj_td/ioobj_td.raw.rs rust/cnc_ioobj_td/generated/ioobj_td.raw.rs
rm -f cpp/extracted/ioobj_td/compile_commands.json cpp/extracted/ioobj_td/ioobj_td.raw.rs cpp/extracted/ioobj_td/ioobjstub.o cpp/extracted/ioobj_td/ioobj_td.o
echo "done"
