#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapedplc.py" cpp/extracted/mapedplc
find "$root/cpp/extracted/mapedplc" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mapedplc
python3 - <<'PYEOF'
import json, os
def args(file):
    # Absolute input paths (cpp2rust resolves relative ones
    # against its own working directory, not compile_commands').
    ap = os.path.join(os.getcwd(), file)
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
        "-I.", "-isystem", os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", ap, "-o", ap + ".o",
    ]
files = ["mapedplcstub.cpp", "mapedplc.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapedplc.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapedplc.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapedplc/mapedplc.raw.rs /tmp/cnc_mapedplc.1.rs
python3 tools/patch_mapedplc_output.py /tmp/cnc_mapedplc.1.rs /tmp/cnc_mapedplc.2.rs
mkdir -p rust/cnc_mapedplc/src rust/cnc_mapedplc/generated
cp /tmp/cnc_mapedplc.2.rs rust/cnc_mapedplc/src/generated.rs
cp cpp/extracted/mapedplc/mapedplc.raw.rs rust/cnc_mapedplc/generated/mapedplc.raw.rs
rm -f cpp/extracted/mapedplc/compile_commands.json cpp/extracted/mapedplc/mapedplc.raw.rs cpp/extracted/mapedplc/mapedplcstub.cpp.o cpp/extracted/mapedplc/mapedplc.cpp.o
echo "done"
