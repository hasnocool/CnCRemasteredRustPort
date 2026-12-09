#!/usr/bin/env bash
# Re-translate cpp/extracted/super_td (`SuperClass`, the Tiberian Dawn twin).
# Closure: super.cpp plus super.h, which reach the five names the umbrella
# `function.h` and `ftimer.h` used to supply through superstub.h. superstub.cpp
# is the harness's second TU -- the frame clock and the voice recorder -- and is
# not translated.
#
# `tools/prepare_super_td.py` runs first and asserts the extraction is still
# prepared: `function.h` and `ftimer.h` routed at the stub, the extraction
# compiling to 0 errors under these exact flags, every closure name still
# reached, the module's own members present, and the stub carrying exactly the
# closure -- no Red Alert timer machinery.
#
# `tools/patch_super_td_output.py` is the second post-step. It asserts the shape
# and every shipped constant *value* before rewriting: VOX_NONE -1,
# ANIMATION_STAGES 102, Fixed_To_Cardinal's +0x80 / 0xFF000000 / 0xFFFF / >>8,
# Cardinal_To_Fixed's zero-base pass-through and <<8, the OldStage -1 sentinel
# and the timer's non-negative clamp. It then re-binds `Frame` and `Speak` and
# publishes the private state the harness compares.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_super_td.py" cpp/extracted/super_td

cd cpp/extracted/super_td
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

files = ["super.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f super.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o super.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/super_td/super.raw.rs /tmp/cnc_super_td.1.rs
python3 tools/patch_super_td_output.py /tmp/cnc_super_td.1.rs /tmp/cnc_super_td.2.rs
cp /tmp/cnc_super_td.2.rs rust/cnc_super_td/src/generated.rs
cp cpp/extracted/super_td/super.raw.rs rust/cnc_super_td/generated/super.raw.rs
rm -f cpp/extracted/super_td/compile_commands.json cpp/extracted/super_td/super.raw.rs
echo "done"
