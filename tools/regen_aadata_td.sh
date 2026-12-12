#!/usr/bin/env bash
# Re-translate cpp/extracted/aadata_td (TIBERIANDAWN/AADATA.CPP, AircraftTypeClass).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_aadata_td.py" cpp/extracted/aadata_td
find "$root/cpp/extracted/aadata_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/aadata_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/aadata_td", "file": "aadata_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","aadata_td.cpp","-o","aadata_td.o"]}]
JSON2
rm -f aadata_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o aadata_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/aadata_td/aadata_td.raw.rs /tmp/cnc_aadata_td.1.rs --hierarchy cpp/extracted/aadata_td/hierarchy.json
python3 tools/patch_aadata_td_output.py /tmp/cnc_aadata_td.1.rs /tmp/cnc_aadata_td.2.rs
mkdir -p rust/cnc_aadata_td/src rust/cnc_aadata_td/generated
cp /tmp/cnc_aadata_td.2.rs rust/cnc_aadata_td/src/generated.rs
cp cpp/extracted/aadata_td/aadata_td.raw.rs rust/cnc_aadata_td/generated/aadata_td.raw.rs
rm -f cpp/extracted/aadata_td/compile_commands.json cpp/extracted/aadata_td/aadata_td.raw.rs cpp/extracted/aadata_td/aadata_td.o
echo "done"
