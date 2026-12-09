#!/usr/bin/env bash
# Re-translate cpp/extracted/flasher_td (`FlasherClass` Tiberian Dawn twin).
# Closure: flasher.cpp plus flasher.h, which reaches the one name the umbrella
# `function.h` used to supply -- `HOUSE_COUNT` -- through flasherstub.h.
#
# `tools/prepare_flasher_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0 errors
# under the compile_commands flags, `HOUSE_COUNT` is 10 and the stub carries
# exactly that one name (`MonoClass`/`Debug_Dump` are behind `#ifdef CHEAT_KEYS`,
# which nothing defines).
#
# `tools/patch_flasher_td_output.py` is the second post-step and asserts the
# shape, both methods and every shipped constant, refusing a `HOUSE_COUNT` other
# than 10 -- the value carried over from Red Alert is 20.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_flasher_td.py" cpp/extracted/flasher_td

cd cpp/extracted/flasher_td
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

files = ["flasher.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f flasher.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o flasher.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/flasher_td/flasher.raw.rs /tmp/cnc_flasher_td.1.rs
python3 tools/patch_flasher_td_output.py /tmp/cnc_flasher_td.1.rs /tmp/cnc_flasher_td.2.rs
cp /tmp/cnc_flasher_td.2.rs rust/cnc_flasher_td/src/generated.rs
cp cpp/extracted/flasher_td/flasher.raw.rs rust/cnc_flasher_td/generated/flasher.raw.rs
rm -f cpp/extracted/flasher_td/compile_commands.json cpp/extracted/flasher_td/flasher.raw.rs
echo "done"
