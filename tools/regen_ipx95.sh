#!/usr/bin/env bash
# Re-translate cpp/extracted/ipx95 (the IPX-unavailable stub path). Closure:
# ipx95.cpp plus ipx95.h, which reach the two spellings the umbrella `function.h`
# used to supply through ipx95stub.h.
#
# `tools/prepare_ipx95.py` runs first and asserts the extraction is still prepared:
# `function.h` routed at the stub, both spellings still reached (`__stdcall` in the
# source, because a macro never survives preprocessing), and all fifteen functions
# still present -- the five `IPX_*` wrappers plus the ten `extern "C"` API stubs.
#
# `tools/patch_ipx95_output.py` is the second post-step, and its assertions are
# the whole of the unit's behaviour: all fifteen functions, and every shipped
# return value. This is the module whose behaviour *is* its constants.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ipx95.py" cpp/extracted/ipx95
find "$root/cpp/extracted/ipx95" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ipx95
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipx95", "file": "ipx95.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","ipx95.cpp","-o","ipx95.o"]}]
JSON2
rm -f ipx95.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipx95.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipx95/ipx95.raw.rs /tmp/cnc_ipx95.1.rs
python3 tools/patch_ipx95_output.py /tmp/cnc_ipx95.1.rs /tmp/cnc_ipx95.2.rs
cp /tmp/cnc_ipx95.2.rs rust/cnc_ipx95/src/generated.rs
cp cpp/extracted/ipx95/ipx95.raw.rs rust/cnc_ipx95/generated/ipx95.raw.rs
rm -f cpp/extracted/ipx95/compile_commands.json cpp/extracted/ipx95/ipx95.raw.rs
echo "done"