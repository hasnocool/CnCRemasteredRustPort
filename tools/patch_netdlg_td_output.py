#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn NETDLG.CPP translation.

Usage: patch_netdlg_td_output.py IN.rs OUT.rs

The TD unit is live (2733 own live lines, measured --defines shipped):
Init/Shutdown_Network, Process_Global_Packet, Destroy_Connection,
Remote/Server/Client_Remote_Connect, Net_Join/New/Fake dialogs,
Compute_Name_CRC, Net_Reconnect_Dialog, Wait_For_Focus. The closure
(cpp/extracted/netdlg_td/netdlgstub_td.h) is translated with the unit.

Fixes (every replacement asserted):

1. **RedrawType dedup.** Each of the four dialogs declares its own
   local `RedrawType` enum with different values; the translator
   hoists all four to file scope. Blocks 2-4 (and the references in
   the owning dialog body, which precedes each block) are renamed
   `RedrawType_2`/`RedrawType_3`/`RedrawType_4`.
2. **Gadget base flattening.** cpp2rust emits only each derived
   class's own fields and drops the base constructors. The shipped
   base prefixes (Gadget, then Control's ID/Peer, then Toggle's) are
   restored ahead of the owned fields, and every derived constructor
   gets its shipped base-initialiser call back.
3. **Flattened base casts.** Every call whose receiver is a derived
   local but whose impl is a base class (`Add_Tail`, `Zap`,
   `Clear_Focus`, `Flag_To_Redraw`, `Turn_On`/`Turn_Off`, the
   ListClass surface on a ColorListClass, the `commands` head
   assignments) is spelled with the cast the flattened layout needs.
4. **snprintf routing.** The two stub `snprintf` sites route to the
   crate helper `crate::cnc_snprintf`.
5. **Union overlays.** The stub declares the shipped overlays
   (DEFINES.H/SESSION.H); cpp2rust emits each as a named union
   field. `GlobalPacketType`'s union type is renamed
   `GlobalPacketUnion`, its field `U`, and every `.anon_N.`
   access follows. `NodeNameType`'s union type is renamed
   `NodeNameUnion`, its field `U`, and every access through
   Game/Player/Chat follows (`.U.Game.`/`.U.Player.`/`.U.Chat.`).
6. **CRC width.** Win32 `unsigned long` is 32-bit: `Add_CRC` and
   `Compute_Name_CRC` become u32 (the stub pins NameCRC to
   uint32_t; the byte conversion truncates the sign-extended
   char to u32, matching Win32 `(unsigned long)(signed char)`).
