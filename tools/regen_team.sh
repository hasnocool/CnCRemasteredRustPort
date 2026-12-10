#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_team.py" cpp/extracted/team
cd cpp/extracted/team
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/team", "file": "team.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","team.cpp","-o","team.o"]}]
JSON2
rm -f team.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o team.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/team/team.raw.rs /tmp/cnc_team.1.rs
python3 tools/patch_team_output.py /tmp/cnc_team.1.rs /tmp/cnc_team.2.rs
mkdir -p rust/cnc_team/src rust/cnc_team/generated
cp /tmp/cnc_team.2.rs rust/cnc_team/src/generated.rs
cp cpp/extracted/team/team.raw.rs rust/cnc_team/generated/team.raw.rs
rm -f cpp/extracted/team/compile_commands.json cpp/extracted/team/team.raw.rs cpp/extracted/team/team.o
echo "done"
