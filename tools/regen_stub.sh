#!/usr/bin/env bash
# Re-translate cpp/extracted/stub (`REDALERT/STUB.CPP`).
#
# The shipped placeholder program: two C-library includes and one
# `printf("Run C&C.COM.\n")`. Measured: 4 own live lines, zero `*Class` names,
# no header closure.
#
# `tools/prepare_stub.py` runs first and rewrites the shipped `void main(void)`
# to the `int main(void)` Clang requires, then asserts the body is still the one
# printf and the extraction compiles at 0 errors.
#
# `tools/patch_stub_output.py` is the second post-step: it drops the translator's
# runtime `main` wrapper, exposes the body as `stub_main`, and lowers the printf
# to the crate's `cnc_printf`.
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_stub.py" cpp/extracted/stub

cd cpp/extracted/stub
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/stub", "file": "stub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","stub.cpp","-o","stub.o"]}]
JSON
rm -f stub.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o stub.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/stub/stub.raw.rs /tmp/cnc_stub.1.rs
python3 tools/patch_stub_output.py /tmp/cnc_stub.1.rs /tmp/cnc_stub.2.rs
mkdir -p rust/cnc_stub/generated
cp /tmp/cnc_stub.2.rs rust/cnc_stub/src/generated.rs
cp cpp/extracted/stub/stub.raw.rs rust/cnc_stub/generated/stub.raw.rs
rm -f cpp/extracted/stub/compile_commands.json cpp/extracted/stub/stub.raw.rs cpp/extracted/stub/stub.o
echo "done"
