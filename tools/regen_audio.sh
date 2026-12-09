#!/usr/bin/env bash
# Re-translate cpp/extracted/audio (`REDALERT/AUDIO.CPP`).
#
# Closure: `audio.cpp`, `audiostreamstub.h` (HouseClass, the sound globals, the
# intercepts, the Win32 prototypes) and `audiostreamstub.cpp` (the recorders).
# The unit's own `audio.h` declares `AudioClass`, which this module never uses;
# it ships beside the extraction.
#
# `tools/prepare_audio.py` runs first and asserts the umbrella routed, `long`
# pinned, every member and both tables present, the shipped 166/116 table
# sizes, and 0 compile errors. `tools/patch_audio_output.py` fixes the init
# hook's moves and publishes the closure structs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_audio.py" cpp/extracted/audio

cd cpp/extracted/audio
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-isystem", os.path.join(root, "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["audio.cpp", "audiostreamstub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f audio.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o audio.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/audio/audio.raw.rs /tmp/cnc_audio.1.rs
python3 tools/patch_audio_output.py /tmp/cnc_audio.1.rs /tmp/cnc_audio.2.rs
cp /tmp/cnc_audio.2.rs rust/cnc_audio/src/generated.rs
cp cpp/extracted/audio/audio.raw.rs rust/cnc_audio/generated/audio.raw.rs
rm -f cpp/extracted/audio/compile_commands.json \
      cpp/extracted/audio/audio.raw.rs \
      cpp/extracted/audio/audio.cpp.o \
      cpp/extracted/audio/audiostreamstub.cpp.o
echo "done"
