#!/usr/bin/env bash
# Re-translate cpp/extracted/ipx95_ra (the Red Alert copy of the
# IPX-unavailable stub path). Closure: ipx95.cpp plus ipx95.h, which reach the
# two spellings the umbrella `function.h` used to supply through ipx95stub.h.
#
# The shipped file's whole body sits inside `#ifdef WIN32`, and the shipped
# build defines the symbol on the command line (plan todo 1: WIN32 verdict), so
# the compile flags -- here and in prepare_ipx95_ra.py -- carry `-DWIN32`. Under
# the umbrella-stripped default flag set the unit measures 0 own live lines; it
# is 42 under the shipped flags.
#
# `tools/prepare_ipx95_ra.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the stub ahead of the header's dead
# `#if (0)` region, both spellings still reached (`__stdcall` in the source,
# because a macro never survives preprocessing), all seventeen functions still
# present, the WindowsNT global still defined, and the dead blocks' names still
# absent from the live output.
#
# `tools/patch_ipx95_ra_output.py` is the second post-step, and its assertions
# are the whole of the unit's behaviour: all seventeen functions with their
# arity and return spelling, every shipped return value, and WindowsNT = false.
# This is the module whose behaviour *is* its constants.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ipx95_ra.py" cpp/extracted/ipx95_ra
find "$root/cpp/extracted/ipx95_ra" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ipx95_ra
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipx95_ra", "file": "ipx95.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","ipx95.cpp","-o","ipx95.o"]}]
JSON2
rm -f ipx95_ra.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipx95_ra.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipx95_ra/ipx95_ra.raw.rs /tmp/cnc_ipx95_ra.1.rs
python3 tools/patch_ipx95_ra_output.py /tmp/cnc_ipx95_ra.1.rs /tmp/cnc_ipx95_ra.2.rs
cp /tmp/cnc_ipx95_ra.2.rs rust/cnc_ipx95_ra/src/generated.rs
cp cpp/extracted/ipx95_ra/ipx95_ra.raw.rs rust/cnc_ipx95_ra/generated/ipx95_ra.raw.rs
rm -f cpp/extracted/ipx95_ra/compile_commands.json cpp/extracted/ipx95_ra/ipx95_ra.raw.rs
echo "done"
