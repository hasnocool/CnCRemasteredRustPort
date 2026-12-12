#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_score.py" cpp/extracted/score
find "$root/cpp/extracted/score" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/score
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/score", "file": "score.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","score.cpp","-o","score.o"]}]
JSON2
rm -f score.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o score.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/score/score.raw.rs ${TMPDIR:-/tmp}/cnc_score.1.rs
python3 tools/patch_score_output.py ${TMPDIR:-/tmp}/cnc_score.1.rs ${TMPDIR:-/tmp}/cnc_score.2.rs
mkdir -p rust/cnc_score/src rust/cnc_score/generated
cp ${TMPDIR:-/tmp}/cnc_score.2.rs rust/cnc_score/src/generated.rs
cp cpp/extracted/score/score.raw.rs rust/cnc_score/generated/score.raw.rs
rm -f cpp/extracted/score/compile_commands.json cpp/extracted/score/score.raw.rs cpp/extracted/score/score.o
echo "done"
