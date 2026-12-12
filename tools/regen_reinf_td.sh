#!/usr/bin/env bash
# Re-translate cpp/extracted/reinf_td (Red Alert reinforcements).
# Closure: reinf.cpp and reinfstub.h -- the flattened object/team/map closure
# plus recorder hooks. `reinfstub.cpp` is the harness's second TU.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_reinf_td.py" cpp/extracted/reinf_td
find "$root/cpp/extracted/reinf_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/reinf_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/reinf_td", "file": "reinf.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","reinf.cpp","-o","reinf.o"]}]
JSON2
rm -f reinf.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o reinf.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/reinf_td/reinf.raw.rs /tmp/cnc_reinf_td.1.rs
python3 tools/patch_reinf_td_output.py /tmp/cnc_reinf_td.1.rs /tmp/cnc_reinf_td.2.rs
mkdir -p rust/cnc_reinf_td/generated rust/cnc_reinf_td/src
cp /tmp/cnc_reinf_td.2.rs rust/cnc_reinf_td/src/generated.rs
cp cpp/extracted/reinf_td/reinf.raw.rs rust/cnc_reinf_td/generated/reinf.raw.rs
rm -f cpp/extracted/reinf_td/compile_commands.json cpp/extracted/reinf_td/reinf.raw.rs cpp/extracted/reinf_td/reinf.o
echo "done"
