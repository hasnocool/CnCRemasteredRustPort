#!/usr/bin/env bash
# Re-translate cpp/extracted/wspudp (the UDP packet transport).
#
# `REDALERT/WSPUDP.CPP` is one class over `WinsockInterfaceClass` with two
# `DynamicVectorClass` members, so two things are solved here.
#
#   1. **The umbrella is routed at the module's own header.** Measured, the unit
#      reaches only the reached base members, the packet record, the four
#      `DynamicVectorClass` members, the Winsock calls, and four globals.
#      `cpp/extracted/wspudp/wspudpstub.h` carries exactly those;
#      `wspudpstub.cpp` is the second translation unit for the base behaviour,
#      and the Winsock calls reach the one Rust stub both language sides use.
#   2. **The class is translated de-virtualized.** cpp2rust has no template or
#      virtual support, so `wspudp_translate.cpp` is one concrete class with the
#      reached base fields flattened in and the shipped bodies verbatim.
#
# `tools/prepare_wspudp.py` runs first and asserts the extraction is still
# prepared: umbrella gone, closure exact, shipped bodies present, and all three
# translation units compiling with the harness flags.
#
# `tools/patch_wspudp_output.py` is the post-step: it re-emits the stripped
# constructor/destructor and the five base members, unwraps the `LazyCell`
# extern globals, pins `long` to 32 bits, and appends the shared Winsock stub
# the harness and the unit tests drive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wspudp.py" cpp/extracted/wspudp
find "$root/cpp/extracted/wspudp" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/wspudp
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/wspudp", "file": "wspudp_translate.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","wspudp_translate.cpp","-o","wspudp_translate.o"]}]
JSON
rm -f wspudp.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wspudp.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wspudp/wspudp.raw.rs /tmp/cnc_wspudp.1.rs
python3 tools/patch_wspudp_output.py /tmp/cnc_wspudp.1.rs /tmp/cnc_wspudp.2.rs
cp /tmp/cnc_wspudp.2.rs rust/cnc_wspudp/src/generated.rs
cp cpp/extracted/wspudp/wspudp.raw.rs rust/cnc_wspudp/generated/wspudp.raw.rs
rm -f cpp/extracted/wspudp/compile_commands.json cpp/extracted/wspudp/wspudp.raw.rs cpp/extracted/wspudp/wspudp_translate.o
echo "done"
