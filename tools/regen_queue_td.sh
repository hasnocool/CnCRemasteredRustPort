#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_queue_td.py" cpp/extracted/queue_td
find "$root/cpp/extracted/queue_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/queue_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/queue_td", "file": "queue.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","queue.cpp","-o","queue.o"]}]
JSON2
rm -f queue.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o queue.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/queue_td/queue.raw.rs /tmp/cnc_queue_td.1.rs --hierarchy cpp/extracted/queue_td/hierarchy.json --bitfields cpp/extracted/queue_td/bitfields.json
python3 tools/patch_queue_td_output.py /tmp/cnc_queue_td.1.rs /tmp/cnc_queue_td.2.rs
mkdir -p rust/cnc_queue_td/src rust/cnc_queue_td/generated
cp /tmp/cnc_queue_td.2.rs rust/cnc_queue_td/src/generated.rs
cp cpp/extracted/queue_td/queue.raw.rs rust/cnc_queue_td/generated/queue.raw.rs
rm -f cpp/extracted/queue_td/compile_commands.json cpp/extracted/queue_td/queue.raw.rs cpp/extracted/queue_td/queue.o
echo "done"
