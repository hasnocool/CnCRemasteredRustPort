#!/usr/bin/env bash
# Re-translate cpp/extracted/packet_td (`PacketClass`, the COMMS wire packet).
#
# Closure: packet.cpp, packet.h, and the field closure they reach into
# (field.cpp/field.h -- the same extraction `cnc_field` carries, with the same
# byte-order routing and Win32 `long` pin applied).
#
# `tools/prepare_packet_td.py` runs first and asserts the extraction is still
# prepared: the byte-order dependency routed at `<arpa/inet.h>`, MSVC's `min`
# macro replaced, every `long` spelling pinned, and the field's member set
# published so the packet can reach the list it walks.
#
# Five post-steps, each asserted:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_packet_td_output.py       -- the closure-specific assembly: the
#                                      one-byte-aligned wire accesses and field
#                                      reads widened to `read_unaligned` /
#                                      `write_unaligned`, and the packet's
#                                      private state published for the wrapper
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_packet_td.py" cpp/extracted/packet_td

cd cpp/extracted/packet_td
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-isystem", os.path.join(root, "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["packet.cpp", "field.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f packet_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o packet_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/packet_td/packet_td.raw.rs /tmp/cnc_packet_td.1.rs
python3 tools/patch_packet_td_output.py /tmp/cnc_packet_td.1.rs /tmp/cnc_packet_td.2.rs
cp /tmp/cnc_packet_td.2.rs rust/cnc_packet_td/src/generated.rs
cp cpp/extracted/packet_td/packet_td.raw.rs rust/cnc_packet_td/generated/packet_td.raw.rs
rm -f cpp/extracted/packet_td/compile_commands.json cpp/extracted/packet_td/packet_td.raw.rs
echo "done"