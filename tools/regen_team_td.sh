#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_team_td.py" cpp/extracted/team_td
find "$root/cpp/extracted/team_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/team_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/team_td", "file": "team_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","team_td.cpp","-o","team_td.o"]}]
JSON2
rm -f team_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o team_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/team_td/team_td.raw.rs /tmp/cnc_team_td.1.rs --bitfields cpp/extracted/team_td/bitfields.json
python3 tools/patch_team_td_output.py /tmp/cnc_team_td.1.rs /tmp/cnc_team_td.2.rs
mkdir -p rust/cnc_team_td/src rust/cnc_team_td/generated
cp /tmp/cnc_team_td.2.rs rust/cnc_team_td/src/generated.rs
cp cpp/extracted/team_td/team_td.raw.rs rust/cnc_team_td/generated/team_td.raw.rs
rm -f cpp/extracted/team_td/compile_commands.json cpp/extracted/team_td/team_td.raw.rs cpp/extracted/team_td/team_td.o
echo "done"
