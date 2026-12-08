#!/usr/bin/env bash
# Re-translate cpp/extracted/facing (`FacingClass`). Closure: facing.cpp plus
# facing.h, which reaches the five names the umbrella `function.h` used to supply
# through facingstub.h, and facingstub.cpp, which holds the live `Facing32` table.
#
# `tools/prepare_facing.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, all five closure names still reached
# (`ABS` in the source, because a macro never survives preprocessing), and the
# module's own members present.
#
# `tools/patch_facing_output.py` is the second post-step, and it asserts the
# `DirType`/`Facing32` closure names and every method survived.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_facing.py" cpp/extracted/facing

cd cpp/extracted/facing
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
python3 tools/normalize_cpp2rust.py cpp/extracted/facing/facing.raw.rs /tmp/cnc_facing.1.rs
python3 tools/patch_facing_output.py /tmp/cnc_facing.1.rs /tmp/cnc_facing.2.rs
cp /tmp/cnc_facing.2.rs rust/cnc_facing/src/generated.rs
cp cpp/extracted/facing/facing.raw.rs rust/cnc_facing/generated/facing.raw.rs
rm -f cpp/extracted/facing/compile_commands.json cpp/extracted/facing/facing.raw.rs
echo "done"