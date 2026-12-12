#!/usr/bin/env bash
# Re-translate cpp/extracted/fuse_td (`FuseClass`, the Tiberian Dawn twin).
# Closure: fuse.cpp plus fuse.h, which reach the eight names the umbrella
# `function.h` used to supply through fusestub.h, and fusestub.cpp, which holds
# `Distance`'s body.
#
# `tools/prepare_fuse_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiling to 0 errors
# under these exact flags, every closure name still reached (`ICON_LEPTON_W` in
# the source, because a macro never survives preprocessing), the module's own
# members present, and the stub carrying exactly the closure -- no Red Alert
# leftovers.
#
# `tools/patch_fuse_td_output.py` is the second post-step. It asserts the shape
# and every shipped constant *value* before rewriting: COORDINATE's 32-bit width,
# `ICON_LEPTON_W`'s 256, the byte clamp, the sixteen-lepton threshold, the
# READ/WRITE/SEEK numbers and the serialised field widths. It then publishes the
# state, routes the file layer's stdio onto the shim, and routes `Distance` onto
# `cnc_coord`, which already owns that arithmetic.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_fuse_td.py" cpp/extracted/fuse_td
find "$root/cpp/extracted/fuse_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/fuse_td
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
python3 tools/normalize_cpp2rust.py cpp/extracted/fuse_td/fuse.raw.rs /tmp/cnc_fuse_td.1.rs
python3 tools/patch_fuse_td_output.py /tmp/cnc_fuse_td.1.rs /tmp/cnc_fuse_td.2.rs
cp /tmp/cnc_fuse_td.2.rs rust/cnc_fuse_td/src/generated.rs
cp cpp/extracted/fuse_td/fuse.raw.rs rust/cnc_fuse_td/generated/fuse.raw.rs
rm -f cpp/extracted/fuse_td/compile_commands.json cpp/extracted/fuse_td/fuse.raw.rs
echo "done"
