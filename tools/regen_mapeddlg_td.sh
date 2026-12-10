#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapeddlg_td.py" cpp/extracted/mapeddlg_td
cd cpp/extracted/mapeddlg_td
python3 - <<'PYEOF'
import json, os
def args(file):
    ap = os.path.join(os.getcwd(), file)
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS",
        "-I.", "-isystem", os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", ap, "-o", ap + ".o",
    ]
files = ["mapeddlgtdstub.cpp", "mapeddlg_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapeddlg_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapeddlg_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapeddlg_td/mapeddlg_td.raw.rs /tmp/cnc_mapeddlg_td.1.rs
python3 tools/patch_mapeddlg_td_output.py /tmp/cnc_mapeddlg_td.1.rs /tmp/cnc_mapeddlg_td.2.rs
mkdir -p rust/cnc_mapeddlg_td/src rust/cnc_mapeddlg_td/generated
cp /tmp/cnc_mapeddlg_td.2.rs rust/cnc_mapeddlg_td/src/generated.rs
cp cpp/extracted/mapeddlg_td/mapeddlg_td.raw.rs rust/cnc_mapeddlg_td/generated/mapeddlg_td.raw.rs
rm -f cpp/extracted/mapeddlg_td/compile_commands.json cpp/extracted/mapeddlg_td/mapeddlg_td.raw.rs cpp/extracted/mapeddlg_td/mapeddlgtdstub.cpp.o cpp/extracted/mapeddlg_td/mapeddlg_td.cpp.o
echo "done"
