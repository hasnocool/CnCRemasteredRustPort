#!/usr/bin/env bash
# Re-translate cpp/extracted/intro_td (`Choose_Side`, Tiberian Dawn). Closure:
# intro.cpp plus intro.h, which reach the four names the umbrella `function.h`
# used to supply through introstub.h, and introstub.cpp, which holds the two
# globals' storage.
#
# `tools/prepare_intro_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the unused `textblit.h` dropped, all
# four closure names still reached (`HOUSE_GOOD`/`SCEN_PLAYER_GDI` in the source,
# because they expand at the use site), and the module's own member present.
#
# `tools/patch_intro_td_output.py` is the second post-step, and its assertions are
# the ones that matter: `HOUSE_GOOD == 0` and `SCEN_PLAYER_GDI == 0`, the Tiberian
# Dawn values. The Red Alert crate's 8 does not belong here, and the whole module
# is these two assignments.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_intro_td.py" cpp/extracted/intro_td

cd cpp/extracted/intro_td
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
python3 tools/normalize_cpp2rust.py cpp/extracted/intro_td/intro.raw.rs /tmp/cnc_intro_td.1.rs
python3 tools/patch_intro_td_output.py /tmp/cnc_intro_td.1.rs /tmp/cnc_intro_td.2.rs
cp /tmp/cnc_intro_td.2.rs rust/cnc_intro_td/src/generated.rs
cp cpp/extracted/intro_td/intro.raw.rs rust/cnc_intro_td/generated/intro.raw.rs
rm -f cpp/extracted/intro_td/compile_commands.json cpp/extracted/intro_td/intro.raw.rs
echo "done"