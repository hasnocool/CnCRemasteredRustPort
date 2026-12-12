#!/usr/bin/env bash
# Re-translate cpp/extracted/init_td_td (`INIT.CPP` from TIBERIANDAWN/INIT.CPP,
# 1192 own live lines under shipped defines).
#
# Closure: init_td.cpp and initstub.h/initstub.cpp -- the recorder closure
# (heaps, mixfiles, session/scenario/special/rules/options, palettes,
# pages, remap schemes, theme, DDE/winsock, DVD registry) translated with
# the unit so both halves of the differential harness run the same closure.
#
# `init_td.cpp` is the last TU, so the post-step's numeric suffixes are stable
# for that order. `tools/prepare_init_td.py` runs first and asserts the
# extraction is still prepared (see its docstring);
# `tools/patch_init_td_output.py` is the post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_init_td.py" cpp/extracted/init_td
find "$root/cpp/extracted/init_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/init_td
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["initstub.cpp", "init_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f init_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o init_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/init_td/init_td.raw.rs /tmp/cnc_init_td.1.rs
python3 tools/patch_init_td_output.py /tmp/cnc_init_td.1.rs /tmp/cnc_init_td.2.rs
mkdir -p rust/cnc_init_td/generated
cp /tmp/cnc_init_td.2.rs rust/cnc_init_td/src/generated.rs
cp cpp/extracted/init_td/init_td.raw.rs rust/cnc_init_td/generated/init_td.raw.rs
rm -f cpp/extracted/init_td/compile_commands.json cpp/extracted/init_td/init_td.raw.rs \
      cpp/extracted/init_td/initstub.o cpp/extracted/init_td/init_td.o
echo "done"
