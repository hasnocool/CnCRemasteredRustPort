#!/usr/bin/env bash
# Re-translate cpp/extracted/dllinterface (REDALERT/DLLInterface.cpp,
# live: 5264 own live lines under the shipped defines).
#
# Closure: `dllinterfacestub.cpp` (flattened game-core recorders, the
# globals/free-function definitions) and `dllinterface.cpp` (the
# shipped bodies), in that order so the post-step's numeric suffixes
# are stable.
#
# `tools/prepare_dllinterface.py` runs first and asserts the extraction
# is still prepared: the umbrellas routed, the extraction verbatim
# apart from routing + the two documented respells, every live entry
# point present, and 0 compile errors in both TUs under the shipped
# defines.
#
# `tools/patch_dllinterface_output.py` is the post-step: trailing-comma
# fixes, missing virtual-method injections, the
# std::set/chrono wrapper types, the std::string lowering fixes, the
# derived-to-base pointer casts, and the strcat/snprintf/srand/rand/
# malloc reroutes onto the crate helpers in lib.rs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_dllinterface.py" cpp/extracted/dllinterface
find "$root/cpp/extracted/dllinterface" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/dllinterface
python3 - <<'PY'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["dllinterfacestub.cpp", "dllinterface.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f dllinterface.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dllinterface.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dllinterface/dllinterface.raw.rs ${TMPDIR:-/tmp}/cnc_dllinterface.1.rs --hierarchy cpp/extracted/dllinterface/hierarchy.json
python3 tools/patch_dllinterface_output.py ${TMPDIR:-/tmp}/cnc_dllinterface.1.rs ${TMPDIR:-/tmp}/cnc_dllinterface.2.rs
mkdir -p rust/cnc_dllinterface/generated
cp ${TMPDIR:-/tmp}/cnc_dllinterface.2.rs rust/cnc_dllinterface/src/generated.rs
cp cpp/extracted/dllinterface/dllinterface.raw.rs rust/cnc_dllinterface/generated/dllinterface.raw.rs
rm -f cpp/extracted/dllinterface/compile_commands.json cpp/extracted/dllinterface/dllinterface.raw.rs cpp/extracted/dllinterface/dllinterfacestub.o cpp/extracted/dllinterface/dllinterface.o
echo "done"
