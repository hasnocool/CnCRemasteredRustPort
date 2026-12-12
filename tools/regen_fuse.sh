#!/usr/bin/env bash
# Re-translate cpp/extracted/fuse (`FuseClass`). Closure: fuse.cpp plus fuse.h,
# which reach the nine names the umbrella `function.h` used to supply through
# fusestub.h, and fusestub.cpp, which holds `Distance`'s body.
#
# `tools/prepare_fuse.py` runs first and asserts the extraction is still prepared:
# `function.h` routed at the stub, every closure name still reached (`ICON_LEPTON_W`
# in the source, because a macro never survives preprocessing), and the module's
# own members present.
#
# `tools/patch_fuse_output.py` is the second post-step. It asserts the coordinate
# union's `Coord` is a `u32` -- the Win32 width, without which every `Coord_X`
# read would land in the wrong half -- and spells the union read, the shim's stdio
# names, and the `free` the file layer's name release does.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_fuse.py" cpp/extracted/fuse
find "$root/cpp/extracted/fuse" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/fuse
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

files = ["fuse.cpp", "fusestub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f fuse.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o fuse.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/fuse/fuse.raw.rs /tmp/cnc_fuse.1.rs
python3 tools/patch_fuse_output.py /tmp/cnc_fuse.1.rs /tmp/cnc_fuse.2.rs
cp /tmp/cnc_fuse.2.rs rust/cnc_fuse/src/generated.rs
cp cpp/extracted/fuse/fuse.raw.rs rust/cnc_fuse/generated/fuse.raw.rs
rm -f cpp/extracted/fuse/compile_commands.json cpp/extracted/fuse/fuse.raw.rs
echo "done"