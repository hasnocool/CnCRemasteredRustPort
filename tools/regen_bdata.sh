#!/usr/bin/env bash
# Re-translate cpp/extracted/bdata (`BuildingTypeClass`, Red Alert).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
python3 tools/prepare_bdata.py cpp/extracted/bdata
find "$root/cpp/extracted/bdata" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cat > cpp/extracted/bdata/compile_commands.json <<JSON
[
  {"directory": "$root/cpp/extracted/bdata", "file": "$root/cpp/extracted/bdata/bdata.cpp", "command": "clang++ -x c++ -std=gnu++14 -fms-extensions -DTRUE_FALSE_DEFINED -DNDEBUG -I. -c bdata.cpp -o bdata.o"},
  {"directory": "$root/cpp/extracted/bdata", "file": "$root/cpp/extracted/bdata/bdatastub.cpp", "command": "clang++ -x c++ -std=gnu++14 -fms-extensions -DTRUE_FALSE_DEFINED -DNDEBUG -I. -c bdatastub.cpp -o bdatastub.o"}
]
JSON
( cd cpp/extracted/bdata && "$cpp2rust" --model=unsafe --dir=. -o bdata.raw.rs )
python3 tools/normalize_cpp2rust.py cpp/extracted/bdata/bdata.raw.rs /tmp/cnc_bdata.1.rs
python3 tools/patch_bdata_output.py /tmp/cnc_bdata.1.rs /tmp/cnc_bdata.2.rs
mkdir -p rust/cnc_bdata/src rust/cnc_bdata/generated
cp /tmp/cnc_bdata.2.rs rust/cnc_bdata/src/generated.rs
cp cpp/extracted/bdata/bdata.raw.rs rust/cnc_bdata/generated/bdata.raw.rs
rm -f cpp/extracted/bdata/compile_commands.json cpp/extracted/bdata/bdata.raw.rs cpp/extracted/bdata/bdata.o cpp/extracted/bdata/bdatastub.o
echo "done"
