#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_buffer_w32_td.py" cpp/extracted/buffer_w32_td
find "$root/cpp/extracted/buffer_w32_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
# LONG (win32shim, LP64) -> cnc_long in definitions, matching pinned header decls
sed -i 's/\bLONG\b/cnc_long/g' "$root/cpp/extracted/buffer_w32_td/buffer.cpp"
cd cpp/extracted/buffer_w32_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/buffer_w32_td", "file": "buffer.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","buffer.cpp","-o","buffer.o"]}]
JSON2
rm -f buffer.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o buffer.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/buffer_w32_td/buffer.raw.rs /tmp/cnc_buffer_w32_td.1.rs
python3 tools/patch_buffer_w32_td_output.py /tmp/cnc_buffer_w32_td.1.rs /tmp/cnc_buffer_w32_td.2.rs
mkdir -p rust/cnc_buffer_w32_td/src rust/cnc_buffer_w32_td/generated
cp /tmp/cnc_buffer_w32_td.2.rs rust/cnc_buffer_w32_td/src/generated.rs
cp cpp/extracted/buffer_w32_td/buffer.raw.rs rust/cnc_buffer_w32_td/generated/buffer.raw.rs
rm -f cpp/extracted/buffer_w32_td/compile_commands.json cpp/extracted/buffer_w32_td/buffer.raw.rs cpp/extracted/buffer_w32_td/buffer.o
echo "done"
