#!/usr/bin/env bash
# Re-translate cpp/extracted/utracker_td (`UnitTrackerClass`, Tiberian Dawn).
# Closure: utracker.cpp and its utracker.h over utrackerstub.h -- the C library
# `memset` and the Win32 byte-order helpers (`htonl`/`ntohl`, routed to
# `<arpa/inet.h>`). There is no stub TU; the closure is the system's.
#
# `tools/prepare_utracker_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `long` pinned to `int32_t`, the
# extraction compiles to 0 errors under the compile_commands flags, and the
# stub carries exactly the closure.
#
# `tools/patch_utracker_td_output.py` is the second post-step and asserts the
# shape and the pinned widths, restoring the shipped destructor and the private
# format flag the differential reads.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_utracker_td.py" cpp/extracted/utracker_td

cd cpp/extracted/utracker_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/utracker_td", "file": "utracker.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","utracker.cpp","-o","utracker.o"]}]
JSON2
rm -f utracker.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o utracker.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/utracker_td/utracker.raw.rs /tmp/cnc_utracker_td.1.rs
python3 tools/patch_utracker_td_output.py /tmp/cnc_utracker_td.1.rs /tmp/cnc_utracker_td.2.rs
cp /tmp/cnc_utracker_td.2.rs rust/cnc_utracker_td/src/generated.rs
cp cpp/extracted/utracker_td/utracker.raw.rs rust/cnc_utracker_td/generated/utracker.raw.rs
rm -f cpp/extracted/utracker_td/compile_commands.json cpp/extracted/utracker_td/utracker.raw.rs cpp/extracted/utracker_td/utracker.o
echo "done"
