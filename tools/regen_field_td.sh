#!/usr/bin/env bash
# Re-translate cpp/extracted/field_td (`FieldClass`, the Tiberian Dawn copy).
# Closure: field.cpp alone.
#
# `TIBERIANDAWN/FIELD.CPP` is one class: a typed field on the network packet
# wire, with the host/network byte-order conversion the packet format is
# serialised with. It is the live half of the pair the migration splits by
# game -- the RA copy of PACKET.CPP compiles itself out, this one is what
# `cnc_packet_td` consumes. `tools/prepare_field_td.py` asserts the TD
# provenance (the TD-only pragma, `FIELD_HEADER_SIZE`, the eight TYPE tags),
# routes the byte-order dependency at <arpa/inet.h>, and pins Win32 `long` to
# 32 bits (`FIELD.CPP:78-86` records `sizeof(data)` as the field's size).
#
# Two post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py       -- generic cpp2rust fixes
#   2. patch_field_td_output.py    -- the typed constructors over the numbered
#                                     overload set, the two conversions
#                                     published, and the leaked value block
#                                     given its destroy_shim
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/field_td
python3 "$root/tools/prepare_field_td.py" .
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
python3 tools/normalize_cpp2rust.py cpp/extracted/field_td/field.raw.rs /tmp/cnc_field_td.1.rs
python3 tools/patch_field_td_output.py /tmp/cnc_field_td.1.rs /tmp/cnc_field_td.2.rs
cp /tmp/cnc_field_td.2.rs rust/cnc_field_td/src/generated.rs
cp cpp/extracted/field_td/field.raw.rs rust/cnc_field_td/generated/field_td.raw.rs
rm -f cpp/extracted/field_td/compile_commands.json cpp/extracted/field_td/field.raw.rs cpp/extracted/field_td/field.o
echo "done"
