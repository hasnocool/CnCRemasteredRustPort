#!/usr/bin/env bash
# Re-translate cpp/extracted/audio_td (`TIBERIANDAWN/AUDIO.CPP`).
#
# Closure: `audio.cpp`, `audiostreamstub.h` (HouseClass, the sound globals, the
# intercepts, the Win32 prototypes, `_makepath`/`Fixed_To_Cardinal`) and
# `audiostreamstub.cpp` (the recorders). The unit's own `audio.h` declares
# `AudioClass`, which this module never uses; it ships beside the extraction.
#
# `tools/prepare_audio_td.py` runs first and asserts the umbrella routed, `long`
# pinned, every member and both tables present, and 0 compile errors.
# `tools/patch_audio_td_output.py` fixes the init hook's moves and publishes the
# closure structs, asserting the 109/46 table sizes and every entry point first.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_audio_td.py" cpp/extracted/audio_td
find "$root/cpp/extracted/audio_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/audio_td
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
python3 tools/normalize_cpp2rust.py cpp/extracted/audio_td/audio.raw.rs /tmp/cnc_audio_td.1.rs
python3 tools/patch_audio_td_output.py /tmp/cnc_audio_td.1.rs /tmp/cnc_audio_td.2.rs
cp /tmp/cnc_audio_td.2.rs rust/cnc_audio_td/src/generated.rs
cp cpp/extracted/audio_td/audio.raw.rs rust/cnc_audio_td/generated/audio_td.raw.rs
rm -f cpp/extracted/audio_td/compile_commands.json \
      cpp/extracted/audio_td/audio.raw.rs \
      cpp/extracted/audio_td/audio.cpp.o \
      cpp/extracted/audio_td/audiostreamstub.cpp.o
echo "done"
