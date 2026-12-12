#!/usr/bin/env bash
# Re-translate cpp/extracted/tcpip_td (`TcpipManagerClass` from TIBERIANDAWN/TCPIP.CPP).
#
# Closure: `tcpipstub.cpp` (the Winsock/Win32 recorders) and `tcpip.cpp`
# (the shipped bodies), in that order so the post-step's numeric
# suffixes are stable.
#
# `tools/prepare_tcpip_td.py` runs first and asserts the extraction is
# still prepared: the umbrella routed at the stub, every live member
# present, and 0 compile errors in both TUs under the shipped defines.
#
# `tools/patch_tcpip_td.py` is the post-step: it publishes the fields,
# pins the Winsock constants to their shipped values, and restores
# the constructor/destructor the normaliser drops.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_tcpip_td.py" cpp/extracted/tcpip_td
find "$root/cpp/extracted/tcpip_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/tcpip_td
python3 - <<'PY'
import json, os
root = os.getcwd()
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
        "-ftrivial-auto-var-init=zero",
        "-I.", "-isystem", os.path.join(root, "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["tcpipstub.cpp", "tcpip.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f tcpip.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tcpip.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tcpip_td/tcpip.raw.rs /tmp/cnc_tcpip_td.1.rs
python3 tools/patch_tcpip_td.py /tmp/cnc_tcpip_td.1.rs /tmp/cnc_tcpip_td.2.rs
mkdir -p rust/cnc_tcpip_td/generated
cp /tmp/cnc_tcpip_td.2.rs rust/cnc_tcpip_td/src/generated.rs
cp cpp/extracted/tcpip_td/tcpip.raw.rs rust/cnc_tcpip_td/generated/tcpip.raw.rs
rm -f cpp/extracted/tcpip_td/compile_commands.json cpp/extracted/tcpip_td/tcpip.raw.rs \
      cpp/extracted/tcpip_td/tcpipstub.o cpp/extracted/tcpip_td/tcpip.o
echo "done"
