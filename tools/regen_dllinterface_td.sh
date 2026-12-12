#!/usr/bin/env bash
# Re-translate cpp/extracted/dllinterface_td (TIBERIANDAWN/DLLInterface.cpp,
# live: 4543 own live lines under the shipped defines).
#
# Closure: `dllinterfacestub_td.cpp` (flattened game-core recorders, the
# globals/free-function definitions) and `dllinterface_td.cpp` (the
# shipped bodies), in that order so the post-step's numeric suffixes
# are stable.
#
# `tools/prepare_dllinterface_td.py` runs first and asserts the extraction
# is still prepared: the umbrellas routed, the extraction verbatim
# apart from routing + the one documented respell, every live entry
# point present, and 0 compile errors in both TUs under the shipped
# defines.
#
# `tools/patch_dllinterface_td_output.py` is the post-step: trailing-comma
# fixes, missing virtual-method injections, the
# derived-to-base pointer casts, the pack(1) wire-struct pinning, and
# the strcat/snprintf/srand/rand/malloc/calloc reroutes onto the crate
# helpers in lib.rs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_dllinterface_td.py" cpp/extracted/dllinterface_td
find "$root/cpp/extracted/dllinterface_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/dllinterface_td
python3 - <<'PY'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["dllinterfacestub_td.cpp", "dllinterface_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f dllinterface_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dllinterface_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dllinterface_td/dllinterface_td.raw.rs ${TMPDIR:-/tmp}/cnc_dllinterface_td.1.rs --hierarchy cpp/extracted/dllinterface_td/hierarchy.json
python3 tools/patch_dllinterface_td_output.py ${TMPDIR:-/tmp}/cnc_dllinterface_td.1.rs ${TMPDIR:-/tmp}/cnc_dllinterface_td.2.rs
mkdir -p rust/cnc_dllinterface_td/generated
cp ${TMPDIR:-/tmp}/cnc_dllinterface_td.2.rs rust/cnc_dllinterface_td/src/generated.rs
cp cpp/extracted/dllinterface_td/dllinterface_td.raw.rs rust/cnc_dllinterface_td/generated/dllinterface_td.raw.rs
rm -f cpp/extracted/dllinterface_td/compile_commands.json cpp/extracted/dllinterface_td/dllinterface_td.raw.rs cpp/extracted/dllinterface_td/dllinterfacestub_td.o cpp/extracted/dllinterface_td/dllinterface_td.o
echo "done"
