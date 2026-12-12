#!/usr/bin/env bash
# Re-translate cpp/extracted/int (`REDALERT/INT.CPP`).
#
# `INT.CPP` is the four static-member definitions `int.h` declares on the
# `Int<>` template, through the `bignum` typedef: `Error`, `Carry`, `Borrow`
# and the 64-digit `Remainder`. Measured: 4 own live lines, zero `*Class`
# names. The closure is `int.cpp` plus `int.h`/`mp.h`, with `Straw` reduced to
# a forward declaration and `digit` pinned to `uint32_t` (the shipped
# `unsigned long` is four bytes on Win32).
#
# `tools/prepare_int.py` runs first: the three Clang fixes (template<> prefix,
# friend default arguments, dependent typename), the two closure trims, and a
# compile check at 0 errors.
#
# `tools/prepare_int.py` also gives `Remainder` the initializer an explicit
# specialization needs to be a *definition* (without it Clang emits no storage).
#
# `tools/patch_int_output.py` is the second post-step: it trims the seven unused
# `mp.h` inline helpers and asserts all four statics survived. Its assertions
# are what keep the crate the unit.
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_int.py" cpp/extracted/int
find "$root/cpp/extracted/int" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/int
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/int", "file": "int.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","int.cpp","-o","int.o"]}]
JSON
rm -f int.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o int.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/int/int.raw.rs /tmp/cnc_int.1.rs
python3 tools/patch_int_output.py /tmp/cnc_int.1.rs /tmp/cnc_int.2.rs
mkdir -p rust/cnc_int/generated
cp /tmp/cnc_int.2.rs rust/cnc_int/src/generated.rs
cp cpp/extracted/int/int.raw.rs rust/cnc_int/generated/int.raw.rs
rm -f cpp/extracted/int/compile_commands.json cpp/extracted/int/int.raw.rs cpp/extracted/int/int.o
echo "done"
