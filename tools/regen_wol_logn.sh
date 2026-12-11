#!/usr/bin/env bash
# Re-translate cpp/extracted/wol_logn (Red Alert's WOL login unit).
#
# WOL_LOGN.CPP is wrapped whole in `#ifdef WOLAPI_INTEGRATION`
# (WOL_LOGN.CPP:16-662), a macro neither define set defines, so the
# measured live unit is 0 own live lines with an empty class set:
# no function, no global, no type. The translation is only the init marker.
#
# tools/prepare_wol_logn.py runs first and asserts the extraction is still
# prepared: the single WOLAPI_INTEGRATION guard, the empty closure, and
# 0 compile errors.
#
# tools/patch_wol_logn_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wol_logn.py" cpp/extracted/wol_logn

cd cpp/extracted/wol_logn
printf '%s\n' "[{\"directory\": \"$root/cpp/extracted/wol_logn\", \"file\": \"wol_logn.cpp\", \"arguments\": [\"clang\",\"-x\",\"c++\",\"-std=gnu++14\",\"-fms-extensions\",\"-w\",\"-DTRUE_FALSE_DEFINED\",\"-I.\",\"-c\",\"wol_logn.cpp\",\"-o\",\"wol_logn.o\"]}]" > compile_commands.json
rm -f wol_logn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wol_logn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wol_logn/wol_logn.raw.rs /tmp/cnc_wol_logn.1.rs
python3 tools/patch_wol_logn_output.py /tmp/cnc_wol_logn.1.rs /tmp/cnc_wol_logn.2.rs
cp /tmp/cnc_wol_logn.2.rs rust/cnc_wol_logn/src/generated.rs
mkdir -p rust/cnc_wol_logn/generated
cp cpp/extracted/wol_logn/wol_logn.raw.rs rust/cnc_wol_logn/generated/wol_logn.raw.rs
rm -f cpp/extracted/wol_logn/compile_commands.json cpp/extracted/wol_logn/wol_logn.raw.rs cpp/extracted/wol_logn/wol_logn.o
echo "done"
