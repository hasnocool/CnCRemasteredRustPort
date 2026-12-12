#!/usr/bin/env bash
# Re-translate cpp/extracted/cominit (the COM initialiser).
# Closure: cominit.cpp plus cominit.h, and `cominitstub.h` for the four SDK
# spellings the nine live lines reach -- `HRESULT`, `OleInitialize`,
# `OleUninitialize`, `NULL`. The win32shim carries none of them (measured), and
# the measurement protocol stubs `<objbase.h>`; the stub is spelled from what the
# shipped headers put there (`winerror.h`'s `typedef long HRESULT;` and
# `ole2.h`'s two declarations, which `objbase.h` includes).
#
# `tools/prepare_cominit.py` runs first and asserts the extraction is still
# prepared: `<objbase.h>` routed at the stub, the stub carrying exactly the
# closure, both members and the file-scope instance present, and the extraction
# compiling with 0 errors under the shipped preprocessor definitions.
#
# `tools/patch_cominit_output.py` is the second post-step, and its assertions are
# the unit's shape: the constructor (which calls `OleInitialize(NULL)` and
# ignores its `HRESULT`), the destructor (which calls `OleUninitialize()`), the
# `HRESULT` narrowed to the shipped 32-bit `long`, and the file-scope instance
# published so the harness can construct it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cominit.py" cpp/extracted/cominit
find "$root/cpp/extracted/cominit" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/cominit
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/cominit", "file": "cominit.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","cominit.cpp","-o","cominit.o"]}]
JSON2
rm -f cominit.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cominit.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cominit/cominit.raw.rs /tmp/cnc_cominit.1.rs
python3 tools/patch_cominit_output.py /tmp/cnc_cominit.1.rs /tmp/cnc_cominit.2.rs
cp /tmp/cnc_cominit.2.rs rust/cnc_cominit/src/generated.rs
cp cpp/extracted/cominit/cominit.raw.rs rust/cnc_cominit/generated/cominit.raw.rs
rm -f cpp/extracted/cominit/compile_commands.json cpp/extracted/cominit/cominit.raw.rs
echo "done"
