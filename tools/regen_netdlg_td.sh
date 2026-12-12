#!/usr/bin/env bash
# Re-translate cpp/extracted/netdlg_td (TIBERIANDAWN/NETDLG.CPP, live:
# 2733 own live lines under the shipped defines).
#
# Closure: `netdlgstub_td.cpp` (flattened gadget hierarchy over a
# scripted Input queue, IPX/TCPIP/DDE recorders over scripted
# global-packet queues, the multiplayer globals, MessageListClass,
# the window layer) and `netdlg_td.cpp` (the shipped bodies), in
# that order so the post-step's numeric suffixes are stable.
#
# `tools/prepare_netdlg_td.py` runs first and asserts the extraction
# is still prepared: the umbrellas routed, the extraction verbatim
# apart from routing, every live function present, and 0 compile
# errors in both TUs under the shipped defines.
#
# `tools/patch_netdlg_td_output.py` is the post-step: RedrawType
# dedup across the four dialogs, gadget base flattening with the
# base constructors restored, flattened base casts, CrtArg::Str
# routing for the sprintf pointer arguments, and the snprintf
# reroute onto the crate helper.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_netdlg_td.py" cpp/extracted/netdlg_td
find "$root/cpp/extracted/netdlg_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/netdlg_td
python3 - <<'PY'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["netdlgstub_td.cpp", "netdlg_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f netdlg_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o netdlg_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/netdlg_td/netdlg_td.raw.rs ${TMPDIR:-/tmp}/cnc_netdlg_td.1.rs --hierarchy cpp/extracted/netdlg_td/hierarchy.json
python3 tools/patch_netdlg_td_output.py ${TMPDIR:-/tmp}/cnc_netdlg_td.1.rs ${TMPDIR:-/tmp}/cnc_netdlg_td.2.rs
mkdir -p rust/cnc_netdlg_td/generated
cp ${TMPDIR:-/tmp}/cnc_netdlg_td.2.rs rust/cnc_netdlg_td/src/generated.rs
cp cpp/extracted/netdlg_td/netdlg_td.raw.rs rust/cnc_netdlg_td/generated/netdlg_td.raw.rs
rm -f cpp/extracted/netdlg_td/compile_commands.json cpp/extracted/netdlg_td/netdlg_td.raw.rs cpp/extracted/netdlg_td/netdlgstub_td.o cpp/extracted/netdlg_td/netdlg_td.o
echo "done"
