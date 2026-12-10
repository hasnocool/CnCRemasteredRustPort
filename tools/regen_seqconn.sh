#!/usr/bin/env bash
# Re-translate cpp/extracted/seqconn (the Red Alert SequencedConnClass).
#
# `SEQCONN.CPP` is compiled out in the shipped build (`#if (0)//PG` wraps
# the whole file; 0 own live lines). The pre-pass resurrects the body
# verbatim against stub `ConnectionClass` / `CommQueueClass` classes
# carrying the shipped bodies (`seqconnstub.h`), with `Time`/`Send` as
# harness inputs (`seqconnstub.cpp`).
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_seqconn.py" cpp/extracted/seqconn

cd cpp/extracted/seqconn
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/seqconn", "file": "seqconn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","seqconn.cpp","-o","seqconn.o"]}]
JSON2
rm -f seqconn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o seqconn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/seqconn/seqconn.raw.rs /tmp/cnc_seqconn.1.rs
python3 tools/patch_seqconn_output.py /tmp/cnc_seqconn.1.rs /tmp/cnc_seqconn.2.rs
mkdir -p rust/cnc_seqconn/generated
cp /tmp/cnc_seqconn.2.rs rust/cnc_seqconn/src/generated.rs
cp cpp/extracted/seqconn/seqconn.raw.rs rust/cnc_seqconn/generated/seqconn.raw.rs
rm -f cpp/extracted/seqconn/compile_commands.json cpp/extracted/seqconn/seqconn.raw.rs cpp/extracted/seqconn/seqconn.o
echo "done"
