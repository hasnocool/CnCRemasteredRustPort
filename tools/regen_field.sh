#!/usr/bin/env bash
# Re-translate cpp/extracted/field (`FieldClass`). Closure: field.cpp alone.
#
# The whole module is one class: a typed field on the network packet wire, with
# the host/network byte-order conversion the packet format is serialised with.
# `tools/prepare_field.py` routes that byte-order dependency at <arpa/inet.h>,
# because the closure needs the convention (`htons`/`htonl`/`ntohs`/`ntohl`)
# and not the sockets API that <winsock.h> is the shim's line in the sand for.
#
# Two post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py  -- generic cpp2rust fixes
#   2. patch_field_output.py  -- the two closures the raw output leaves
#                               ambiguous: the flattened `Next` pointer that
#                               the friend class owns, and the fused
#                               construct/`Host_To_Net` spellings
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/field
python3 "$root/tools/prepare_field.py" .
python3 - <<'PY'
import json, os
json.dump(
    [{"directory": os.getcwd(), "file": "field.cpp",
      "arguments": ["clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
                    "-DTRUE_FALSE_DEFINED", "-I.",
                    "-isystem", "/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/win32shim",
                    "-c", "field.cpp", "-o", "field.o"]}],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f field.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o field.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/field/field.raw.rs /tmp/cnc_field.1.rs
python3 tools/patch_field_output.py /tmp/cnc_field.1.rs /tmp/cnc_field.2.rs
cp /tmp/cnc_field.2.rs rust/cnc_field/src/generated.rs
cp cpp/extracted/field/field.raw.rs rust/cnc_field/generated/field.raw.rs
rm -f cpp/extracted/field/compile_commands.json cpp/extracted/field/field.raw.rs
echo "done"