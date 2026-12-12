#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_tevent.py" cpp/extracted/tevent
find "$root/cpp/extracted/tevent" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/tevent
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
files = ["teventstub.cpp", "tevent.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f tevent.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tevent.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tevent/tevent.raw.rs /tmp/cnc_tevent.1.rs
python3 tools/patch_tevent_output.py /tmp/cnc_tevent.1.rs /tmp/cnc_tevent.2.rs
mkdir -p rust/cnc_tevent/src rust/cnc_tevent/generated
cp /tmp/cnc_tevent.2.rs rust/cnc_tevent/src/generated.rs
cp cpp/extracted/tevent/tevent.raw.rs rust/cnc_tevent/generated/tevent.raw.rs
rm -f cpp/extracted/tevent/compile_commands.json cpp/extracted/tevent/tevent.raw.rs cpp/extracted/tevent/teventstub.o cpp/extracted/tevent/tevent.o
echo "done"
