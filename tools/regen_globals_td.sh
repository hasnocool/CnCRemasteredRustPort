#!/usr/bin/env bash
# Re-translate cpp/extracted/globals_td (`TIBERIANDAWN/GLOBALS.CPP`).
#
# Closure: `globals.cpp`, its `globalsstub.h` -- the shipped build defines,
# the enumerations and counts, and every instantiated class narrowed to its
# reached surface. TD's unit owns no `fixed` global, so there is no
# `fixed.h`/`fixed.cpp` pair here (unlike the RA twin).
#
# `tools/prepare_globals_td.py` runs first and asserts the extraction is
# still prepared: re-derived from the vendor tree with only the umbrella
# routed at `globalsstub.h`, every shipped definition present, the stub
# carrying exactly the closure, and the extraction compiling to 0 errors
# under the exact flags.
#
# `tools/patch_globals_td_output.py` is the post-step: it asserts the shape
# and every shipped constant, and converts the one static the normaliser
# leaves as a raw `LazyCell` (`OverridePath_38`) to the `OnceLock` shape.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_globals_td.py"
find "$root/cpp/extracted/globals_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/globals_td
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["globals.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f globals.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o globals.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/globals_td/globals.raw.rs /tmp/cnc_globals_td.1.rs
python3 tools/patch_globals_td_output.py /tmp/cnc_globals_td.1.rs /tmp/cnc_globals_td.2.rs
mkdir -p rust/cnc_globals_td/generated
cp /tmp/cnc_globals_td.2.rs rust/cnc_globals_td/src/generated.rs
cp cpp/extracted/globals_td/globals.raw.rs rust/cnc_globals_td/generated/globals.raw.rs
rm -f cpp/extracted/globals_td/compile_commands.json cpp/extracted/globals_td/globals.raw.rs \
      cpp/extracted/globals_td/globals.o
echo "done"
