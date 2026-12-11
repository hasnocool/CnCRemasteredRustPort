#!/usr/bin/env bash
# Re-translate cpp/extracted/nullconn_td (Tiberian Dawn's NULLCONN.CPP).
#
# NULLCONN.CPP wraps the entire NullModemConnClass implementation in
# `#if (0)` (line 46 through line 267), so the measured live unit is
# 0 own live lines with an empty class set: no function, no global,
# no type. The translation is only the init marker.
#
# tools/prepare_nullconn_td.py runs first and asserts the extraction
# is still prepared: the header routed at nullconnstub.h, the single
# `#if (0)` guard, the empty closure, and 0 compile errors.
#
# tools/patch_nullconn_td_output.py is the post-step, asserting that
# the translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_nullconn_td.py" cpp/extracted/nullconn_td
cd cpp/extracted/nullconn_td
printf '%s\n' "[{\"directory\": \"$root/cpp/extracted/nullconn_td\", \"file\": \"nullconn.cpp\", \"arguments\": [\"clang\",\"-x\",\"c++\",\"-std=gnu++14\",\"-fms-extensions\",\"-w\",\"-DTRUE_FALSE_DEFINED\",\"-I.\",\"-c\",\"nullconn.cpp\",\"-o\",\"nullconn.o\"]}]" > compile_commands.json
rm -f nullconn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o nullconn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/nullconn_td/nullconn.raw.rs /tmp/cnc_nullconn_td.1.rs
python3 tools/patch_nullconn_td_output.py /tmp/cnc_nullconn_td.1.rs /tmp/cnc_nullconn_td.2.rs
mkdir -p rust/cnc_nullconn_td/src rust/cnc_nullconn_td/generated
cp /tmp/cnc_nullconn_td.2.rs rust/cnc_nullconn_td/src/generated.rs
cp cpp/extracted/nullconn_td/nullconn.raw.rs rust/cnc_nullconn_td/generated/nullconn.raw.rs
rm -f cpp/extracted/nullconn_td/compile_commands.json cpp/extracted/nullconn_td/nullconn.raw.rs cpp/extracted/nullconn_td/nullconn.o
echo "done"