"""
import re
import sys
from pathlib import Path

GADGET_FIELDS = (
    "    pub X: i32,\n"
    "    pub Y: i32,\n"
    "    pub Width: i32,\n"
    "    pub Height: i32,\n"
    "    pub Flags: u32,\n"
    "    pub IsToRepaint: u32,\n"
    "    pub IsSticky: u32,\n"
    "    pub IsDisabled: u32,\n"
    "    pub Next: *mut GadgetClass,\n"
    "    pub Prev: *mut GadgetClass,\n"
    "    pub CNC_Kind: i32,\n"
    "    pub CNC_DrawAllCalls: i32,\n"
    "    pub CNC_FlagRedrawCalls: i32,\n"
)
CONTROL_FIELDS = GADGET_FIELDS + (
    "    pub ID: u32,\n"
    "    pub Peer: *mut GadgetClass,\n"
)
TOGGLE_FIELDS = CONTROL_FIELDS + (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
)
TEXTBUTTON_FIELDS = TOGGLE_FIELDS + (
    "    pub TextID: i32,\n"
    "    pub String: *const c_char,\n"
    "    pub PrintFlags: u16,\n"
    "    pub IsBlackBorder: u32,\n"
)
EDIT_FIELDS = CONTROL_FIELDS + (
    "    pub String: *mut c_char,\n"
    "    pub MaxLength: i32,\n"
    "    pub Length: i32,\n"
    "    pub Color: i32,\n"
    "    pub TextFlags: u16,\n"
    "    pub EditFlags: EditClass_EditStyle,\n"
    "    pub IsReadOnly: i32,\n"
)
LIST_FIELDS = CONTROL_FIELDS + (
    "    pub Items: [*const c_char; 64],\n"
    "    pub ItemCount: i32,\n"
    "    pub SelectedIndex: i32,\n"
    "    pub Tabs: *const i32,\n"
    "    pub TextFlags: u16,\n"
    "    pub UpShape: *const c_void,\n"
    "    pub DownShape: *const c_void,\n"
)
COLORLIST_FIELDS = LIST_FIELDS + (
    "    pub Colors: DynamicVectorClass_char_,\n"
    "    pub Style: ColorListClass_SelectEnum,\n"
    "    pub SelectColor: i32,\n"
)
GAUGE_FIELDS = CONTROL_FIELDS + (
    "    pub MaxValue: i32,\n"
    "    pub CurValue: i32,\n"
    "    pub IsColorized: u32,\n"
)


def replace_once(text, old, new, what):
    count = text.count(old)
    if count != 1:
        raise SystemExit("patch_netdlg_td: %s occurs %d times, expected once (%s)"
                         % (what, count, old[:70]))
    return text.replace(old, new, 1)


def replace_struct(text, name, fields):
    pattern = re.compile(r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit("patch_netdlg_td: the %s struct occurs %d times, expected once"
                         % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def dedup_redraw_types(text):
    # Blocks are emitted just after their owning dialog body, in file
    # order: Join, New, Fake_New, Fake_Join. Rename blocks 2..4 and the
    # references in the region preceding each block (back to the end of
    # the previous block), which is exactly the owning dialog's span of
    # references plus intervening helpers that never name RedrawType.
    blocks = [m.start() for m in re.finditer(r"pub type RedrawType = u32;", text)]
    if len(blocks) != 4:
        raise SystemExit("patch_netdlg_td: expected 4 RedrawType blocks, found %d"
                         % len(blocks))
    # Block ends: last REDRAW_ALL const line of each block.
    ends = []
    for start in blocks:
        m = re.search(r"pub const RedrawType_REDRAW_ALL:[^\n]*\n", text[start:])
        if not m:
            raise SystemExit("patch_netdlg_td: RedrawType block without REDRAW_ALL")
        ends.append(start + m.end())
    # Expected shipped values per dialog (TD NETDLG.CPP typedefs).
    expected = (
        (("REDRAW_NONE", "0"), ("REDRAW_MESSAGE", "1"), ("REDRAW_COLORS", "2"),
         ("REDRAW_BUTTONS", "3"), ("REDRAW_BACKGROUND", "4"), ("REDRAW_ALL", "4")),
        (("REDRAW_NONE", "0"), ("REDRAW_UNIT_COUNT", "1"), ("REDRAW_MESSAGE", "2"),
         ("REDRAW_BUTTONS", "3"), ("REDRAW_BACKGROUND", "4"), ("REDRAW_ALL", "4")),
        (("REDRAW_NONE", "0"), ("REDRAW_MESSAGE", "1"), ("REDRAW_BUTTONS", "2"),
         ("REDRAW_BACKGROUND", "3"), ("REDRAW_ALL", "3")),
        (("REDRAW_NONE", "0"), ("REDRAW_MESSAGE", "1"), ("REDRAW_COLORS", "2"),
         ("REDRAW_BUTTONS", "3"), ("REDRAW_BACKGROUND", "4"), ("REDRAW_ALL", "4")),
    )
    for idx, (start, end) in enumerate(zip(blocks, ends)):
        block = text[start:end]
        for name, value in expected[idx]:
            if not re.search(r"pub const RedrawType_%s: RedrawType = %s;" % (name, value), block):
                raise SystemExit(
                    "patch_netdlg_td: RedrawType block %d missing %s = %s"
                    % (idx + 1, name, value))
    # Rename from the last block backwards. Within each step rename the
    # block first (its offsets are still valid), then the owning
    # dialog's preceding region; length changes in the region cannot
    # disturb the already-processed later blocks or the earlier ones.
    for idx in (3, 2, 1):
        suffix = "_%d" % (idx + 1)
        block = text[blocks[idx]:ends[idx]]
        block = block.replace("pub type RedrawType = u32;",
                              "pub type RedrawType%s = u32;" % suffix)
        block = re.sub(r"\bRedrawType_REDRAW_(\w+)\b",
                       r"RedrawType%s_REDRAW_\1" % suffix, block)
        block = re.sub(r": RedrawType =", ": RedrawType%s =" % suffix, block)
        text = text[:blocks[idx]] + block + text[ends[idx]:]
        region_start = ends[idx - 1]
        region_end = blocks[idx]
        region = text[region_start:region_end]
        region = re.sub(r"\bRedrawType_REDRAW_(\w+)\b",
                        r"RedrawType%s_REDRAW_\1" % suffix, region)
        region = re.sub(r": RedrawType\b", ": RedrawType%s" % suffix, region)
        text = text[:region_start] + region + text[region_end:]
    if text.count("pub type RedrawType = u32;") != 1:
        raise SystemExit("patch_netdlg_td: RedrawType dedup left duplicates")
    return text


def flatten_gadgets(text):
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "EditClass", EDIT_FIELDS)
    text = replace_struct(text, "ListClass", LIST_FIELDS)
    text = replace_struct(text, "ColorListClass", COLORLIST_FIELDS)
    text = replace_struct(text, "GaugeClass", GAUGE_FIELDS)

    # Base constructors, inserted at each derived construct's first write.
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass base constructor")
    text = replace_once(
        text,
        "        (&raw mut (*this).IsPressed).write(0_u32);",
        "        ControlClass::construct_1(this as *mut ToggleClass as *mut ControlClass,\n"
        "            id, x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).IsPressed).write(0_u32);",
        "the ToggleClass base constructor")
    # TextButtonClass has two constructors (char* and int text); both
    # call ToggleClass(id, x, y, w, h) with the shipped defaults
    # (LEFTPRESS|RIGHTPRESS = 17, not sticky).
    text, n1 = re.subn(
        r"(pub unsafe fn construct_\d+\(\n        this: \*mut Self,\n        mut id: u32,\n        mut text: [^\n]+\n        mut style: u16,\n        mut x: i32,\n        mut y: i32,\n        mut w: i32,\n        mut h: i32,\n        mut blackborder: i32,\n    \) \{\n)",
        r"\1        ToggleClass::construct_1(this as *mut TextButtonClass as *mut ToggleClass,\n            id, x, y, w, h, 17_u32, 0_i32);\n",
        text)
    if n1 != 2:
        raise SystemExit("patch_netdlg_td: TextButtonClass constructors patched %d, want 2" % n1)
    text = replace_once(
        text,
        "        (&raw mut (*this).String).write(text);\n        (&raw mut (*this).MaxLength).write(max_len);",
        "        ControlClass::construct_1(this as *mut EditClass as *mut ControlClass,\n"
        "            id as u32, x, y, w, h, 17_u32, 0_i32);\n"
        "        (&raw mut (*this).String).write(text);\n        (&raw mut (*this).MaxLength).write(max_len);",
        "the EditClass base constructor")
    text = replace_once(
        text,
        "        (&raw mut (*this).Items).write([std::ptr::null(); 64]);",
        "        ControlClass::construct_1(this as *mut ListClass as *mut ControlClass,\n"
        "            id as u32, x, y, w, h, 17_u32, 0_i32);\n"
        "        (&raw mut (*this).Items).write([std::ptr::null(); 64]);",
        "the ListClass base constructor")
    text = replace_once(
        text,
        "        (&raw mut (*this).Style).write(ColorListClass_SelectEnum_SELECT_NONE);",
        "        ListClass::construct_1(this as *mut ColorListClass as *mut ListClass,\n"
        "            id, x, y, w, h, flags, up, down);\n"
        "        (&raw mut (*this).Style).write(ColorListClass_SelectEnum_SELECT_NONE);",
        "the ColorListClass base constructor")
    text = replace_once(
        text,
        "        (&raw mut (*this).MaxValue).write(255);",
        "        ControlClass::construct_1(this as *mut GaugeClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 17_u32, 0_i32);\n"
        "        (&raw mut (*this).MaxValue).write(255);",
        "the GaugeClass base constructor")
    return text


def fix_base_calls(text):
    total = 0

    def sub(pattern, repl, what, minimum=1):
        nonlocal text, total
        text, n = re.subn(pattern, repl, text)
        if n < minimum:
            raise SystemExit("patch_netdlg_td: %s matched %d times, want >= %d"
                             % (what, n, minimum))
        total += n
        return n

    # commands head assignments.
    sub(r"commands = \(&mut (\w+) as \*mut (\w+)\);",
        r"commands = (&mut \1 as *mut \2 as *mut GadgetClass);",
        "commands assignments", 4)
    # GadgetClass receivers that are derived locals.
    sub(r"GadgetClass::Add_Tail\(&raw mut (\w+),",
        r"GadgetClass::Add_Tail((&raw mut \1 as *mut GadgetClass),",
        "Add_Tail receivers", 20)
    sub(r"GadgetClass::Zap\(&raw mut (\w+)\)",
        r"GadgetClass::Zap((&raw mut \1 as *mut GadgetClass))",
        "Zap receivers", 9)
    sub(r"GadgetClass::Clear_Focus\(&raw mut (\w+)\)",
        r"GadgetClass::Clear_Focus((&raw mut \1 as *mut GadgetClass))",
        "Clear_Focus receivers", 3)
    sub(r"GadgetClass::Flag_To_Redraw\(&raw mut (\w+)\)",
        r"GadgetClass::Flag_To_Redraw((&raw mut \1 as *mut GadgetClass))",
        "Flag_To_Redraw receivers", 5)
    sub(r"GadgetClass::Flag_To_Redraw\(&raw mut \(\*(\w+)\)\)",
        r"GadgetClass::Flag_To_Redraw((&raw mut (*\1) as *mut GadgetClass))",
        "Flag_To_Redraw deref receivers", 2)
    # `this` receivers inside derived impls (e.g. ListClass::Add_Item's
    # Flag_To_Redraw): the flattened base sits at offset 0.
    sub(r"GadgetClass::Flag_To_Redraw\(this\)",
        r"GadgetClass::Flag_To_Redraw(this as *mut GadgetClass)",
        "Flag_To_Redraw(this) receivers", 1)
    # Toggle receivers (TextButtonClass locals).
    sub(r"ToggleClass::Turn_On\(&raw mut (\w+)\)",
        r"ToggleClass::Turn_On((&raw mut \1 as *mut ToggleClass))",
        "Turn_On receivers", 2)
    sub(r"ToggleClass::Turn_Off\(&raw mut (\w+)\)",
        r"ToggleClass::Turn_Off((&raw mut \1 as *mut ToggleClass))",
        "Turn_Off receivers", 2)
    # ListClass surface on ColorListClass locals (playerlist) and on
    # `this` inside ColorListClass methods.
    sub(r"ListClass::Count\(&raw const (\w+)\)",
        r"ListClass::Count((&raw const \1 as *const ListClass))",
        "Count receivers", 3)
    sub(r"ListClass::Get_Item\(&raw const (\w+),",
        r"ListClass::Get_Item((&raw const \1 as *const ListClass),",
        "Get_Item receivers", 3)
    sub(r"ListClass::Set_Tabs\(&raw mut (\w+),",
        r"ListClass::Set_Tabs((&raw mut \1 as *mut ListClass),",
        "Set_Tabs receivers", 1)
    sub(r"(?<![A-Za-z])ListClass::Add_Item_3\(this,",
        r"ListClass::Add_Item_3(this as *mut ListClass,",
        "ColorList Add_Item base call", 1)
    sub(r"(?<![A-Za-z])ListClass::Remove_Item\(this,",
        r"ListClass::Remove_Item(this as *mut ListClass,",
        "ColorList Remove_Item base call", 1)
    # Clear_Player_List / Request_To_Join take *mut ListClass; the
    # dialogs pass their ColorListClass playerlist.
    sub(r"(Clear_Player_List_\d+)\(\(&mut playerlist as \*mut ColorListClass\)\)",
        r"\1((&mut playerlist as *mut ColorListClass as *mut ListClass))",
        "Clear_Player_List ColorList argument", 3)
    sub(r"(Clear_Player_List_\d+)\(playerlist\)",
        r"\1(playerlist as *mut ListClass)",
        "Clear_Player_List pointer argument", 1)
    sub(r"ListClass::Get_Item\(&raw const \(\*playerlist\),",
        r"ListClass::Get_Item((&raw const (*playerlist) as *const ListClass),",
        "Get_Item deref receiver", 1)
    sub(r"ListClass::Current_Index\(&raw mut playerlist\)",
        r"ListClass::Current_Index((&raw mut playerlist as *mut ListClass))",
        "Current_Index playerlist receiver", 1)
    sub(r"(?s)(Request_To_Join_\d+\((?:(?!Request_To_Join_\d+\().)*?join_index,\s*\(?\s*)&mut playerlist as \*mut ColorListClass",
        r"\1&mut playerlist as *mut ColorListClass as *mut ListClass",
        "Request_To_Join ColorList argument", 1)
    return text


def fix_crt_args(text):
    total = 0

    def sub(pattern, repl, what, minimum=1, flags=0):
        nonlocal text, total
        text, n = re.subn(pattern, repl, text, flags=flags)
        if n < minimum:
            raise SystemExit("patch_netdlg_td: %s matched %d times, want >= %d"
                             % (what, n, minimum))
        total += n
        return n

    # (p).into() -- char const *p locals.
    sub(r"\(p\)\.into\(\)", r"CrtArg::Str(p)", "(p).into() sites", 5)
    # (unsafe { Text_String_N(id) }).into()
    sub(r"\(unsafe \{ Text_String_\d+\(\d+\) \}\)\.into\(\)",
        lambda m: "CrtArg::Str(%s)" % m.group(0)[:-len(".into()")],
        "Text_String .into() sites", 10)
    # Array-field string pointers: ((*X_get_mut()).Field.as_mut_ptr()).into()
    def array_repl(m):
        fields = re.sub(r"\s+", "", m.group(2))
        return "CrtArg::Str(((*%s())%s.as_mut_ptr()))" % (m.group(1), fields)
    sub(r"\(\(\*(\w+_get_mut)\(\)\)((?:\s*\.\s*\w+)*)\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
        array_repl, "array-field .as_mut_ptr() .into() sites", 5)
    # Connection_Name multi-line blocks.
    sub(r"\(unsafe \{\s*(IPXManagerClass::Connection_Name\(\s*&raw mut \(\*Ipx_\d+_get_mut\(\)\),\s*id,\s*\))\s*\}\)\s*\.into\(\)",
        r"CrtArg::Str(unsafe { \1 })",
        "Connection_Name .into() sites", 2, flags=re.S)
    # MPlayerScenarios[ScenarioIdx] multi-line deref.
    sub(r"\(\*\(unsafe \{\s*(DynamicVectorClass_char_ptr_::operator_index_3\(.*?\)\s*)\}\)\)\s*\.into\(\)",
        r"CrtArg::Str((*(unsafe { \1 })))",
        "MPlayerScenarios .into() sites", 1, flags=re.S)
    return text

def fix_crc_and_union(text):
    # GlobalPacketType union: rename the cpp2rust union type/field
    # and every access through it.
    m = re.search(r"pub struct GlobalPacketType \{\n    pub Command: [^\n]+\n    pub Name: [^\n]+\n    pub (\w+): (\w+),\n\}", text)
    if not m or m.group(1) != m.group(2):
        raise SystemExit("patch_netdlg_td: GlobalPacketType union field not found")
    field = m.group(1)
    text = replace_once(text, "pub union %s {" % field,
                        "pub union GlobalPacketUnion {",
                        "the GlobalPacketType union definition")
    text = replace_once(text, "impl Default for %s {" % field,
                        "impl Default for GlobalPacketUnion {",
                        "the GlobalPacketType union Default impl")
    text = replace_once(text, "    pub %s: %s," % (field, field),
                        "    pub U: GlobalPacketUnion,",
                        "the GlobalPacketType union field")
    text, n = re.subn(r"\.%s\b" % field, ".U", text)
    if n == 0:
        raise SystemExit("patch_netdlg_td: no .%s accesses to rename" % field)
    if re.search(r"\b%s\b" % field, text):
        raise SystemExit("patch_netdlg_td: %s survived the union rename" % field)

    # NodeNameType union: same rename, for the Game/Player/Chat
    # overlay (SESSION.H). Accesses arrive either through the
    # cpp2rust union field (`.anon_N.Game`) or promoted bare
    # (`.Game`); route both through `.U.`, never doubling an
    # existing `.U.`.
    m = re.search(r"pub struct NodeNameType \{\n    pub Name: [^\n]+\n    pub Address: [^\n]+\n    pub (\w+): (\w+),\n\}", text)
    if not m or m.group(1) != m.group(2):
        raise SystemExit("patch_netdlg_td: NodeNameType union field not found")
    nfield = m.group(1)
    text = replace_once(text, "pub union %s {" % nfield,
                        "pub union NodeNameUnion {",
                        "the NodeNameType union definition")
    text = replace_once(text, "impl Default for %s {" % nfield,
                        "impl Default for NodeNameUnion {",
                        "the NodeNameType union Default impl")
    text = replace_once(text, "    pub %s: %s," % (nfield, nfield),
                        "    pub U: NodeNameUnion,",
                        "the NodeNameType union field")
    text, n = re.subn(r"\.%s\s*\.(Game|Player|Chat)\b" % nfield, r".U.\1", text)
    text, n2 = re.subn(r"(^|[^U])\.(Game|Player|Chat)\b", r"\1.U.\2", text)
    if n + n2 == 0:
        raise SystemExit("patch_netdlg_td: no NodeNameType union accesses to rename")
    if re.search(r"\b%s\b" % nfield, text):
        raise SystemExit("patch_netdlg_td: %s survived the NodeNameType union rename" % nfield)
    if ".U.Game" not in text or ".U.Player" not in text:
        raise SystemExit("patch_netdlg_td: NodeNameType .U.Game/.U.Player accesses missing")

    # CRC width: Win32 unsigned long is 32-bit. Rewrite the two
    # function spans in place (targeted replaces, each asserted).
    def span(pattern, transform, what):
        mm = re.search(pattern, text, re.S)
        if not mm:
            raise SystemExit("patch_netdlg_td: %s span missing" % what)
        new = transform(mm.group(0))
        if new == mm.group(0):
            raise SystemExit("patch_netdlg_td: %s span unchanged" % what)
        return text[:mm.start()] + new + text[mm.end():]

    def sub_once(span_text, old, new, what):
        if span_text.count(old) != 1:
            raise SystemExit("patch_netdlg_td: %s occurs %d times in span, want once"
                             % (what, span_text.count(old)))
        return span_text.replace(old, new, 1)

    def fix_add_crc(span_text):
        span_text = sub_once(span_text,
                             "(mut crc: *mut u64, mut val: u64)",
                             "(mut crc: *mut u32, mut val: u32)",
                             "Add_CRC signature")
        span_text = sub_once(span_text, "(2147483648_u64)", "(2147483648_u32)",
                             "Add_CRC hibit mask")
        span_text = sub_once(span_text,
                             "    (*crc) = ((((((*crc).wrapping_mul(2_u64)).wrapping_add(val)).wrapping_add((hibit as u64)))\n        as u32) as u64);",
                             "    (*crc) = (*crc).wrapping_mul(2_u32);\n    (*crc) = (*crc).wrapping_add(val);\n    (*crc) = (*crc).wrapping_add((hibit as u32));",
                             "Add_CRC shift/add body")
        return span_text

    text = span(r"pub unsafe fn Add_CRC_\d+\(mut crc: \*mut u64, mut val: u64\) \{.*?\n\}\n",
                fix_add_crc, "Add_CRC")

    def fix_compute(span_text):
        span_text = sub_once(span_text, ") -> u64 {", ") -> u32 {",
                             "Compute_Name_CRC return")
        span_text = sub_once(span_text, "let mut crc: u64 = 0_u64;",
                             "let mut crc: u32 = 0_u32;",
                             "Compute_Name_CRC accumulator")
        span_text = sub_once(span_text, "(&mut crc as *mut u64)",
                             "(&mut crc as *mut u32)",
                             "Compute_Name_CRC crc pointer")
        span_text = sub_once(span_text, "(buf[(i) as usize] as u64)",
                             "(buf[(i) as usize] as u32)",
                             "Compute_Name_CRC byte conversion")
        return span_text

    text = span(r"pub unsafe fn Compute_Name_CRC_\d+\(mut name: \*mut c_char\) -> u64 \{.*?\n\}\n",
                fix_compute, "Compute_Name_CRC")
    # NameCRC (u32) compared against the u32 return.
    text = replace_once(text, ".NameCRC as u64)", ".NameCRC)",
                        "the NameCRC comparison cast")
    return text


def assert_shape(text):
    required = (
        (r"pub unsafe fn Init_Network_\d+\(", "Init_Network missing"),
        (r"pub unsafe fn Shutdown_Network_\d+\(", "Shutdown_Network missing"),
        (r"pub unsafe fn Process_Global_Packet_\d+\(", "Process_Global_Packet missing"),
        (r"pub unsafe fn Destroy_Connection_\d+\(", "Destroy_Connection missing"),
        (r"pub unsafe fn Remote_Connect_\d+\(", "Remote_Connect missing"),
        (r"pub unsafe fn Server_Remote_Connect_\d+\(", "Server_Remote_Connect missing"),
        (r"pub unsafe fn Client_Remote_Connect_\d+\(", "Client_Remote_Connect missing"),
        (r"pub unsafe fn Net_Join_Dialog_\d+\(", "Net_Join_Dialog missing"),
        (r"pub unsafe fn Net_New_Dialog_\d+\(", "Net_New_Dialog missing"),
        (r"pub unsafe fn Net_Fake_New_Dialog_\d+\(", "Net_Fake_New_Dialog missing"),
        (r"pub unsafe fn Net_Fake_Join_Dialog_\d+\(", "Net_Fake_Join_Dialog missing"),
        (r"pub unsafe fn Compute_Name_CRC_\d+\(", "Compute_Name_CRC missing"),
        (r"pub unsafe fn Net_Reconnect_Dialog_\d+\(", "Net_Reconnect_Dialog missing"),
        (r"pub unsafe fn Wait_For_Focus_\d+\(", "Wait_For_Focus missing"),
        (r"pub unsafe fn Get_Join_Responses_\d+\(", "Get_Join_Responses missing"),
        (r"pub unsafe fn Get_NewGame_Responses_\d+\(", "Get_NewGame_Responses missing"),
        (r"pub unsafe fn Request_To_Join_\d+\(", "Request_To_Join missing"),
        (r"pub unsafe fn Send_Join_Queries_\d+\(", "Send_Join_Queries missing"),
        (r"pub struct GadgetClass \{", "GadgetClass struct missing"),
        (r"pub struct GlobalPacketType \{", "GlobalPacketType struct missing"),
        (r"pub struct NodeNameType \{", "NodeNameType struct missing"),
        (r"anon_\d+_COMMAND_AND_CONQUER: anon_\d+ = 43521;", "COMMAND_AND_CONQUER (0xAA01) missing"),
        (r"pub union anon_\d+ \{", "GlobalPacketType union missing"),
    )
    for pattern, why in required:
        if not re.search(pattern, text):
            raise SystemExit("patch_netdlg_td: %s" % why)
    if text.count("cnc_snprintf(") != 2:
        raise SystemExit("patch_netdlg_td: expected 2 cnc_snprintf sites, found %d"
                         % text.count("cnc_snprintf("))


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert_shape(text)
    text = dedup_redraw_types(text)
    text = flatten_gadgets(text)
    text = fix_base_calls(text)
    text = fix_crt_args(text)
    text = text.replace("cnc_snprintf(", "crate::cnc_snprintf(")
    text = fix_crc_and_union(text)
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_netdlg_td: a libc-qualified name survived")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_netdlg_td: braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_netdlg_td: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
