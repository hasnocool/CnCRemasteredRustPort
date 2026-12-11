#!/usr/bin/env bash
# Re-translate cpp/extracted/comqueue_td (Tiberian Dawn's comm queue unit).
#
# COMQUEUE.CPP is wrapped whole in `#if (0)` (line 52 to the closing
# `#endif` at line 1009), so the measured live unit is 0 own live lines
# with an empty class set: no function, no global, no type. COMQUEUE.H
# is live declarations only (`SendQueueType`, `ReceiveQueueType`,
# `CommQueueClass`), with no definitions, so it adds no live code to
# the .CPP unit. The translation is only the init marker.
#
# tools/prepare_comqueue_td.py runs first and asserts the extraction is still
# prepared: the header routed at comqueuestub.h, the single `#if (0)` guard
# in comqueue.cpp, the live header declarations, the empty closure, and
# 0 compile errors.
#
# tools/patch_comqueue_td_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_comqueue_td.py" cpp/extracted/comqueue_td

cd cpp/extracted/comqueue_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/comqueue_td", "file": "comqueue.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","comqueue.cpp","-o","comqueue.o"]}]
JSON2
rm -f comqueue.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o comqueue.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/comqueue_td/comqueue.raw.rs /tmp/cnc_comqueue_td.1.rs
python3 tools/patch_comqueue_td_output.py /tmp/cnc_comqueue_td.1.rs /tmp/cnc_comqueue_td.2.rs
cp /tmp/cnc_comqueue_td.2.rs rust/cnc_comqueue_td/src/generated.rs
mkdir -p rust/cnc_comqueue_td/generated
cp cpp/extracted/comqueue_td/comqueue.raw.rs rust/cnc_comqueue_td/generated/comqueue.raw.rs
rm -f cpp/extracted/comqueue_td/compile_commands.json cpp/extracted/comqueue_td/comqueue.raw.rs cpp/extracted/comqueue_td/comqueue.o
echo "done"
