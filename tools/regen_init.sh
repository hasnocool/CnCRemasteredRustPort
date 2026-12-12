#!/usr/bin/env bash
# Re-translate cpp/extracted/init (`INIT.CPP` from REDALERT/INIT.CPP,
# 1263 own live lines under shipped defines).
#
# Closure: init.cpp and initstub.h/initstub.cpp -- the recorder closure
# (heaps, mixfiles, session/scenario/special/rules/options, palettes,
# pages, remap schemes, theme, DDE/winsock, DVD registry) translated with
# the unit so both halves of the differential harness run the same closure.
#
# `init.cpp` is the last TU, so the post-step's numeric suffixes are stable
# for that order. `tools/prepare_init.py` runs first and asserts the
# extraction is still prepared (see its docstring);
# `tools/patch_init_output.py` is the post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_init.py" cpp/extracted/init
find "$root/cpp/extracted/init" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/init
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["initstub.cpp", "init.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f init.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o init.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/init/init.raw.rs /tmp/cnc_init.1.rs
python3 tools/patch_init_output.py /tmp/cnc_init.1.rs /tmp/cnc_init.2.rs
mkdir -p rust/cnc_init/generated
cp /tmp/cnc_init.2.rs rust/cnc_init/src/generated.rs
cp cpp/extracted/init/init.raw.rs rust/cnc_init/generated/init.raw.rs
rm -f cpp/extracted/init/compile_commands.json cpp/extracted/init/init.raw.rs \
      cpp/extracted/init/initstub.o cpp/extracted/init/init.o
echo "done"
