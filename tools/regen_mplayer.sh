#!/usr/bin/env bash
# Re-translate cpp/extracted/mplayer (REDALERT/MPLAYER.CPP).
#
#   1. `tools/prepare_mplayer.py` derives mplayer.cpp from the pristine
#      source (umbrella routed at mplayer.h), asserts the shipped
#      constants and members, and compiles both translation units clean.
#   2. cpp2rust translates mplayerstub.cpp plus mplayer.cpp (the
#      recorder/scripted closure, compiled not hand-translated).
#   3. `tools/patch_mplayer_output.py` asserts every shipped behaviour
#      before rewriting the translator's flattening artefacts.
#
# Run it twice; `generated.rs` and `generated/mplayer.raw.rs` must be
# identical.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mplayer.py" cpp/extracted/mplayer

cd cpp/extracted/mplayer
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["mplayerstub.cpp", "mplayer.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f mplayer.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mplayer.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mplayer/mplayer.raw.rs /tmp/cnc_mplayer.1.rs
python3 tools/patch_mplayer_output.py /tmp/cnc_mplayer.1.rs /tmp/cnc_mplayer.2.rs
mkdir -p rust/cnc_mplayer/generated
cp /tmp/cnc_mplayer.2.rs rust/cnc_mplayer/src/generated.rs
cp cpp/extracted/mplayer/mplayer.raw.rs rust/cnc_mplayer/generated/mplayer.raw.rs
rm -f cpp/extracted/mplayer/compile_commands.json cpp/extracted/mplayer/mplayer.raw.rs cpp/extracted/mplayer/mplayerstub.o cpp/extracted/mplayer/mplayer.o
echo "done"
