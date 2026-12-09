#!/usr/bin/env bash
# Re-translate cpp/extracted/link (the doubly linked list).
#
# The unit includes `function.h`, the umbrella, and measured, the umbrella
# contributes exactly two names to the live code: `NoInitClass` and `NULL`.
# `linkstub.h` spells both, so the extraction is the shipped file with the
# umbrella routed -- no assembly, no macros of its own, no base class.
#
# The translation loses the four constructors/destructor/assignment bodies
# because they are emitted as cpp2rust runtime trait impls, which
# `normalize_cpp2rust.py` drops by design. `tools/patch_link_output.py` re-emits
# them as plain methods, bodies taken verbatim from the translation, and
# corrects the NoInitClass constructor the translator had filled with the
# default constructor's member initializers.
#
# `tools/prepare_link.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub carrying the two names, all twelve
# source-defined members present, and the file compiling as C++.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_link.py" cpp/extracted/link

cd cpp/extracted/link
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/link", "file": "link.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-w","-I.","-c","link.cpp","-o","link.o"]}]
JSON2
rm -f link.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o link.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/link/link.raw.rs /tmp/cnc_link.1.rs
python3 tools/patch_link_output.py /tmp/cnc_link.1.rs /tmp/cnc_link.2.rs
cp /tmp/cnc_link.2.rs rust/cnc_link/src/generated.rs
cp cpp/extracted/link/link.raw.rs rust/cnc_link/generated/link.raw.rs
rm -f cpp/extracted/link/compile_commands.json cpp/extracted/link/link.raw.rs cpp/extracted/link/link.o
echo "done"
