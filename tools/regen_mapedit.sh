#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapedit.py" cpp/extracted/mapedit
find "$root/cpp/extracted/mapedit" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mapedit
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
files = ["mapeditstub.cpp", "mapedit.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapedit.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapedit.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapedit/mapedit.raw.rs /tmp/cnc_mapedit.1.rs
python3 tools/patch_mapedit_output.py /tmp/cnc_mapedit.1.rs /tmp/cnc_mapedit.2.rs
mkdir -p rust/cnc_mapedit/src rust/cnc_mapedit/generated
cp /tmp/cnc_mapedit.2.rs rust/cnc_mapedit/src/generated.rs
cp cpp/extracted/mapedit/mapedit.raw.rs rust/cnc_mapedit/generated/mapedit.raw.rs
rm -f cpp/extracted/mapedit/compile_commands.json cpp/extracted/mapedit/mapedit.raw.rs cpp/extracted/mapedit/mapeditstub.cpp.o cpp/extracted/mapedit/mapedit.cpp.o
echo "done"
