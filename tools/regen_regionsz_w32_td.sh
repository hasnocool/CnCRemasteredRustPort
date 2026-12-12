#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_regionsz_w32_td.py" cpp/extracted/regionsz_w32_td
find "$root/cpp/extracted/regionsz_w32_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/regionsz_w32_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/regionsz_w32_td", "file": "regionsz.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","regionsz.cpp","-o","regionsz.o"]}]
JSON2
rm -f regionsz.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o regionsz.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/regionsz_w32_td/regionsz.raw.rs /tmp/cnc_regionsz_w32_td.1.rs
python3 tools/patch_regionsz_w32_td_output.py /tmp/cnc_regionsz_w32_td.1.rs /tmp/cnc_regionsz_w32_td.2.rs
mkdir -p rust/cnc_regionsz_w32_td/src rust/cnc_regionsz_w32_td/generated
cp /tmp/cnc_regionsz_w32_td.2.rs rust/cnc_regionsz_w32_td/src/generated.rs
cp cpp/extracted/regionsz_w32_td/regionsz.raw.rs rust/cnc_regionsz_w32_td/generated/regionsz.raw.rs
rm -f cpp/extracted/regionsz_w32_td/compile_commands.json cpp/extracted/regionsz_w32_td/regionsz.raw.rs cpp/extracted/regionsz_w32_td/regionsz.o
echo "done"
