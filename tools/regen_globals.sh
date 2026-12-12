#!/usr/bin/env bash
# Re-translate cpp/extracted/globals (`REDALERT/GLOBALS.CPP`).
#
# Closure: `globals.cpp`, its `globalsstub.h` -- the shipped build defines,
# the enumerations and counts, every instantiated class narrowed to its
# reached surface, and the five templates the definitions spell -- and
# `fixed.h`/`fixed.cpp`, so the ASCII constructor and the
# `_1_2`/`_1_4`/`_3_4` constants are the shipped ones.
#
# `globals.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_globals.py` runs first and asserts the extraction is still
# prepared: re-derived from the vendor tree with only the umbrella routed at
# `globalsstub.h`, the `fixed` copies matching `rules`, every shipped
# definition present, the stub carrying exactly the closure, and the
# extraction compiling to 0 errors under the exact flags.
#
# `tools/patch_globals_output.py` is the post-step: it asserts the shape and
# every shipped constant, and fixes any translator shape the normaliser
# leaves behind.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_globals.py"
find "$root/cpp/extracted/globals" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/globals
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["fixed.cpp", "globals.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f globals.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o globals.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/globals/globals.raw.rs /tmp/cnc_globals.1.rs
python3 tools/patch_globals_output.py /tmp/cnc_globals.1.rs /tmp/cnc_globals.2.rs
mkdir -p rust/cnc_globals/generated
cp /tmp/cnc_globals.2.rs rust/cnc_globals/src/generated.rs
cp cpp/extracted/globals/globals.raw.rs rust/cnc_globals/generated/globals.raw.rs
rm -f cpp/extracted/globals/compile_commands.json cpp/extracted/globals/globals.raw.rs \
      cpp/extracted/globals/fixed.o cpp/extracted/globals/globals.o
echo "done"
