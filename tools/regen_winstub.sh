#!/usr/bin/env bash
# Re-translate cpp/extracted/winstub (REDALERT/WINSTUB.CPP) under the
# shipped defines (TRUE_FALSE_DEFINED, ENGLISH, WIN32, NDEBUG --
# NDEBUG compiles Assert_Failure out, as shipped).
# Closure: winstub.cpp + winstubstub.h/winstubstub.cpp (focus/sound
# recorders, PCX file/buffer types, palette tables), stub TU first.
# Stages: prepare -> compile_commands.json -> rm raw -> cpp2rust ->
# normalize -> patch -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_winstub.py" cpp/extracted/winstub
find "$root/cpp/extracted/winstub" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/winstub
python3 - <<'PY'
import json, os
def args(file):
    return ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-I.","-isystem",os.path.join(os.getcwd(),"..","..","win32shim"),"-c",file,"-o",file+".o"]
files=["winstubstub.cpp","winstub.cpp"]
json.dump([{"directory":os.getcwd(),"file":f,"arguments":args(f)} for f in files], open("compile_commands.json","w"), indent=1)
PY
rm -f winstub.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o winstub.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/winstub/winstub.raw.rs /tmp/cnc_winstub.1.rs
python3 tools/patch_winstub_output.py /tmp/cnc_winstub.1.rs /tmp/cnc_winstub.2.rs
mkdir -p rust/cnc_winstub/generated
cp /tmp/cnc_winstub.2.rs rust/cnc_winstub/src/generated.rs
cp cpp/extracted/winstub/winstub.raw.rs rust/cnc_winstub/generated/winstub.raw.rs
rm -f cpp/extracted/winstub/compile_commands.json cpp/extracted/winstub/winstub.raw.rs cpp/extracted/winstub/winstubstub.o cpp/extracted/winstub/winstub.o
echo "done"
