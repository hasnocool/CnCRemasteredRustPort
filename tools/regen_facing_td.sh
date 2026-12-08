#!/usr/bin/env bash
# Re-translate cpp/extracted/facing_td (`FacingClass` Tiberian Dawn twin).
# Closure: facing.cpp plus facing.h, which reaches the six names the umbrella
# `function.h` used to supply through facingstub.h, and facingstub.cpp, which
# holds the live `Facing32` table.
#
# `tools/prepare_facing_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, all six closure names still reached
# (`ABS`, `MIN`, `Facing_To_32` in the source, because macros never survive
# preprocessing), and the module's own members present.
#
# `tools/patch_facing_td_output.py` is the second post-step, and it asserts the
# `DirType`/`Facing32`/`Facing_To_32` closure names and every method survived,
# plus the Tiberian Dawn constants.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_facing_td.py" cpp/extracted/facing_td

cd cpp/extracted/facing_td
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

files = ["facing.cpp", "facingstub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f facing.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o facing.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/facing_td/facing.raw.rs /tmp/cnc_facing_td.1.rs
python3 tools/patch_facing_td_output.py /tmp/cnc_facing_td.1.rs /tmp/cnc_facing_td.2.rs
cp /tmp/cnc_facing_td.2.rs rust/cnc_facing_td/src/generated.rs
cp cpp/extracted/facing_td/facing.raw.rs rust/cnc_facing_td/generated/facing.raw.rs
rm -f cpp/extracted/facing_td/compile_commands.json cpp/extracted/facing_td/facing.raw.rs
echo "done"