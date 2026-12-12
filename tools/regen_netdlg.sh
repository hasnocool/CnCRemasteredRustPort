#!/usr/bin/env bash
# Re-translate cpp/extracted/netdlg (the six //PG stubs).
# Closure: netdlg.cpp plus netdlg.h, which reach the two pointer-only types
# the umbrella `function.h` used to supply through netdlgstub.h. Measured:
# 6 own live lines; the rest of the shipped file is `#if (0) //PG` to EOF
# and stays compiled out (kept verbatim in the extraction, never translated).
#
# `tools/prepare_netdlg.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub headers, both closure type
# names and all six live functions still reached in the preprocessed output.
#
# `tools/patch_netdlg_output.py` is the second post-step, and its assertions
# are the unit's whole behaviour: Destroy_Connection empty, the other five
# exactly `return false;`, both opaque types present.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_netdlg.py" cpp/extracted/netdlg
find "$root/cpp/extracted/netdlg" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/netdlg
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/netdlg", "file": "netdlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","netdlg.cpp","-o","netdlg.o"]}]
JSON
rm -f netdlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o netdlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/netdlg/netdlg.raw.rs /tmp/cnc_netdlg.1.rs
python3 tools/patch_netdlg_output.py /tmp/cnc_netdlg.1.rs /tmp/cnc_netdlg.2.rs
mkdir -p rust/cnc_netdlg/generated
cp /tmp/cnc_netdlg.2.rs rust/cnc_netdlg/src/generated.rs
cp cpp/extracted/netdlg/netdlg.raw.rs rust/cnc_netdlg/generated/netdlg.raw.rs
rm -f cpp/extracted/netdlg/compile_commands.json cpp/extracted/netdlg/netdlg.raw.rs
echo "done"
