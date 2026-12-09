#!/usr/bin/env python3
"""Normalise the ``radio`` extraction for cpp2rust.

``REDALERT/RADIO.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured with ``tools/measure_units.py --defines
shipped``: **91 own live lines**, and the ``*Class`` names the unit's own lines
spell are ``RadioClass`` and its base ``MissionClass``. ``Debug_Dump`` sits
behind ``#ifdef CHEAT_KEYS``, which nothing defines, so it never reaches the
translation unit.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``radio.h``) and routes
   ``radio.h`` at ``radiostub.h``;
2. asserts neither file still reaches the umbrella;
3. asserts the message table is the shipped one -- ``RADIO_COUNT`` is the count
   of ``REDALERT/DEFINES.H``'s ``RadioMessageType`` enumerators (34) and the
   initialiser spells 34 strings, one per slot;
4. compares the stub's enumerator list with the vendor ``DEFINES.H`` list, name
   for name and in order, so the two twins can never be confused;
5. asserts the closure: every name the live lines reach is in the stub, and the
   Tiberian Dawn twin's names are not;
6. asserts both translation units compile to zero errors under the exact flags
   ``compile_commands.json`` uses.

**The twin deltas this asserts.** Red Alert's ``RADIO.CPP`` keeps a three-deep
message history (``Old[3]``) where Tiberian Dawn keeps one ``LastMessage``;
Red Alert's enum has 34 messages spelled by 34 strings (``RADIO_CANT`` and
``RADIO_ALL_DONE`` where Tiberian Dawn has ``RADIO_KICK``/``RADIO_PUNCH``/
``RADIO_PREPARE_TO_BOX``), while Tiberian Dawn's 35 message slots are spelled by
33 strings. Both kinds of carry-over are refused here.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_radio.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "radio"
VENDOR = Path(__file__).resolve().parent.parent / "CnC_Remastered_Collection"

UMBRELLA = '#include\t"function.h"'
UMBRELLA2 = '#include "function.h"'
HEADER_STUB = '#include "radiostub.h"'

MEMBERS = ("RadioClass::Messages", "RadioClass::Receive_Message",
           "RadioClass::Transmit_Message", "RadioClass::Limbo")

# The names the live lines reach, which the stub must carry.
CLOSURE = ("RadioMessageType", "RADIO_STATIC", "RADIO_ROGER", "RADIO_HELLO",
           "RADIO_OVER_OUT", "RADIO_NEGATIVE", "RADIO_REDRAW", "RADIO_COUNT",
           "MissionClass", "Strength", "IsInLimbo", "IsToDisplay",
           "GameActive", "LParam", "MarkType", "MARK_UP", "MARK_CHANGE")

# `TechnoClass` is the header's, not the stub's: it can only be defined as a
# `RadioClass` subclass after `RadioClass` itself, so the empty class sits at the
# end of `radio.h`.
HEADER_CLOSURE = ("TechnoClass",)

# The Tiberian Dawn twin's closure, which this one does not carry.
TD_ONLY = ("LastMessage", "RADIO_KICK", "RADIO_PUNCH",
           "RADIO_PREPARE_TO_BOX", "hisssss",
           "Take this kick! You... You...",
           "Take this punch! You... You...",
           "Fancy a little fisticuffs, eh?")

# The shipped strings that distinguish the Red Alert table from the twin's.
RA_STRINGS = ("static (no message)",
              "Circumstances prevent success.",
              "All done with the request.",
              "Do you need service depot work?",
              "Are you sitting on service depot?")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def vendor_enumerators(game: str) -> list[str]:
    text = (VENDOR / game / "DEFINES.H").read_text(errors="replace")
    block = re.search(r"typedef enum RadioMessageType.*?\} RadioMessageType;",
                      text, re.S).group(0)
    return re.findall(r"\n\t(RADIO_[A-Z_]+)", block)


def stub_enumerators(text: str) -> list[str]:
    block = re.search(r"typedef enum RadioMessageType.*?\} RadioMessageType;",
                      text, re.S).group(0)
    return re.findall(r"\n\t(RADIO_[A-Z_]+)", block)


def preprocess(path: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(path.parent), str(path)],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_radio: preprocessing failed: %s"
                         % (out.stderr.strip().splitlines()[-1:],))
    return out.stdout


def compile_extraction(root: Path, name: str) -> None:
    """Zero errors under the flags ``compile_commands.json`` uses."""
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_radio: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_radio: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("radio.cpp", "radio.h", "radiostub.h", "radiostub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_radio: %s is missing" % (root / name))

    # Route the umbrella at the module's header; the extraction already is, so
    # a second run is a no-op and the post state is asserted either way.
    cpp = root / "radio.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, '#include\t"radio.h"', 1)
    elif UMBRELLA2 in text:
        text = text.replace(UMBRELLA2, '#include\t"radio.h"', 1)
    cpp.write_text(text)
    if '#include\t"radio.h"' not in cpp.read_text():
        raise SystemExit("prepare_radio: could not route radio.cpp at radio.h")

    # The header reaches the stub right after its guard.
    header = root / "radio.h"
    htext = header.read_text()
    if HEADER_STUB not in htext:
        htext = htext.replace(
            "#define RADIO_H\n",
            "#define RADIO_H\n\n// The closure the umbrella `function.h` reached.\n"
            + HEADER_STUB + "\n", 1)
        if HEADER_STUB not in htext:
            raise SystemExit("prepare_radio: could not route radio.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("radio.cpp", "radio.h", "radiostub.h", "radiostub.cpp"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "mission.h", "MISSION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_radio: %s still includes %s" % (name, bad))

    # The enum is the vendor's, name for name and in order.
    stub_text = (root / "radiostub.h").read_text(errors="replace")
    wanted = vendor_enumerators("REDALERT")
    got = stub_enumerators(stub_text)
    if got != wanted:
        raise SystemExit(
            "prepare_radio: the stub's enumerators disagree with "
            "REDALERT/DEFINES.H: %r vs %r" % (got, wanted))
    if wanted[-1] != "RADIO_COUNT" or len(wanted) != 35:
        raise SystemExit(
            "prepare_radio: the vendor enum should end at RADIO_COUNT with 34 "
            "messages before it, got %d enumerators" % len(wanted))
    if vendor_enumerators("TIBERIANDAWN") == wanted:
        raise SystemExit(
            "prepare_radio: the Tiberian Dawn enum matches -- the twins are not "
            "supposed to; this asserts the wrong game's source")

    # The message table: bound at RADIO_COUNT, 34 strings, one per slot.
    source = strip_comments(cpp.read_text(errors="replace"))
    body = re.search(r"RadioClass::Messages\[RADIO_COUNT\] = \{(.*?)\};", source,
                     re.S)
    if body is None:
        raise SystemExit(
            "prepare_radio: the message table initialiser is missing")
    strings = re.findall(r'"([^"]*)"', body.group(1))
    if len(strings) != 34:
        raise SystemExit(
            "prepare_radio: the table spells %d strings, Red Alert's "
            "initialiser spells 34 (one per slot)" % len(strings))
    if strings[0] != "static (no message)":
        raise SystemExit(
            "prepare_radio: the first message is %r -- Tiberian Dawn spells "
            "'hisssss'" % strings[0])
    for want in RA_STRINGS:
        if want not in strings:
            raise SystemExit(
                "prepare_radio: the Red Alert string %r is gone" % want)
    for bad in TD_ONLY[4:]:
        if bad in strings:
            raise SystemExit(
                "prepare_radio: the Tiberian Dawn combat string %r is present"
                % bad)

    # The module's own members are still there.
    for marker in MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_radio: %r is missing from the source" % marker)

    # The stub carries the closure, and not the other twin's.
    stub_body = strip_comments(stub_text)
    for want in CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(want), stub_body):
            raise SystemExit(
                "prepare_radio: the stub no longer carries %s" % want)
    for bad in TD_ONLY:
        if bad in stub_body or bad in source:
            raise SystemExit(
                "prepare_radio: the Tiberian Dawn twin's %r is present, which "
                "this unit does not reach" % bad)

    # `CHEAT_KEYS` is defined nowhere, so `MonoClass`/`Debug_Dump` must not reach
    # the translation unit -- the same check that proved the module migratable.
    live = preprocess(cpp)
    for gone in ("MonoClass", "Debug_Dump"):
        if re.search(r"\b%s\b" % gone, live):
            raise SystemExit(
                "prepare_radio: `%s` reached the translation unit -- the "
                "CHEAT_KEYS block is live and the closure does not carry it"
                % gone)

    # The shipped header keeps Red Alert's three-deep history, not the twin's
    # single `LastMessage`.
    hsource = strip_comments(header.read_text(errors="replace"))
    if not re.search(r"RadioMessageType\s+Old\[3\];", hsource):
        raise SystemExit(
            "prepare_radio: the shipped `RadioMessageType Old[3];` field is gone")
    if "LastMessage" in hsource:
        raise SystemExit(
            "prepare_radio: the header carries Tiberian Dawn's `LastMessage`")
    for want in HEADER_CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(want), hsource):
            raise SystemExit(
                "prepare_radio: the header no longer carries %s" % want)

    # The globals and the two pointer fixups are defined once, outside the
    # translated unit.
    stub_cpp = strip_comments((root / "radiostub.cpp").read_text())
    for want in ("GameActive", "LParam", "RadioClass::Code_Pointers",
                 "RadioClass::Decode_Pointers"):
        if not re.search(r"\b%s\b" % re.escape(want), stub_cpp):
            raise SystemExit(
                "prepare_radio: radiostub.cpp does not define %s" % want)

    for name in ("radio.cpp", "radiostub.cpp"):
        compile_extraction(root, name)

    print("prepare_radio: function.h routed at the closure stub; 0 errors; "
          "enum %d names == REDALERT/DEFINES.H (RADIO_COUNT=34, 34 strings); "
          "Old[3] history; TD's LastMessage/35-slot table absent"
          % len(wanted))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
