#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mcimovie.py" cpp/extracted/mcimovie
cd cpp/extracted/mcimovie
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
files = ["mcimoviestub.cpp", "mcimovie.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mcimovie.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mcimovie.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mcimovie/mcimovie.raw.rs /tmp/cnc_mcimovie.1.rs
python3 tools/patch_mcimovie_output.py /tmp/cnc_mcimovie.1.rs /tmp/cnc_mcimovie.2.rs
mkdir -p rust/cnc_mcimovie/src rust/cnc_mcimovie/generated
cp /tmp/cnc_mcimovie.2.rs rust/cnc_mcimovie/src/generated.rs
cp cpp/extracted/mcimovie/mcimovie.raw.rs rust/cnc_mcimovie/generated/mcimovie.raw.rs
rm -f cpp/extracted/mcimovie/compile_commands.json cpp/extracted/mcimovie/mcimovie.raw.rs cpp/extracted/mcimovie/mcimoviestub.o cpp/extracted/mcimovie/mcimovie.o
echo "done"
