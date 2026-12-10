#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_session.py" cpp/extracted/session
cd cpp/extracted/session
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
files = ["sessionstub.cpp", "session.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f session.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o session.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/session/session.raw.rs /tmp/cnc_session.1.rs
python3 tools/patch_session_output.py /tmp/cnc_session.1.rs /tmp/cnc_session.2.rs
mkdir -p rust/cnc_session/src rust/cnc_session/generated
cp /tmp/cnc_session.2.rs rust/cnc_session/src/generated.rs
cp cpp/extracted/session/session.raw.rs rust/cnc_session/generated/session.raw.rs
rm -f cpp/extracted/session/compile_commands.json cpp/extracted/session/session.raw.rs cpp/extracted/session/sessionstub.cpp.o cpp/extracted/session/session.cpp.o
echo "done"
