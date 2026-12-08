#!/usr/bin/env bash
# Re-translate cpp/extracted/intro (`Choose_Side`). Closure: intro.cpp plus
# intro.h, which reach the two names the umbrella `function.h` used to supply
# through introstub.h, and introstub.cpp, which holds `Whom`'s storage.
#
# `tools/prepare_intro.py` runs first and asserts the extraction is still prepared:
# `function.h` routed at the stub, both closure names still reached (`HOUSE_GOOD`
# in the source, because it is a macro-like enumerator that expands at the use
# site), and the module's own member present.
#
# `tools/patch_intro_output.py` is the second post-step, and its single assertion
# is the one that matters: `HOUSE_GOOD` is 8, measured by walking `Defines.H`'s
# `HousesType`. The whole module is `Whom = HOUSE_GOOD`, so the constant is the
# behaviour.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_intro.py" cpp/extracted/intro

cd cpp/extracted/intro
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

files = ["intro.cpp", "introstub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f intro.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o intro.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/intro/intro.raw.rs /tmp/cnc_intro.1.rs
python3 tools/patch_intro_output.py /tmp/cnc_intro.1.rs /tmp/cnc_intro.2.rs
cp /tmp/cnc_intro.2.rs rust/cnc_intro/src/generated.rs
cp cpp/extracted/intro/intro.raw.rs rust/cnc_intro/generated/intro.raw.rs
rm -f cpp/extracted/intro/compile_commands.json cpp/extracted/intro/intro.raw.rs
echo "done"