#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_wspipx.py" cpp/extracted/wspipx
find "$root/cpp/extracted/wspipx" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/wspipx
python3 - <<'PYEOF'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
        "-I.", "-isystem", os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["wspipxstub.cpp", "wspipx.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f wspipx.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wspipx.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wspipx/wspipx.raw.rs /tmp/cnc_wspipx.1.rs
python3 tools/patch_wspipx_output.py /tmp/cnc_wspipx.1.rs /tmp/cnc_wspipx.2.rs
mkdir -p rust/cnc_wspipx/src rust/cnc_wspipx/generated
cp /tmp/cnc_wspipx.2.rs rust/cnc_wspipx/src/generated.rs
cp cpp/extracted/wspipx/wspipx.raw.rs rust/cnc_wspipx/generated/wspipx.raw.rs
rm -f cpp/extracted/wspipx/compile_commands.json cpp/extracted/wspipx/wspipx.raw.rs cpp/extracted/wspipx/wspipxstub.o cpp/extracted/wspipx/wspipx.o
echo "done"
