#!/usr/bin/env bash
# Re-translate cpp/extracted/aadata (REDALERT/AADATA.CPP, AircraftTypeClass).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_aadata.py" cpp/extracted/aadata
find "$root/cpp/extracted/aadata" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/aadata
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/aadata", "file": "aadata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-DNDEBUG","-I.","-c","aadata.cpp","-o","aadata.o"]}, {"directory": "$root/cpp/extracted/aadata", "file": "aadatasub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-DNDEBUG","-I.","-c","aadatasub.cpp","-o","aadatasub.o"]}]
JSON2
rm -f aadata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o aadata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/aadata/aadata.raw.rs /tmp/cnc_aadata.1.rs --hierarchy cpp/extracted/aadata/hierarchy.json
python3 tools/patch_aadata_output.py /tmp/cnc_aadata.1.rs /tmp/cnc_aadata.2.rs
mkdir -p rust/cnc_aadata/src rust/cnc_aadata/generated
cp /tmp/cnc_aadata.2.rs rust/cnc_aadata/src/generated.rs
cp cpp/extracted/aadata/aadata.raw.rs rust/cnc_aadata/generated/adata.raw.rs
rm -f cpp/extracted/aadata/compile_commands.json cpp/extracted/aadata/aadata.raw.rs cpp/extracted/aadata/aadata.o cpp/extracted/aadata/aadatasub.o
echo "done"
