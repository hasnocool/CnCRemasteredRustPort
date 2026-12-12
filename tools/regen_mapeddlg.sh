#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapeddlg.py" cpp/extracted/mapeddlg
find "$root/cpp/extracted/mapeddlg" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mapeddlg
python3 - <<'PYEOF'
import json, os
def args(file):
    ap = os.path.join(os.getcwd(), file)
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
        "-I.", "-isystem", os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", ap, "-o", ap + ".o",
    ]
files = ["mapeddlgstub.cpp", "mapeddlg.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapeddlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapeddlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapeddlg/mapeddlg.raw.rs /tmp/cnc_mapeddlg.1.rs
python3 tools/patch_mapeddlg_output.py /tmp/cnc_mapeddlg.1.rs /tmp/cnc_mapeddlg.2.rs
mkdir -p rust/cnc_mapeddlg/src rust/cnc_mapeddlg/generated
cp /tmp/cnc_mapeddlg.2.rs rust/cnc_mapeddlg/src/generated.rs
cp cpp/extracted/mapeddlg/mapeddlg.raw.rs rust/cnc_mapeddlg/generated/mapeddlg.raw.rs
rm -f cpp/extracted/mapeddlg/compile_commands.json cpp/extracted/mapeddlg/mapeddlg.raw.rs cpp/extracted/mapeddlg/mapeddlgstub.cpp.o cpp/extracted/mapeddlg/mapeddlg.cpp.o
echo "done"
