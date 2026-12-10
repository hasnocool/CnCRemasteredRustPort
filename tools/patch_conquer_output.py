#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/CONQUER.CPP.
Hoists ObjectClass fields into the flattened Techno/Foot/leaf structs,
defines every suffixed LazyCell global the translation references
(storage, type/house tables, palettes, heaps), supplies the stub TU's
free functions (Init_Game/Select_Game recorders, shape/VQ/win32
queries, As_Object, DLL intercepts) and HouseTypeClass::From_Name /
HouseClass::As_Pointer with the conquerstub.cpp semantics.
Usage: patch_conquer_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def fail(m): print(f"patch_conquer: {m}", file=sys.stderr); raise SystemExit(1)
def struct_body(text, name):
    m = re.search(rf"pub struct {name} \{{", text)
    if not m: fail(f"struct {name} missing")
    b = m.end()-1; d = 0
    for i in range(b, len(text)):
        if text[i]=='{': d+=1
        elif text[i]=='}':
            d-=1
            if d==0: return text[b+1:i]
    fail("unterminated")
def field_lines(body):
    out=[]
    for line in body.splitlines():
        mm=re.match(r"\s*(pub\s+)?(\w+)\s*:", line)
        if mm: out.append((mm.group(2), line.strip().rstrip(",")))
    return out
def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()
    for n in ["pub struct ObjectClass", "Main_Game_145", "KN_To_Facing_183", "Session_75", "CurrentObject_67"]:
        if n not in text: fail(f"missing marker {n}")
    obj_fields = [ln for _, ln in field_lines(struct_body(text, "ObjectClass"))]
    for derived in ["TechnoClass", "FootClass", "BuildingClass", "UnitClass", "VesselClass", "InfantryClass", "AircraftClass"]:
        marker = f"pub struct {derived} {{"
        at = text.index(marker) + len(marker)
        # skip if fields already present (empty structs have no newline body)
        text = text[:at] + "\n    " + ",\n    ".join(obj_fields) + ",\n" + text[at:]
    tech_fields = [ln for _, ln in field_lines(struct_body(text, "TechnoTypeClass"))]
    for derived in ["UnitTypeClass", "VesselTypeClass", "BuildingTypeClass", "InfantryTypeClass", "AircraftTypeClass"]:
        marker = f"pub struct {derived} {{"
        at = text.index(marker) + len(marker)
        text = text[:at] + "\n    " + ",\n    ".join(tech_fields) + ",\n" + text[at:]
    # derived -> ObjectClass casts cpp2rust dropped
    text, n1 = re.subn(r"(ObjectClass::\w+\()&raw mut \(\*(\w+)\)([,)])", r"\1&raw mut (*\2) as *mut ObjectClass\3", text)
    text, n2 = re.subn(r"(ObjectClass::\w+\()&raw const \(\*(\w+)\)([,)])", r"\1&raw const (*\2) as *const ObjectClass\3", text)
    text, n3 = re.subn(r"(TargetClass::construct_2\(&raw mut \w+, \w+)(\)\s*[,;])", r"\1 as *const ObjectClass\2", text)
    text, n4 = re.subn(r"(SidebarClass::Scroll\(\s*&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Map_79\)\))([,\n])", r"\1 as *mut SidebarClass\2", text)
    for tn, en in [("UnitTypeClass", "UnitType"), ("VesselTypeClass", "VesselType"), ("BuildingTypeClass", "StructType"), ("InfantryTypeClass", "InfantryType"), ("AircraftTypeClass", "AircraftType")]:
        pat = f"return (unsafe {{ {tn}::As_Reference(((id) as {en})) }});"
        rep = f"return (unsafe {{ {tn}::As_Reference(((id) as {en})) as *const TechnoTypeClass }});"
        if pat not in text: fail(f"Fetch cast site missing: {tn}")
        text = text.replace(pat, rep)
    text, n5 = re.subn(r"(MFCD::construct\(.*?\)\s*;)\s*__p(\s*\n\s*\};)", r"\1\n            __p as *mut MixFileClass\2", text, flags=re.S)
    # CrtArg string sites (sprintf %s with *const c_char args)
    text = text.replace("(basename).into()", "cnc_conquer_crt_str(basename)")
    text = text.replace("(base).into()", "cnc_conquer_crt_str(base)")
    text = text.replace("(name).into()", "cnc_conquer_crt_str(name as *const c_char)")
    text, n6 = re.subn(r"\(\(\*std::cell::LazyCell::force_mut\(&mut \*&\s*raw mut Theaters_136\)\)\s*\[\(theater\) as usize\]\s*\.Root\)\s*\.into\(\)",
                       r"cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_136))[(theater) as usize].Root))", text)
    text, n7 = re.subn(r"\((unsafe \{\s*IPXManagerClass::Connection_Name\(.*?\)\s*\})\)\s*\.into\(\)",
                       r"cnc_conquer_crt_str(\1)", text, flags=re.S)
    text = text.rstrip() + APPEND
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_conquer: {src} -> {dst} ok")

