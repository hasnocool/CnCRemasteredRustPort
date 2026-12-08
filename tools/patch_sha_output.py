#!/usr/bin/env python3
"""Apply the semantic fixes the SHA translation needs.

`tools/prepare_sha.py` pins Win32 `long` to 32 bits, which is correct, but it
leaves two mismatches in the generated arithmetic:

1. **Duplicate `_rotl`.** `sha.h` has `template<class T> T _rotl(T, int)`, used
   with `long` and with `int`. Before the pin those were two instantiations and
   cpp2rust numbered them `_rotl_1`/`_rotl_2`; after pinning `long` to `int32_t`
   they are the same function, so the second name has no definition. Rename it.

2. **64-bit intermediates in the byte-reversal.** The digest is byte-swapped
   through `(... >> 24) as i64 & 255_i64`, i.e. through `long`, which is 64 bits
   on x86_64 but 32 bits on the Win32 target the original runs on. Rewriting the
   expression in `u32` fixes both the type error on the assignment and the
   widths.

Usage: patch_sha_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# Byte-reverse one word of the digest, in 32-bit arithmetic. The generated
# expression spans several lines of nested parentheses, so find the assignment
# and its terminating semicolon at depth zero rather than matching the text.
# The digest cache means `Result` writes through a pointer the C++ signature
# marks `const`. Let the generated signature stay `*mut Self` and have the
# wrapper cast, which is exactly what the original's `cast_mut` cache does.
RESULT_SIGNATURE = "pub unsafe fn Result(this: *const Self, mut result: *mut c_void) -> i32 {"

BLOCK_WORD_START = "block[(index) as usize] ="
# The C++ `Init` is placement-new: `new ((void*)this) SHAEngine`, which runs the
# constructor (zero the counters, load the SHA initial accumulator). cpp2rust
# emits a Box that is leaked and discarded, so the engine is never reset. Rewrite
# it as a field-wise construction on the pointer it was given.
INIT_SIGNATURE = "pub unsafe fn Init(this: *mut Self) {"
INIT_BODY = (
    "pub unsafe fn Init(this: *mut Self) {\n"
    "    if this.is_null() {\n"
    "        return;\n"
    "    }\n"
    "    unsafe {\n"
    "        (*this).IsCached = false;\n"
    "        (*this).Length = 0;\n"
    "        (*this).PartialCount = 0;\n"
    "        (*this).Acc.Long[0] = anon_0_SA;\n"
    "        (*this).Acc.Long[1] = anon_0_SB;\n"
    "        (*this).Acc.Long[2] = anon_0_SC;\n"
    "        (*this).Acc.Long[3] = anon_0_SD;\n"
    "        (*this).Acc.Long[4] = anon_0_SE;\n"
    "    }\n"
    "}\n"
)

BYTE_REVERSAL_START = "(*this).FinalResult.Long[(index) as usize] ="


def rewrite_block_word(text: str) -> tuple[str, int]:
    """Rewrite the per-word big-endian load into 32-bit arithmetic.

    Only statements that go through `as i64` are rewritten: those are the ones
    the original built out of 32-bit `long`s. Other `block[(index)...] =`
    statements (the message schedule) are already correct.
    """
    replaced = 0
    start = text.find(BLOCK_WORD_START)
    while start != -1:
        depth = 0
        semi = -1
        for i in range(start, len(text)):
            ch = text[i]
            if ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
            elif ch == ";" and depth == 0:
                semi = i
                break
        if semi == -1:
            break
        statement = text[start:semi]
        # The big-endian load builds 32-bit words out of `long`s, and arrives
        # with one of two spellings: with `as i64` casts (when the original
        # reads through `unsigned long *`) or with `_i64` suffixed constants
        # (when it reads byte-by-byte through a `char *`). Both are the same
        # statement.
        nxt = (text.find(BLOCK_WORD_START, semi)
               if ("as i64" in statement or "_i64" in statement) else -1)
        if "as i64" in statement or "_i64" in statement:
            text = text[:start] + "block[(index) as usize] = block_word(data as *const u8, index);" + text[semi + 1:]
            replaced += 1
            start = text.find(BLOCK_WORD_START, start + 1)
        else:
            start = nxt
    return text, replaced


def replace_function(text: str, signature: str, replacement: str) -> str:
    """Replace the whole function whose body starts with `signature`."""
    start = text.find(signature)
    if start == -1:
        print("patch_sha_output: signature not found", file=sys.stderr)
        raise SystemExit(1)
    brace = text.find("{", start)
    if brace == -1:
        print("patch_sha_output: function body not found", file=sys.stderr)
        raise SystemExit(1)
    depth = 0
    for i in range(brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return text[:start] + replacement + text[i + 1:]
    print("patch_sha_output: unbalanced function body", file=sys.stderr)
    raise SystemExit(1)


def rewrite_byte_reversal(text: str) -> tuple[str, int]:
    replaced = 0
    start = text.find(BYTE_REVERSAL_START)
    while start != -1:
        depth = 0
        semi = -1
        for i in range(start, len(text)):
            ch = text[i]
            if ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
            elif ch == ";" and depth == 0:
                semi = i
                break
        if semi == -1:
            break
        text = (
            text[:start]
            + "(*this).FinalResult.Long[(index) as usize] = byte_swap_32("
            + "(*this).FinalResult.Long[(index) as usize]);"
            + text[semi + 1:]
        )
        replaced += 1
        start = text.find(BYTE_REVERSAL_START, start + 1)
    return text, replaced


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if INIT_SIGNATURE not in text:
        print("patch_sha_output: Init signature not found", file=sys.stderr)
        return 1
    # The accumulator constants keep cpp2rust's anonymous-enum numbering, which
    # differs per closure (`anon_0_SA` in one TU, `anon_2_SA` in another). The
    # template below spells them `anon_0_X`; retarget each to the numbered
    # definition this closure actually carries.
    body = INIT_BODY
    for name in ("SA", "SB", "SC", "SD", "SE"):
        defined = re.findall(rf"pub const anon_(\d+)_" + name + r"\b", text)
        unique = sorted(set(defined))
        if len(unique) != 1:
            print(
                f"patch_sha_output: accumulator constant anon_?_\{name}"
                " has no unique definition",
                file=sys.stderr,
            )
            return 1
        body = body.replace(f"anon_0_{name}", f"anon_{unique[0]}_{name}")
    text = replace_function(text, INIT_SIGNATURE, body)

    # cpp2rust numbers the `_rotl` template instantiations per closure, and its
    # raw output can *call* an instantiation it never defined. Both C++
    # instantiations (for `long` and for `int`) are the same 32-bit rotate once
    # `long` is pinned, so unify every `_rotl_N` name onto one function whose
    # body is the unsigned rotate the digest words need.
    def unify_rotl(text: str):
        names = sorted(set(re.findall(r"\b_rotl_(\d+)\b", text)))
        if not names:
            print("patch_sha_output: no _rotl found", file=sys.stderr)
            return text, 0
        for name in names:
            text = re.sub(r"\b_rotl_" + name + r"\b", "_rotl_sha", text)
        body = (
            "pub unsafe fn _rotl_sha(mut X: u32, mut n: i32) -> u32 {\n"
            "    return ((X << (n)) | (X >> (((::std::mem::size_of::<u32>() * 8) as i32"
            " - (n)) as u32)));\n"
            "}"
        )
        signature = "pub unsafe fn _rotl_sha(mut X: i32, mut n: i32) -> i32 {"
        if signature in text:
            text = replace_function(text, signature, body)
        else:
            # The definition may arrive with any integer shape; rebuild it.
            signature64 = "pub unsafe fn _rotl_sha(mut X: i64, mut n: i32) -> i64 {"
            if signature64 in text:
                text = replace_function(text, signature64, body)
        return text, len(names)

    text, rotl_names = unify_rotl(text)
    if rotl_names < 1:
        print("patch_sha_output: no _rotl found", file=sys.stderr)
        return 1
    # Only one definition must survive: the u32 rotate above. cpp2rust can
    # emit a second instantiation for the `unsigned long` reading of the same
    # template.
    text = re.sub(
        r"pub unsafe fn _rotl_sha\(mut X: u64, mut n: i32\) -> u64 \{[^}]*\}\n*",
        "", text, count=1)
    if "_rotl_sha(mut X: u32" not in text:
        print("patch_sha_output: _rotl_sha was not pinned to u32", file=sys.stderr)
        return 1

    # The message-schedule array holds `unsigned long` words; the digest words are
    # `unsigned long` too, so the whole schedule runs in unsigned (logical-shift)
    # arithmetic, which is what SHA-1 requires.
    block_decl = re.search(r"let mut block: \[i(?:32|64); 80\] = \[0_i(?:32|64); 80\];", text)
    if block_decl is None:
        print("patch_sha_output: block declaration not found", file=sys.stderr)
        return 1
    text = text.replace(block_decl.group(0),
                        "let mut block: [u32; 80] = [0_u32; 80];", 1)

    # `Result` takes &mut self in the original; cpp2rust's numbering-agnostic
    # lowering arrives as either mutability, and `Scramble_Seed` calls it on a
    # stack local, so make it &mut everywhere.
    result_sig = re.search(r"pub unsafe fn (Result(?:_\d+)?)\(this: \*\w+ Self", text)
    if result_sig is None:
        print("patch_sha_output: Result signature not found", file=sys.stderr)
        return 1
    text = re.sub(
        r"pub unsafe fn " + result_sig.group(1) + r"\(this: \*(const|mut) Self,([^)]*)\)",
        "pub unsafe fn " + result_sig.group(1) + "(this: *mut Self,\\2)",
        text,
    )

    # `Result` is called on a stack `SHAEngine` local through a `&raw const`
    # cast; the signature is `&mut Self`, so the cast must match. Rewrite the
    # spelling cpp2rust emits for the call site.
    text = re.sub(r"(&raw )const (sha[,)])", r"\1mut \2", text)

    text, reversal_count = rewrite_byte_reversal(text)

    text, block_count = rewrite_block_word(text)
    if block_count != 1:
        print(
            f"patch_sha_output: rewrote {block_count} block words, expected 2",
            file=sys.stderr,
        )
        return 1
    if reversal_count != 1:
        print(
            f"patch_sha_output: rewrote {reversal_count} byte reversals, expected 1",
            file=sys.stderr,
        )
        return 1

    # The helper the reversal above needs.
    helper = (
        "fn byte_swap_32(value: u32) -> u32 {\n"
        "    (value >> 24) | ((value >> 8) & 0x0000_FF00)"
        " | ((value << 8) & 0x00FF_0000) | (value << 24)\n"
        "}\n\n"
        "// Big-endian load of one message word. `index` counts words, because the\n"
        "// original walks `int32_t const * data`; the byte address is index*4.\n"
        "unsafe fn block_word(data: *const u8, index: i32) -> u32 {\n"
        "    let i = (index as usize) * 4;\n"
        "    (unsafe { *data.add(i) } as u32) << 24\n"
        "        | (unsafe { *data.add(i + 1) } as u32) << 16\n"
        "        | (unsafe { *data.add(i + 2) } as u32) << 8\n"
        "        | (unsafe { *data.add(i + 3) } as u32)\n"
        "}\n\n"
    )
    text = helper + text
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())