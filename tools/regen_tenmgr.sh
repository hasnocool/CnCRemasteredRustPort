#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_tenmgr.py" cpp/extracted/tenmgr
find "$root/cpp/extracted/tenmgr" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/tenmgr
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
files = ["tenmgrstub.cpp", "tenmgr.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f tenmgr.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tenmgr.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tenmgr/tenmgr.raw.rs /tmp/cnc_tenmgr.1.rs
python3 tools/patch_tenmgr_output.py /tmp/cnc_tenmgr.1.rs /tmp/cnc_tenmgr.2.rs
mkdir -p rust/cnc_tenmgr/src rust/cnc_tenmgr/generated
cp /tmp/cnc_tenmgr.2.rs rust/cnc_tenmgr/src/generated.rs
cp cpp/extracted/tenmgr/tenmgr.raw.rs rust/cnc_tenmgr/generated/tenmgr.raw.rs
rm -f cpp/extracted/tenmgr/compile_commands.json cpp/extracted/tenmgr/tenmgr.raw.rs cpp/extracted/tenmgr/tenmgrstub.cpp.o cpp/extracted/tenmgr/tenmgr.cpp.o
echo "done"