APPEND = r'''
// ---- globals storage, tables, stub-TU free functions (patch-restored) ----
pub static mut CNC_InitGame_Result: i32 = 1;
pub static mut CNC_SelectGame_Count: i32 = 0;
pub static mut CNC_Rec_GlyphDebug_Plain: i32 = 0;
pub static mut CNC_Rec_PlayMovieGlyphX_Plain: i32 = 0;
pub static mut CNC_Rec_QueueAI_Plain: i32 = 0;
pub static mut CNC_Rec_SoundCallback_Plain: i32 = 0;
pub static mut CNC_Rec_SpeakAI_Plain: i32 = 0;
pub static mut CNC_Rec_DLLDraw_Plain: i32 = 0;
pub static mut CNC_Rec_MonoCursor_Plain: i32 = 0;
pub static mut CNC_Rec_Bench_Plain: i32 = 0;
pub static mut CNC_HouseTypeTable_Rust: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<HouseTypeClass>() }));
macro_rules! cnc_lazy_zeroed { ($name:ident, $t:ty) => {
    pub static mut $name: std::cell::LazyCell<$t> =
        std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<$t>() });
} }
cnc_lazy_zeroed!(AllowVoice_111, bool);
cnc_lazy_zeroed!(BlackColor_58, RGBClass);
cnc_lazy_zeroed!(BlackPalette_57, PaletteClass);
cnc_lazy_zeroed!(Buildings_68, BuildingHeap);
cnc_lazy_zeroed!(CNC_AircraftTypeTable_65, [AircraftTypeClass; 7]);
cnc_lazy_zeroed!(CNC_BuildingTypeTable_63, [BuildingTypeClass; 44]);
cnc_lazy_zeroed!(CNC_InfantryTypeTable_64, [InfantryTypeClass; 24]);
cnc_lazy_zeroed!(CNC_Rec_CenterMap_31, i32);
cnc_lazy_zeroed!(CNC_Rec_FlagRedraw_32, i32);
cnc_lazy_zeroed!(CNC_Rec_HelpText_34, i32);
cnc_lazy_zeroed!(CNC_Rec_Mark_52, i32);
cnc_lazy_zeroed!(CNC_Rec_MouseErase_47, i32);
cnc_lazy_zeroed!(CNC_Rec_OutListAdd_33, i32);
cnc_lazy_zeroed!(CNC_Rec_PaletteSet_36, i32);
cnc_lazy_zeroed!(CNC_Rec_PrevNext_51, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordRead_43, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordWrite_42, i32);
cnc_lazy_zeroed!(CNC_Rec_ScrollMap_35, i32);
cnc_lazy_zeroed!(CNC_Rec_Select_29, i32);
cnc_lazy_zeroed!(CNC_Rec_SelectThese_49, i32);
cnc_lazy_zeroed!(CNC_Rec_SetTactical_48, i32);
cnc_lazy_zeroed!(CNC_Rec_SidebarScroll_50, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeAI_38, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeStop_37, i32);
cnc_lazy_zeroed!(CNC_Rec_Unselect_30, i32);
cnc_lazy_zeroed!(CNC_HouseTable_60, [HouseClass; 20]);
cnc_lazy_zeroed!(CNC_UnitTypeTable_61, [UnitTypeClass; 14]);
cnc_lazy_zeroed!(CNC_VesselTypeTable_62, [VesselTypeClass; 5]);
cnc_lazy_zeroed!(ChronalVortex_84, VortexClass);
cnc_lazy_zeroed!(ConnectionLost_119, bool);
cnc_lazy_zeroed!(CurrentObject_67, ObjectVector);
cnc_lazy_zeroed!(DDEServer_85, DDEClass);
cnc_lazy_zeroed!(Debug_Check_Map_114, bool);
cnc_lazy_zeroed!(Debug_Flag_112, bool);
cnc_lazy_zeroed!(Debug_Map_113, bool);
cnc_lazy_zeroed!(Debug_Rotate_115, bool);
cnc_lazy_zeroed!(Debug_Trap_Check_Heap_116, bool);
cnc_lazy_zeroed!(FadingShade_78, *const c_void);
cnc_lazy_zeroed!(FastKey_128, i32);
cnc_lazy_zeroed!(FormMaxSpeed_135, SpeedType);
cnc_lazy_zeroed!(FormMove_133, u64);
cnc_lazy_zeroed!(FormSpeed_134, SpeedType);
cnc_lazy_zeroed!(Frame_123, u64);
cnc_lazy_zeroed!(FrameTimer_125, i32);
cnc_lazy_zeroed!(GamePalette_55, PaletteClass);
cnc_lazy_zeroed!(GameStatisticsPacketSent_117, bool);
cnc_lazy_zeroed!(GeneralMix_130, *mut MixFileClass);
cnc_lazy_zeroed!(HidPage_96, GraphicBufferClass);
cnc_lazy_zeroed!(HiddenPage_97, GraphicBufferClass);
cnc_lazy_zeroed!(InGamePalette_56, PaletteClass);
cnc_lazy_zeroed!(Infantry_71, InfantryHeap);
cnc_lazy_zeroed!(Aircraft_72, AircraftHeap);
cnc_lazy_zeroed!(Ipx_88, IPXManagerClass);
cnc_lazy_zeroed!(IsVQ640_121, bool);
cnc_lazy_zeroed!(Keyboard_89, *mut WWKeyboardClass);
cnc_lazy_zeroed!(Layer_76, [LayerClass; 4]);
cnc_lazy_zeroed!(LogicPage_95, *mut GraphicBufferClass);
cnc_lazy_zeroed!(Logic_91, LogicClass);
cnc_lazy_zeroed!(MainMix_132, *mut MixFileClass);
cnc_lazy_zeroed!(Map_79, DisplayClass);
cnc_lazy_zeroed!(MoviesMix_129, *mut MixFileClass);
cnc_lazy_zeroed!(Options_81, OptionsClass);
cnc_lazy_zeroed!(OutList_73, EventVector);
cnc_lazy_zeroed!(PacketLater_118, *mut c_void);
cnc_lazy_zeroed!(PlayerLoses_108, bool);
cnc_lazy_zeroed!(PlayerPtr_94, *mut HouseClass);
cnc_lazy_zeroed!(PlayerRestarts_109, bool);
cnc_lazy_zeroed!(PlayerWins_107, bool);
cnc_lazy_zeroed!(RunningAsDLL_103, bool);
cnc_lazy_zeroed!(SampleType_122, i32);
cnc_lazy_zeroed!(Scen_83, ScenarioClass);
cnc_lazy_zeroed!(ScenarioInit_104, i32);
cnc_lazy_zeroed!(Score_92, ScoreClass);
cnc_lazy_zeroed!(ScoreMix_131, *mut MixFileClass);
cnc_lazy_zeroed!(Session_75, SessionClass);
cnc_lazy_zeroed!(SpareTicks_126, i32);
cnc_lazy_zeroed!(SpawnedFromWChat_120, bool);
cnc_lazy_zeroed!(Special_82, SpecialClass);
cnc_lazy_zeroed!(SpecialDialog_127, SpecialDialogType);
cnc_lazy_zeroed!(SpecialGhost_77, *const c_void);
cnc_lazy_zeroed!(SysMemPage_99, GraphicBufferClass);
cnc_lazy_zeroed!(TeamFormData_93, [TeamFormDataStruct; 20]);
cnc_lazy_zeroed!(Theme_80, ThemeClass);
cnc_lazy_zeroed!(TickCount_124, u64);
cnc_lazy_zeroed!(TimeQuake_110, bool);
cnc_lazy_zeroed!(Units_69, UnitHeap);
cnc_lazy_zeroed!(VQ640_100, GraphicBufferClass);
cnc_lazy_zeroed!(Vessels_70, VesselHeap);
cnc_lazy_zeroed!(VisiblePage_98, GraphicBufferClass);
cnc_lazy_zeroed!(WWMouse_90, *mut WWMouseClass);
cnc_lazy_zeroed!(WindowList_102, [[i32; 4]; 9]);
cnc_lazy_zeroed!(Winsock_86, TcpipManagerClass);
cnc_lazy_zeroed!(_ShapeBuffer_101, *mut u8);
pub static mut GameActive_105: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut GameInFocus_106: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut SourceName_137: std::cell::LazyCell<[*const c_char; 5]> = std::cell::LazyCell::new(|| [
    b"North\0".as_ptr() as *const c_char, b"East\0".as_ptr() as *const c_char,
    b"South\0".as_ptr() as *const c_char, b"West\0".as_ptr() as *const c_char,
    b"Air\0".as_ptr() as *const c_char,
]);
pub static mut CrateNames_138: std::cell::LazyCell<[*const c_char; 18]> = std::cell::LazyCell::new(|| [
    b"Money\0".as_ptr() as *const c_char, b"Unit\0".as_ptr() as *const c_char,
    b"ParaBomb\0".as_ptr() as *const c_char, b"HealBase\0".as_ptr() as *const c_char,
    b"Cloak\0".as_ptr() as *const c_char, b"Explosion\0".as_ptr() as *const c_char,
    b"Napalm\0".as_ptr() as *const c_char, b"Squad\0".as_ptr() as *const c_char,
    b"Darkness\0".as_ptr() as *const c_char, b"Reveal\0".as_ptr() as *const c_char,
    b"Sonar\0".as_ptr() as *const c_char, b"Armor\0".as_ptr() as *const c_char,
    b"Speed\0".as_ptr() as *const c_char, b"Firepower\0".as_ptr() as *const c_char,
    b"ICBM\0".as_ptr() as *const c_char, b"TimeQuake\0".as_ptr() as *const c_char,
    b"Invulnerability\0".as_ptr() as *const c_char, b"ChronalVortex\0".as_ptr() as *const c_char,
]);
pub static mut Theaters_136: std::cell::LazyCell<[TheaterDataType; 3]> = std::cell::LazyCell::new(|| [
    TheaterDataType { Name: b"TEMPERATE\0".as_ptr() as *const c_char, Root: b"TEMPERAT\0".as_ptr() as *const c_char, Suffix: b"TEM\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"SNOW\0".as_ptr() as *const c_char, Root: b"SNOW\0".as_ptr() as *const c_char, Suffix: b"SNO\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"INTERIOR\0".as_ptr() as *const c_char, Root: b"INTERIOR\0".as_ptr() as *const c_char, Suffix: b"INT\0".as_ptr() as *const c_char },
]);
pub static mut VQName_139: std::cell::LazyCell<[*const c_char; 124]> = std::cell::LazyCell::new(|| [
        b"AAGUN\0".as_ptr() as *const c_char,
        b"MIG\0".as_ptr() as *const c_char,
        b"SFROZEN\0".as_ptr() as *const c_char,
        b"AIRFIELD\0".as_ptr() as *const c_char,
        b"BATTLE\0".as_ptr() as *const c_char,
        b"BMAP\0".as_ptr() as *const c_char,
        b"BOMBRUN\0".as_ptr() as *const c_char,
        b"DPTHCHRG\0".as_ptr() as *const c_char,
        b"GRVESTNE\0".as_ptr() as *const c_char,
        b"MONTPASS\0".as_ptr() as *const c_char,
        b"MTNKFACT\0".as_ptr() as *const c_char,
        b"CRONTEST\0".as_ptr() as *const c_char,
        b"OILDRUM\0".as_ptr() as *const c_char,
        b"ALLIEND\0".as_ptr() as *const c_char,
        b"RADRRAID\0".as_ptr() as *const c_char,
        b"SHIPYARD\0".as_ptr() as *const c_char,
        b"SHORBOMB\0".as_ptr() as *const c_char,
        b"SITDUCK\0".as_ptr() as *const c_char,
        b"SLNTSRVC\0".as_ptr() as *const c_char,
        b"SNOWBASE\0".as_ptr() as *const c_char,
        b"EXECUTE\0".as_ptr() as *const c_char,
        b"REDINTRO\0".as_ptr() as *const c_char,
        b"NUKESTOK\0".as_ptr() as *const c_char,
        b"V2ROCKET\0".as_ptr() as *const c_char,
        b"SEARCH\0".as_ptr() as *const c_char,
        b"BINOC\0".as_ptr() as *const c_char,
        b"ELEVATOR\0".as_ptr() as *const c_char,
        b"FROZEN\0".as_ptr() as *const c_char,
        b"MCV\0".as_ptr() as *const c_char,
        b"SHIPSINK\0".as_ptr() as *const c_char,
        b"SOVMCV\0".as_ptr() as *const c_char,
        b"TRINITY\0".as_ptr() as *const c_char,
        b"ALLYMORF\0".as_ptr() as *const c_char,
        b"APCESCPE\0".as_ptr() as *const c_char,
        b"BRDGTILT\0".as_ptr() as *const c_char,
        b"CRONFAIL\0".as_ptr() as *const c_char,
        b"STRAFE\0".as_ptr() as *const c_char,
        b"DESTROYR\0".as_ptr() as *const c_char,
        b"DOUBLE\0".as_ptr() as *const c_char,
        b"FLARE\0".as_ptr() as *const c_char,
        b"SNSTRAFE\0".as_ptr() as *const c_char,
        b"LANDING\0".as_ptr() as *const c_char,
        b"ONTHPRWL\0".as_ptr() as *const c_char,
        b"OVERRUN\0".as_ptr() as *const c_char,
        b"SNOWBOMB\0".as_ptr() as *const c_char,
        b"SOVCEMET\0".as_ptr() as *const c_char,
        b"TAKE_OFF\0".as_ptr() as *const c_char,
        b"TESLA\0".as_ptr() as *const c_char,
        b"SOVIET8\0".as_ptr() as *const c_char,
        b"SPOTTER\0".as_ptr() as *const c_char,
        b"ALLY1\0".as_ptr() as *const c_char,
        b"ALLY2\0".as_ptr() as *const c_char,
        b"ALLY4\0".as_ptr() as *const c_char,
        b"SOVFINAL\0".as_ptr() as *const c_char,
        b"ASSESS\0".as_ptr() as *const c_char,
        b"SOVIET10\0".as_ptr() as *const c_char,
        b"DUD\0".as_ptr() as *const c_char,
        b"MCV_LAND\0".as_ptr() as *const c_char,
        b"MCVBRDGE\0".as_ptr() as *const c_char,
        b"PERISCOP\0".as_ptr() as *const c_char,
        b"SHORBOM1\0".as_ptr() as *const c_char,
        b"SHORBOM2\0".as_ptr() as *const c_char,
        b"SOVBATL\0".as_ptr() as *const c_char,
        b"SOVTSTAR\0".as_ptr() as *const c_char,
        b"AFTRMATH\0".as_ptr() as *const c_char,
        b"SOVIET11\0".as_ptr() as *const c_char,
        b"MASASSLT\0".as_ptr() as *const c_char,
        b"ENGLISH\0".as_ptr() as *const c_char,
        b"SOVIET1\0".as_ptr() as *const c_char,
        b"SOVIET2\0".as_ptr() as *const c_char,
        b"SOVIET3\0".as_ptr() as *const c_char,
        b"SOVIET4\0".as_ptr() as *const c_char,
        b"SOVIET5\0".as_ptr() as *const c_char,
        b"SOVIET6\0".as_ptr() as *const c_char,
        b"SOVIET7\0".as_ptr() as *const c_char,
        b"PROLOG\0".as_ptr() as *const c_char,
        b"AVERTED\0".as_ptr() as *const c_char,
        b"COUNTDWN\0".as_ptr() as *const c_char,
        b"MOVINGIN\0".as_ptr() as *const c_char,
        b"ALLY10\0".as_ptr() as *const c_char,
        b"ALLY12\0".as_ptr() as *const c_char,
        b"ALLY5\0".as_ptr() as *const c_char,
        b"ALLY6\0".as_ptr() as *const c_char,
        b"ALLY8\0".as_ptr() as *const c_char,
        b"TANYA1\0".as_ptr() as *const c_char,
        b"TANYA2\0".as_ptr() as *const c_char,
        b"ALLY10B\0".as_ptr() as *const c_char,
        b"ALLY11\0".as_ptr() as *const c_char,
        b"ALLY14\0".as_ptr() as *const c_char,
        b"ALLY9\0".as_ptr() as *const c_char,
        b"SPY\0".as_ptr() as *const c_char,
        b"TOOFAR\0".as_ptr() as *const c_char,
        b"SOVIET12\0".as_ptr() as *const c_char,
        b"SOVIET13\0".as_ptr() as *const c_char,
        b"SOVIET9\0".as_ptr() as *const c_char,
        b"BEACHEAD\0".as_ptr() as *const c_char,
        b"SOVIET14\0".as_ptr() as *const c_char,
        b"SIZZLE\0".as_ptr() as *const c_char,
        b"SIZZLE2\0".as_ptr() as *const c_char,
        b"ANTEND\0".as_ptr() as *const c_char,
        b"ANTINTRO\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED1\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED2\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED3\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED4\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED5\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED6\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED7\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED8\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED9\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED10\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET1\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET2\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET3\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET4\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET5\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET6\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET7\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET8\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET9\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET10\0".as_ptr() as *const c_char,
        b"RETALIATION_WINA\0".as_ptr() as *const c_char,
        b"RETALIATION_WINS\0".as_ptr() as *const c_char,
        b"RETALIATION_ANTS\0".as_ptr() as *const c_char
]);
pub unsafe fn cnc_conquer_tables_init() {
    let units = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_61);
    for i in 0..14 { (*units)[i].IType = i as i32; (*units)[i].IRTTI = RTTIType_RTTI_UNITTYPE; (*units)[i].Type = i as UnitType; }
    let vessels = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VesselTypeTable_62);
    for i in 0..5 { (*vessels)[i].IType = i as i32; (*vessels)[i].IRTTI = RTTIType_RTTI_VESSELTYPE; (*vessels)[i].Type = i as VesselType; }
    let buildings = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_63);
    for i in 0..44 { (*buildings)[i].IType = i as i32; (*buildings)[i].IRTTI = RTTIType_RTTI_BUILDINGTYPE; (*buildings)[i].Type = i as StructType; }
    let infantry = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_64);
    for i in 0..24 { (*infantry)[i].IType = i as i32; (*infantry)[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; (*infantry)[i].Type = i as InfantryType; }
    let aircraft = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_65);
    for i in 0..7 { (*aircraft)[i].IType = i as i32; (*aircraft)[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; (*aircraft)[i].Type = i as AircraftType; }
    let htypes = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypeTable_Rust);
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_60);
    for i in 0..20 {
        (*htypes)[i].House = i as HousesType;
        (*houses)[i].Class = &raw mut (*htypes)[i];
    }
    let allow = std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111);
    *allow = true;
}
impl HouseTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> HousesType {
        if name.is_null() { return HousesType_HOUSE_NONE; }
        let names: [&[u8]; 20] = [b"Spain\0", b"Greece\0", b"USSR\0", b"England\0", b"Ukraine\0", b"Germany\0", b"France\0", b"Turkey\0", b"Good\0", b"Bad\0", b"Neutral\0", b"JP\0", b"Multi1\0", b"Multi2\0", b"Multi3\0", b"Multi4\0", b"Multi5\0", b"Multi6\0", b"Multi7\0", b"Multi8\0"];
        for i in 0..20 {
            if stricmp_0(name, names[i].as_ptr() as *const c_char) == 0 { return i as HousesType; }
        }
        HousesType_HOUSE_NONE
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_60);
        &raw mut (*houses)[h as usize]
    }
}
pub unsafe fn cnc_conquer_crt_str(p: *const c_char) -> CrtArg { CrtArg::Str(p) }
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst;
    while *d != 0 { d = d.add(1); }
    let mut s = src;
    while *s != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0;
    dst
}
pub unsafe fn Get_Shape_Header_Data_214(ptr: *mut c_void) -> *mut c_void { ptr }
pub unsafe fn As_Object_240(target: i64) -> *mut ObjectClass {
    let cur = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67);
    for i in 0..(*cur).N {
        let o = (*cur).P[i as usize];
        if !o.is_null() && (*o).TargetValue == target { return o; }
    }
    macro_rules! scan { ($heap:ident, $t:ty) => {{
        let heap = std::cell::LazyCell::force_mut(&mut *&raw mut $heap);
        for i in 0..(*heap).ActiveCount {
            let o: *mut $t = (*heap).P[i as usize];
            if !o.is_null() && (*o).TargetValue == target { return o as *mut ObjectClass; }
        }
    }} }
    scan!(Units_69, UnitClass);
    scan!(Vessels_70, VesselClass);
    scan!(Infantry_71, InfantryClass);
    scan!(Aircraft_72, AircraftClass);
    scan!(Buildings_68, BuildingClass);
    std::ptr::null_mut()
}
pub unsafe fn Init_Game_147(_argc: i32, _argv: *mut *mut c_char) -> bool { CNC_InitGame_Result != 0 }
pub unsafe fn Select_Game_148(_fade: bool) -> bool {
    if CNC_SelectGame_Count > 0 { CNC_SelectGame_Count -= 1; return true; }
    false
}
pub unsafe fn Hide_Mouse_149() {}
pub unsafe fn Show_Mouse_150() {}
pub unsafe fn Register_Game_Start_Time_151() {}
pub unsafe fn Special_Dialog_153() {}
pub unsafe fn Surrender_Dialog_154(_txt: i32) -> bool { false }
pub unsafe fn Send_Statistics_Packet_155() {}
pub unsafe fn Spawn_WChat_156(_can_launch: bool) -> bool { false }
pub unsafe fn Queue_Options_161() {}
pub unsafe fn Text_String_165(_txt: i32) -> *const c_char { b"\0".as_ptr() as *const c_char }
pub unsafe fn BStart_172(_bench: i32) { CNC_Rec_Bench_Plain += 1; }
pub unsafe fn BEnd_173(_bench: i32) { CNC_Rec_Bench_Plain += 1; }
pub unsafe fn Sound_Callback_175() { CNC_Rec_SoundCallback_Plain += 1; }
pub unsafe fn Speak_AI_176() { CNC_Rec_SpeakAI_Plain += 1; }
pub unsafe fn Mono_Set_Cursor_185(_x: i32, _y: i32) { CNC_Rec_MonoCursor_Plain += 1; }
pub unsafe fn Check_For_Focus_Loss_186() {}
pub unsafe fn Reallocate_Big_Shape_Buffer_187() {}
pub unsafe fn Queue_AI_189() { CNC_Rec_QueueAI_Plain += 1; }
pub unsafe fn Register_Game_End_Time_190() {}
pub unsafe fn Do_Win_191() {}
pub unsafe fn Do_Lose_192() {}
pub unsafe fn Do_Restart_193() {}
pub unsafe fn Play_Movie_GlyphX_201(_name: *const c_char, _theme: ThemeType, _immediate: bool) { CNC_Rec_PlayMovieGlyphX_Plain += 1; }
pub unsafe fn GlyphX_Debug_Print_203(_txt: *const c_char) { CNC_Rec_GlyphDebug_Plain += 1; }
pub unsafe fn Get_Build_Frame_Width_210(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Height_211(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Count_212(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Build_Frame_213(_shapefile: *const c_void, _shapenum: i32, _buffer: *mut c_void) -> u64 { 0 }
pub unsafe fn DLL_Draw_Intercept_216(_shape_number: i32, _x: i32, _y: i32, _width: i32, _height: i32, _flags: i32, _object: *const ObjectClass, _rotation: DirType, _scale: i64, _shape_file_name: *const c_char, _override_owner: c_char) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn DLL_Draw_Pip_Intercept_220(_object: *const ObjectClass, _pip: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn Buffer_Frame_To_Page_222(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _fadingdata: *const c_void, _ghostdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_223(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _fadingdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_224(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_225(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _ghostdata: *const c_void, _predoffset: i32) {}
pub unsafe fn GetVolumeInformation_233(_root: *const c_char, _volume_name: *mut c_char, _size: u64, _serial: *mut u64, _max_len: *mut u64, _flags: *mut u64, _fs_name: *mut c_char, _fs_size: u64) -> i32 { 0 }
pub unsafe fn CreateFile_234(_name: *const c_char, _access: u64, _share: u64, _sec: *mut c_void, _disp: u64, _attr: u64, _tmpl: *mut c_void) -> *mut c_void { (-1_isize) as *mut c_void }
pub unsafe fn CloseHandle_235(_h: *mut c_void) -> i32 { 1 }
pub unsafe fn GetLastError_236() -> u64 { 0 }
'''

if __name__ == "__main__":
    main()
