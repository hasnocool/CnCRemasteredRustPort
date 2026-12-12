#!/usr/bin/env bash
# Re-translate cpp/extracted/ipx95_td (the IPX-unavailable stub path). Closure:
# ipx95_td.cpp plus ipx95_td.h, which reach the two spellings the umbrella `function.h`
# used to supply through ipx95tdstub.h.
#
# `tools/prepare_ipx95_td.py` runs first and asserts the extraction is still prepared:
# `function.h` routed at the stub, both spellings still reached (`__stdcall` in the
# source, because a macro never survives preprocessing), and all fifteen functions
# still present -- the five `IPX_*` wrappers plus the ten `extern "C"` API stubs.
#
# `tools/patch_ipx95_td_output.py` is the second post-step, and its assertions are
# the whole of the unit's behaviour: all fifteen functions, and every shipped
# return value. This is the module whose behaviour *is* its constants.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ipx95_td.py" cpp/extracted/ipx95_td
find "$root/cpp/extracted/ipx95_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ipx95_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipx95_td", "file": "ipx95_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","ipx95_td.cpp","-o","ipx95_td.o"]}]
JSON2
rm -f ipx95_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipx95_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipx95_td/ipx95_td.raw.rs /tmp/cnc_ipx95_td.1.rs
python3 tools/patch_ipx95_td_output.py /tmp/cnc_ipx95_td.1.rs /tmp/cnc_ipx95_td.2.rs
mkdir -p rust/cnc_ipx95_td/generated
cp /tmp/cnc_ipx95_td.2.rs rust/cnc_ipx95_td/src/generated.rs
cp cpp/extracted/ipx95_td/ipx95_td.raw.rs rust/cnc_ipx95_td/generated/ipx95_td.raw.rs
rm -f cpp/extracted/ipx95_td/compile_commands.json cpp/extracted/ipx95_td/ipx95_td.raw.rs
echo "done"