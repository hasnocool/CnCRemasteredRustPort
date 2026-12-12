#!/usr/bin/env bash
# Re-translate cpp/extracted/smudge_td (`SmudgeClass`, Tiberian Dawn).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_smudge_td.py" cpp/extracted/smudge_td
find "$root/cpp/extracted/smudge_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/smudge_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/smudge_td", "file": "smudge.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","smudge.cpp","-o","smudge.o"]},
 {"directory": "$root/cpp/extracted/smudge_td", "file": "smudgestub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","smudgestub.cpp","-o","smudgestub.o"]}]
JSON
rm -f smudge.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o smudge.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/smudge_td/smudge.raw.rs /tmp/cnc_smudge_td.1.rs --hierarchy cpp/extracted/smudge_td/hierarchy.json
python3 tools/patch_smudge_td_output.py /tmp/cnc_smudge_td.1.rs /tmp/cnc_smudge_td.2.rs
cp /tmp/cnc_smudge_td.2.rs rust/cnc_smudge_td/src/generated.rs
cp cpp/extracted/smudge_td/smudge.raw.rs rust/cnc_smudge_td/generated/smudge_td.raw.rs
rm -f cpp/extracted/smudge_td/compile_commands.json cpp/extracted/smudge_td/smudge.raw.rs cpp/extracted/smudge_td/smudge.o cpp/extracted/smudge_td/smudgestub.o
echo "done"
