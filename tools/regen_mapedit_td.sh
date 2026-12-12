#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapedit_td.py" cpp/extracted/mapedit_td
find "$root/cpp/extracted/mapedit_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mapedit_td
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
files = ["mapedittdstub.cpp", "mapedit_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapedit_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapedit_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapedit_td/mapedit_td.raw.rs /tmp/cnc_mapedit_td.1.rs
python3 tools/patch_mapedit_td_output.py /tmp/cnc_mapedit_td.1.rs /tmp/cnc_mapedit_td.2.rs
mkdir -p rust/cnc_mapedit_td/src rust/cnc_mapedit_td/generated
cp /tmp/cnc_mapedit_td.2.rs rust/cnc_mapedit_td/src/generated.rs
cp cpp/extracted/mapedit_td/mapedit_td.raw.rs rust/cnc_mapedit_td/generated/mapedit_td.raw.rs
rm -f cpp/extracted/mapedit_td/compile_commands.json cpp/extracted/mapedit_td/mapedit_td.raw.rs cpp/extracted/mapedit_td/mapedittdstub.cpp.o cpp/extracted/mapedit_td/mapedit_td.cpp.o
echo "done"
