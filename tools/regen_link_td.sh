#!/usr/bin/env bash
# Re-translate cpp/extracted/link_td (the Tiberian Dawn doubly linked list).
#
# The unit includes `function.h`, the umbrella, and measured, the umbrella
# contributes exactly one name to the live code: `NULL` (assigned in
# `Add_Head`/`Add_Tail`, `LINK.CPP:334,367`). `linkstub_td.h` spells it, so the
# extraction is the shipped file with the umbrella routed -- no assembly, no
# macros of its own, no base class. This is the TD cut of the pair: every
# member `virtual`, a `virtual` destructor, non-const copy/assign signatures
# (`LINK.H:63-64`), no self-assignment check in `operator=`
# (`LINK.CPP:160-166`), and `const` scan overloads with inline delegating
# twins (`LINK.H:56-66`). The Red Alert twin (`cnc_link`) carries the const
# spellings and the `NoInitClass` constructor; this crate is the TD one.
#
# The translation loses the four constructors/destructor/assignment bodies
# because they are emitted as cpp2rust runtime trait impls, which
# `normalize_cpp2rust.py` drops by design. `tools/patch_link_td_output.py`
# re-emits them as plain methods, bodies taken verbatim from the translation.
#
# `tools/prepare_link_td.py` runs first and asserts the extraction is still
# prepared: the TD provenance, the umbrella routed, the stub carrying `NULL`,
# all thirteen source-defined members present, and the file compiling as C++.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_link_td.py" cpp/extracted/link_td

cd cpp/extracted/link_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/link_td", "file": "link.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-w","-I.","-c","link.cpp","-o","link.o"]}]
JSON2
rm -f link_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o link_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/link_td/link_td.raw.rs /tmp/cnc_link_td.1.rs
python3 tools/patch_link_td_output.py /tmp/cnc_link_td.1.rs /tmp/cnc_link_td.2.rs
cp /tmp/cnc_link_td.2.rs rust/cnc_link_td/src/generated.rs
cp cpp/extracted/link_td/link_td.raw.rs rust/cnc_link_td/generated/link_td.raw.rs
rm -f cpp/extracted/link_td/compile_commands.json cpp/extracted/link_td/link_td.raw.rs cpp/extracted/link_td/link.o
echo "done"
