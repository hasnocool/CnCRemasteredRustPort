#!/usr/bin/env python3
"""Normalise the `MixFileClass` extraction for cpp2rust.

`REDALERT/MIXFILE.CPP` is the MIX archive reader: it parses the (optionally
encrypted and digested) header, builds the index, and serves blocks. It is the
module every other one reads its assets through -- including this project's own
harnesses, which sample `SETUP.MIX` directly.

Three things have to be pre-pased before it translates, and all three are the
same shape of problem the other pre-passes solve:

1. **`function.h` and the DOS headers.** `mixfile.cpp` includes `function.h`
   (the umbrella that drags in the whole object model) plus four DOS/Win32
   file headers. Nothing in the file's own logic needs any of them: it reads
   through a straw and reaches the OS through exactly six members of the file
   object (`File_Name`, `Is_Available`, `Open`, `Seek`, `Bias`, `BiasStart`,
   `Error`) and four globals (`Force_CD_Available`, `Prog_End`,
   `Emergency_Exit`, `RunningAsDLL`). So the umbrella is dropped and those ten
   symbols are supplied locally, which is the same move `xstraw`'s pre-passes
   already make. The globals' decision points (a CD that is not present, an
   exit the DLL does not take) are the ones the game takes once at startup and
   a differential harness never reaches.

2. **The bitfields.** `IsDigest`, `IsEncrypted` and `IsAllocated` are three
   one-bit fields in the class's private section -- the exact trap
   `prepare_base64.py` documents: cpp2rust emits full-width fields in reverse
   order, so the flags land in the wrong word. They are rewritten as three
   masks over one `unsigned char`, and every read and write site is rewritten
   to match.

3. **Win32 `long`.** The header's offsets and sizes are `long`, which is 32
   bits in the original and 64 here; the block table would be twice as wide and
   the byte arithmetic in `Offset` would be wrong. Pinned to `int32_t` the same
   way `prepare_crc.py` pins it.

The class itself derives from `Node<MixFileClass<T>>` -- the data-less base
case, where cpp2rust's flattening plus the `listnode` closure's in-place list
linking is exactly what the INI slice already does. The file *object* is the
template parameter `T`, and the shipped instantiation is
`MixFileClass<CCFileClass>`, whose four-deep FileClass chain is the
concrete-inheritance blocker; the pre-pass instantiates it with
`MixFileClass<FileStub>`, where `FileStub` is the six members over POSIX. The
MIX parsing -- which is the module -- is untouched.

Usage: prepare_mixfile.py <extraction-dir>

Idempotent: every pass below detects its own output, so running it twice over a
prepared extraction is a no-op.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def run(tool: str, args: list[str]) -> None:
    subprocess.run([sys.executable, str(HERE / tool)] + args, check=True)

# --- the ten symbols `function.h` supplied ----------------------------------
STUB_HEADERS = """/*
**	cpp2rust pre-pass: the ten symbols `function.h` supplied, and the file
**	layer `cdfile.h` stood in for, are the two headers in this directory:
**	`mixfileglobals.h` (the CD check, the exit paths, `RunningAsDLL`) and
**	`mixfilestub.h` (the six file members plus the straw over them, which is
**	the FileClass-chain substitute). The archive parsing is untouched.
*/
#include "mixfileglobals.h"
#include "mixfilestub.h"
"""

BITFIELDS = (
    ("IsDigest", "MixFileFlag_Digest"),
    ("IsEncrypted", "MixFileFlag_Encrypted"),
    ("IsAllocated", "MixFileFlag_Allocated"),
)

FLAGS_FIELD = """\t\t/*\n\t\t**\tThe three one-bit flags, over one byte: see `MASKS`.\n\t\t*/\n\t\tunsigned char Flags;\n\n"""

MASKS = """/*
**	cpp2rust pre-pass: the three one-bit flags, spelled as masks over one byte.
**	cpp2rust emits full-width fields in reverse order, which is the bitfield
**	trap `prepare_base64.py` documents.
*/
#define MixFileFlag_Digest			0x01
#define MixFileFlag_Encrypted		0x02
#define MixFileFlag_Allocated		0x04
"""


def pin_file_header(htext: str) -> str:
    """Pin the archive header struct to the width the format depends on.

    The constructor reads the legacy 6-byte header as a 4-byte `alternate`
    prefix plus "the rest of `FileHeader`", so the split only lands on the real
    bytes if `FileHeader` is 6 bytes wide -- which it is on the Win32 target the
    archives were written for and is *not* on x86_64, where the natural
    alignment of `cnc_long` inside the struct makes it 8. Every real archive in
    the install is laid out this way, so it is pinned: with an 8-byte struct the
    size field is read out of the padding and the module reports a nonsense data
    size for every file the game ships.

    Idempotent: a header that already carries the pin is returned unchanged.
    """
    anchor = ("\t\ttypedef struct {\n\t\t\tshort\tcount;\n"
              "\t\t\tcnc_long\tsize;\n\t\t} FileHeader;")
    if anchor not in htext:
        raise SystemExit("prepare_mixfile: the FileHeader typedef was not found")
    pinned = "#pragma pack(push, 1)\n" + anchor + "\n#pragma pack(pop)"
    if pinned in htext or anchor + "\n#pragma pack(pop)" in htext:
        return htext
    return htext.replace(anchor, pinned, 1)


HOIST_ONLY_PAIRS = [
    ("MixFileClass", "GenericNode"),
]

def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json explicitly: scan_hierarchy cannot express this
    pair. MixFileClass derives from Node<MixFileClass> (listnode.h), whose
    generated struct Node_MixFileClass_ is empty; the fields to hoist are
    GenericNode's NextNode/PrevNode, so the pair names GenericNode directly.
    """
    manifest = {"pairs": [
        {"derived": d, "base": b, "kind": "hoist_only"}
        for d, b in HOIST_ONLY_PAIRS]}
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    directory = Path(sys.argv[1])
    cpp = directory / "mixfile.cpp"
    header = directory / "mixfile.h"
    for path in (cpp, header):
        if not path.exists():
            raise SystemExit(f"prepare_mixfile: {path} not found in {directory}")

    text = cpp.read_text()
    if "MixFileFlag_Digest" in text:
        # The module half is already prepared; the width pins and the
        # assertions below still have to run, because they are what prove the
        # extraction stays prepared.
        print("prepare_mixfile: module already prepared; re-asserting the widths")
        transform_module = False
    else:
        transform_module = True


    # The header's pack pin is applied (and re-asserted) on every run, whether
    # or not the rest of the module needed transforming.
    htext = header.read_text()
    htext = pin_file_header(htext)

    if transform_module:
        # 1. drop the umbrella and the DOS headers, whatever whitespace the source
        #    uses, and assert the count so a re-run over a stripped file fails
        #    rather than silently doing nothing.
        dropped = 0
        for name in ("function.h", "direct.h", "fcntl.h", "io.h", "dos.h",
                     "errno.h", "share.h"):
            pattern = re.compile(
                r"^#include\s*[<\"]\s*" + re.escape(name) + r"\s*[>\"]\s*\n",
                re.M,
            )
            text, count = pattern.subn("", text)
            dropped += count
        if dropped != 7:
            raise SystemExit(
                f"prepare_mixfile: dropped {dropped} umbrella/DOS includes, expected 7")

        # The cdfile.h include is what pulls in the FileClass chain; it is replaced
        # by the stub file object and the straw that reads through it.
        anchor = '#include\t"cdfile.h"'
        if anchor not in text:
            raise SystemExit("prepare_mixfile: the cdfile.h include to replace is gone")
        text = text.replace(anchor, STUB_HEADERS + "\n" + MASKS, 1)

        # 1b. The class is a template over its file object, and its base is
        #     *dependent* on its own parameter -- `Node<MixFileClass<T>>`. cpp2rust
        #     emits an **empty** impl for a class shaped like that: every method is
        #     dropped, and the module silently translates to nothing.
        #
        #     The shipped module instantiates exactly one specialisation
        #     (`MixFileClass<CCFileClass>`), and the file object is the only thing
        #     the parameter stands for. So the class is de-templated over the stub
        #     file object, and the base becomes `Node<MixFileClass>` -- non-dependent
        #     now, the same shape the INI slice already carries (`Node<INIEntry>`),
        #     and one cpp2rust lowers through. This is the flatten-the-base move,
        #     done in the pre-pass because the translation cannot be told to do it.
        base_old = "template<class T>\nclass MixFileClass : public Node<MixFileClass<T>>"
        if base_old not in htext:
            raise SystemExit("prepare_mixfile: the templated class declaration was not found")
        htext = htext.replace(
            base_old,
            "class MixFileClass : public Node<MixFileClass>", 1)

        text = text.replace("template<class T>\n", "")
        # `List<MixFileClass<T> >` (with the space) first, so its `>` is not left
        # behind by the plain substitution below.
        text = text.replace("List<MixFileClass<T> >", "List<MixFileClass>", 1)
        text = re.sub(r"MixFileClass<T>\s*>", "MixFileClass", text)
        text = re.sub(r"MixFileClass<T>", "MixFileClass", text)
        htext = re.sub(r"MixFileClass<T>", "MixFileClass", htext)
        # The explicit instantiation goes with the parameter, and the file object the
        # parameter stood for is named directly.
        text = re.sub(r"^template class MixFileClass<[^;]*;\s*\n?", "", text, flags=re.M)
        text = re.sub(r"\bT file\(", "FileStub file(", text)
        if "template class" in text or re.search(r"\bT file\(", text):
            raise SystemExit("prepare_mixfile: the template parameter survived")

        # `Unlink()` comes from the base through a *non*-dependent base now, so the
        # unqualified spelling is legal for both compilers -- and cpp2rust keeps the
        # class's methods, which is the whole point of the de-templating.
        text = text.replace("this->Unlink();", "Unlink();", 1)
        if "this->Unlink();" in text:
            raise SystemExit("prepare_mixfile: a this->Unlink() call survived")
        # The member's own definition is emitted below, before the destructor, and
        # its body reaches the base's relink through the non-dependent base.
        htext = re.sub(
            r"^(\s*)static List<MixFileClass> List;",
            lambda m: (f"{m.group(1)}/*\n{m.group(1)}**\tThe base's relink, as a member:"
                       f" see `prepare_mixfile.py`.\n{m.group(1)}*/\n"
                       f"{m.group(1)}void Unlink(void);\n\n" + m.group(0)),
            htext, count=1, flags=re.M)
        if "void Unlink(void);" not in htext:
            raise SystemExit("prepare_mixfile: the Unlink declaration was not inserted")

        # 2. the shipped instantiation becomes the stubbed one, and the CCFileClass
        #    machinery around it goes with it.
        # (The instantiation line is removed by the de-templating above.)
        for leftover in ("extern MFCD temp;", "extern MFCD temp;\n"):
            text = text.replace(leftover, "", 1)

        # The pk closure's straw: the module reads through PKStraw/CryptRandom, so
        # the headers that declare them come in with the pk header.
        # The digest path, and the CRT's own header back: `errno.h` was in the DOS
        # group but it is POSIX, and the module uses `EIO`.
        pk_headers = ('#include "pk.h"\n#include "pkstraw.h"\n'
                      '#include "rndstraw.h"\n#include "blwstraw.h"\n'
                      '#include "shastraw.h"\n#include <errno.h>\n')
        text, count = re.subn(
            r'#include\s*"mixfile\.h"',
            lambda m: m.group(0) + "\n" + pk_headers.rstrip("\n"),
            text,
            count=1,
        )
        if count != 1:
            raise SystemExit("prepare_mixfile: the mixfile.h include was not found")
        # `CryptRandom` is declared in `externs.h`, which is part of the umbrella
        # that was dropped; the module only ever passes it to the PK straw.
        # `CryptRandom` is declared in `externs.h`, part of the dropped umbrella;
        # the module only passes it to the PK straw. It goes after the pk headers,
        # because it names `RandomStraw`.
        text = text.replace(
            '\n#include "blwstraw.h"',
            '\n#include "blwstraw.h"\n\nextern RandomStraw CryptRandom;', 1)

        pins = "#include <stdint.h>\ntypedef int32_t cnc_long;\n"

        # 3b. The .cpp's own `long`s as well (the out-of-line definitions), before
        #     the header's -- a mismatched pair is a compile error, and the pair is
        #     asserted below.
        text = re.sub(r"\blong\b", "cnc_long", text)

        # 3. Win32 `long`: the header's `SubBlock` table and the offsets are 32-bit
        #    values in the original and 64 here, so the block table would be twice
        #    as wide and the byte arithmetic in `Offset` wrong.
        htext = re.sub(r"\blong\b", "cnc_long", htext)
        htext = re.sub(r"(#include\s*<stdlib.h>\s*\n)", r"\1" + pins, htext, count=1)
        if "typedef int32_t cnc_long;" not in htext:
            raise SystemExit("prepare_mixfile: the header pin was not inserted")


        # The three bitfields become three masks over one byte.
        for flag, _mask in BITFIELDS:
            decl = f"\t\tunsigned {flag}:1;"
            if decl not in htext:
                raise SystemExit(f"prepare_mixfile: {flag} not found in the header")
            htext = htext.replace(decl, "", 1)
        anchor = "\t\t/*\n\t\t**\tIf this mixfile has an attached message digest"
        if anchor not in htext:
            raise SystemExit("prepare_mixfile: the flags' comment block was not found")
        htext = htext.replace(anchor, "\n" + FLAGS_FIELD + anchor, 1)

        # The constructor's initialiser list names the flags; they start cleared, so
        # those three lines go away entirely.
        for flag, mask in BITFIELDS:
            pattern = re.compile(
                r"^\s*" + re.escape(flag) + r"\((?:false|0)\),\s*\n?", re.M)
            text, count = pattern.subn("", text)
            if count != 1:
                raise SystemExit(f"prepare_mixfile: {flag}'s initialiser line not found")

        # The base's `Unlink`, written as the class's own member.
        #
        # Two compilers disagree about it, and the disagreement is the whole reason
        # this pass exists:
        #
        #   * clang will not find `Unlink()` unqualified, because it comes from a
        #     base of a *template* (a dependent base), and rejects it outright;
        #   * cpp2rust, given the `this->Unlink()` spelling clang requires, lowers
        #     the class with an **empty** impl -- every method is dropped.
        #
        # So the base's own relink is emitted as a member of the class: the
        # `GenericNode` subobject sits at offset zero (the base is the first thing
        # in the object), so the two pointer relinks are the same operation, and
        # both compilers accept an unqualified call to a member.
        text = text.replace("this->Unlink();", "Unlink();", 1)
        if "this->Unlink();" in text:
            raise SystemExit("prepare_mixfile: a this->Unlink() call survived")


        # The member's definition goes immediately before the destructor's own
        # documentation block, so it reads in the order the original declares it.
        destructor = text.index("MixFileClass::~MixFileClass(void)")
        cut = text.rfind("/****", 0, destructor)
        definition = """void MixFileClass::Unlink(void)
    {
    	/*
    	**\tThe base's relink, reached through the member. The base's links are
    	**\t`protected`, so they are not assignable on a `GenericNode *` from here,
    	**\tand the base's own `Unlink` is public -- a qualified call to it from a
    	**\tmember of the derived class is both legal and what cpp2rust lowers.
    	*/
    	Node<MixFileClass>::Unlink();
    }

    """
        text = text[:cut] + definition + text[cut:]

        # `file.Open(READ)` -- the shipped file layer takes a filename and a mode;
        # the stub's `Open` takes the name the file was constructed with.
        text = text.replace("file.Open(READ);",
                            "file.Open(file.File_Name(), 0);", 1)

        # The straw over the file is the stub's, not the shipped FileClass-typed one.
        # There are two such constructions: the constructor's and `Cache`'s.
        hits = re.findall(r"^([ \t]*)FileStraw\s+(\w+)\((\w+)\);[ \t]*$", text, re.M)
        if len(hits) != 2:
            raise SystemExit(
                f"prepare_mixfile: found {len(hits)} FileStraw constructions, expected 2")
        text = re.sub(r"^([ \t]*)FileStraw\s+(\w+)\((\w+)\);",
                      r"\1FileStubStraw \2(\3);", text, flags=re.M)

        # The path-length macros and the CRT path helpers live in `mixfilestub.h`.
        # Every use of the three flags becomes the mask test -- but an *assignment*
        # to a flag is a mask set, not a boolean test, and the two differ.
        for flag, mask in BITFIELDS:
            # A boolean literal sets or clears; anything else has to be folded, so
            # the whole word is rewritten as a conditional set. The literal forms
            # are handled first because they are the common case and read better.
            text = re.sub(
                rf"^([ \t]*){flag}\s*=\s*(true|1)\s*;",
                lambda m, msk=mask: f"{m.group(1)}Flags |= {msk};",
                text, flags=re.M)
            text = re.sub(
                rf"^([ \t]*){flag}\s*=\s*(false|0)\s*;",
                lambda m, msk=mask: f"{m.group(1)}Flags &= ~{msk};",
                text, flags=re.M)
            # A read from an expression: the two flags the header parser derives
            # from the format word.
            text = re.sub(
                rf"^([ \t]*){flag}\s*=\s*(.+?)\s*;",
                lambda m, msk=mask: (
                    f"{m.group(1)}Flags = (Flags & ~{msk}) "
                    f"| (({m.group(2).strip()}) ? {msk} : 0);"
                ),
                text, flags=re.M)
            text = re.sub(rf"\b{flag}\b", f"((Flags & {mask}) != 0)", text)
        if re.search(r"\b(IsDigest|IsEncrypted|IsAllocated)\b", text):
            raise SystemExit("prepare_mixfile: a flag spelling survived the rewrite")
        text = text.replace("_strdup(", "strdup(")

        # The headers also declare the `File` variants, whose members name
        # `FileClass`; drop those class blocks too, since the closure only uses the
        # `Buffer` variants.
        for name, marker in (("xstraw.h", "class FileStraw : public Straw"),
                             ("xpipe.h", "class FilePipe : public Pipe")):
            path = directory / name
            if not path.exists():
                continue
            body = path.read_text()
            i = body.find(marker)
            if i >= 0:
                j = body.rfind("/*", 0, i)
                end = body.find("\n};", i)
                if end < 0:
                    end = body.find("};", i)
                body = body[:j] + body[end + 3:]
                path.write_text(body)
                print(f"prepare_mixfile: dropped {name}'s {marker.split()[1]} declaration")

        # The headers carry the `wwfile.h` include that the trimmed `.cpp`s no
        # longer need; drop it there too, so the closure parses without the file
        # layer's umbrella.
        for name in ("xstraw.h", "xpipe.h"):
            path = directory / name
            if not path.exists():
                continue
            body = path.read_text()
            body = re.sub(r'^#include\s*"wwfile\.h"\s*\n', '', body, flags=re.M)
            path.write_text(body)

        # The straw families' `File` variants need `FileClass`, which is the
        # concrete-inheritance blocker; the closure only uses the `Buffer` variants
        # (the module reads through `FileStubStraw`), so they are trimmed away --
        # the same move the `ini` closure's pre-pass makes.
        for name, marker in (("xstraw.cpp", "// FileStraw"), ("xpipe.cpp", "// FilePipe")):
            path = directory / name
            if not path.exists():
                continue
            body = path.read_text()
            head = "//---------------------------------------------------------------------------------------------------------\n"
            if head + marker in body:
                body = body[:body.index(head + marker)].rstrip() + "\n"
                path.write_text(body)
                print(f"prepare_mixfile: trimmed {name} to its Buffer variant")
            body = re.sub(r'^#include\s*"function\.h"\s*\n', '', body, flags=re.M)
            path.write_text(body)


    header.write_text(htext)
    cpp.write_text(text)

    # `INT.CPP`'s four `bignum` static definitions need the `template<>` prefix
    # clang requires -- the same MSVC-ism the `ini` and `pk` closures hit, fixed
    # by the same tool.
    run("fix_template_specialization.py", [str(directory / "int.cpp")])

    # 4. The closure carries five more bit-significant Win32 types, each of
    #    which already has a pre-pass in this project: the `pk` family's 32-bit
    #    `digit` and blowfish tables, the SHA digest union, the CRC engine's
    #    `long`, and the RNG's `unsigned long`. They are pinned here with the
    #    very same tools, because this is the first closure that carries several
    #    of them in one translation unit set -- and a digested or encrypted
    #    archive reads through every one of them.
    run("prepare_pk_digits.py", [str(directory)])
    run("prepare_sha.py", [str(directory / "sha.h"), str(directory / "sha.cpp")])
    run("prepare_crc.py", [str(directory / "crc.h"), str(directory / "crc.cpp")])
    run("prepare_random.py", [str(directory / "random.h"),
                              str(directory / "random.cpp")])

    # Nothing unpinned may survive: the two Win32 spellings that are 64 bits
    # here, and the positive spellings the five pins are supposed to have left.
    for name in ("mixfile.cpp", "mixfile.h", "pk.cpp", "pk.h", "mp.cpp", "mp.h",
                 "int.h", "blowfish.cpp", "blowfish.h", "sha.cpp", "sha.h",
                 "crc.cpp", "crc.h", "random.cpp", "random.h", "rndstraw.cpp",
                 "rndstraw.h", "int.cpp"):
        text = (directory / name).read_text()
        for bad in ("unsigned long", "signed long"):
            if bad in text:
                raise SystemExit(f"prepare_mixfile: {name} still has '{bad}'")
    for name, marker in (("sha.h", "uint32_t Long[5]"),
                         ("sha.cpp", "uint32_t"),
                         ("crc.h", "typedef int32_t cnc_long;"),
                         ("crc.cpp", "cnc_lrotl"),
                         ("random.h", "uint32_t Seed;"),
                         ("random.h", "uint32_t Count1;"),
                         ("blowfish.h", "uint32_t const P_Init"),
                         ("blowfish.h", "uint32_t const S_Init"),
                         ("blowfish.cpp", "uint32_t"),
                         ("mp.h", "#define\tdigit\tuint32_t"),
                         ("mixfile.h", "typedef int32_t cnc_long;"),
                         ("mixfile.cpp", "MixFileFlag_Digest")):
        text = (directory / name).read_text()
        if marker not in text:
            raise SystemExit(f"prepare_mixfile: {name} is missing {marker!r}")

    write_hierarchy(directory)
    print("prepare_mixfile: dropped function.h/DOS headers, supplied the stubs, "
          "masked the flags, pinned `long`, the digit, blowfish, SHA, CRC and "
          "random widths")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())