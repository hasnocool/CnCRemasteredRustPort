#!/usr/bin/env bash
# Re-translate cpp/extracted/fly_td (`FlyClass`, Tiberian Dawn twin).
#
# Closure: fly.cpp plus fly.h, which reaches the names the umbrella `function.h`
# used to supply through flystub.h -- and flystub.cpp, which holds the two
# behaviour-carrying members: `Coord_Move` routes onto `cnc_coord`, and
# `Fixed_To_Cardinal` is spelled from the shipped MiscAsm.cpp assembly.
#
# `tools/prepare_fly_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, every closure name still reached,
# the Tiberian Dawn literal mask `0xC000C000L` still present (not Red Alert's
# `HIGH_COORD_MASK`), both members present, and both translation units compiling
# to zero errors.
#
# `tools/patch_fly_td_output.py` is the second post-step, and its assertions are
# the unit's shape and the twin's whole hazard: every shipped `MPH_*`/`IMPACT_*`
# value, the `0xC000C000` edge mask (not `0x80008000` and not `0xF0000000`),
# `PIXEL_LEPTON_W` as `256/24` = 10, and `Fixed_To_Cardinal`'s shipped assembly
# semantics -- while rejecting Red Alert's `fixed(speed, 256)` throttle.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_fly_td.py" cpp/extracted/fly_td

cd cpp/extracted/fly_td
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

files = ["fly.cpp", "flystub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f fly.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o fly.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/fly_td/fly.raw.rs /tmp/cnc_fly_td.1.rs
python3 tools/patch_fly_td_output.py /tmp/cnc_fly_td.1.rs /tmp/cnc_fly_td.2.rs
cp /tmp/cnc_fly_td.2.rs rust/cnc_fly_td/src/generated.rs
cp cpp/extracted/fly_td/fly.raw.rs rust/cnc_fly_td/generated/fly.raw.rs
rm -f cpp/extracted/fly_td/compile_commands.json cpp/extracted/fly_td/fly.raw.rs fly.o
echo "done"
