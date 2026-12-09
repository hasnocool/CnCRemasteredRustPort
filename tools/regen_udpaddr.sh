#!/usr/bin/env bash
# Re-translate cpp/extracted/udpaddr (REDALERT/UDPADDR.CPP).
#
# Measured: 4 own live lines, class set []. The live unit is a single function
# whose body is `return false;`; the address-list dialog below it is inside
# `#if (0)//PG` and is compiled out. The measured closure is empty, so the
# extraction carries only `udpaddr.h`/`udpaddrstub.h`; `WSPUDP.h` is dropped
# because its only use is in the dead branch.
#
# `tools/prepare_udpaddr.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at `udpaddr.h`, the dead dialog preserved, the
# live body exactly `return false;`, the empty stub, and 0 compile errors.
#
# `tools/patch_udpaddr_output.py` is the post-step. It asserts the translated
# function and its `false` answer before publishing; there is nothing else to
# rewrite.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_udpaddr.py" cpp/extracted/udpaddr

cd cpp/extracted/udpaddr
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/udpaddr", "file": "udpaddr.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","udpaddr.cpp","-o","udpaddr.o"]}]
JSON2
rm -f udpaddr.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o udpaddr.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/udpaddr/udpaddr.raw.rs /tmp/cnc_udpaddr.1.rs
python3 tools/patch_udpaddr_output.py /tmp/cnc_udpaddr.1.rs /tmp/cnc_udpaddr.2.rs
cp /tmp/cnc_udpaddr.2.rs rust/cnc_udpaddr/src/generated.rs
cp cpp/extracted/udpaddr/udpaddr.raw.rs rust/cnc_udpaddr/generated/udpaddr.raw.rs
rm -f cpp/extracted/udpaddr/compile_commands.json cpp/extracted/udpaddr/udpaddr.raw.rs cpp/extracted/udpaddr/udpaddr.o
echo "done"
