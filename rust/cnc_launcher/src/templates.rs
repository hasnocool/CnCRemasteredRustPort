//! Generated from vendor Tiberian Dawn CDATA.CPP (CnC_Remastered_Collection).
//! Source: CnC_Remastered_Collection/TIBERIANDAWN/CDATA.CPP lines 75-2770 (217 static
//! TemplateTypeClass ctor calls; TEMPLATE_CLEAR1 is constructed twice — see row 0).
//! Enum ordinals/order: TIBERIANDAWN/DEFINES.H `TemplateType` (lines 1098-1325), 216
//! entries between TEMPLATE_CLEAR1 and TEMPLATE_SHORE63; TEMPLATE_COUNT there == 216.
//! Heap-overwrite semantics: ctor-call ordinal == heap slot == enum value; the later
//! duplicate construction (line 91) overwrites the earlier (line 81) — LAST call wins.
//! Theater mask mirrors vendor THEATERF_* defines (DEFINES.H:1989-2003):
//! THEATER_DESERT=0, THEATER_JUNGLE=1, THEATER_TEMPERATE=2, THEATER_WINTER=3
//! => bit0=DESERT, bit1=JUNGLE, bit2=TEMPERATE, bit3=WINTER.

pub struct TemplateDef {
    pub enum_id: u16,
    pub ini_name: &'static str,
    pub theater_mask: u8,
    pub width: u8,
    pub height: u8,
}

pub const TEMPLATE_COUNT: usize = 216;

pub static TEMPLATES: [TemplateDef; TEMPLATE_COUNT] = [
    // re-constructed at CDATA.CPP:91; earlier ctor 81 discarded (heap overwrite semantics)
    TemplateDef { enum_id: 0, ini_name: "CLEAR1", theater_mask: 15, width: 1, height: 1 }, // TEMPLATE_CLEAR1
    TemplateDef { enum_id: 1, ini_name: "W1", theater_mask: 13, width: 1, height: 1 }, // TEMPLATE_WATER
    TemplateDef { enum_id: 2, ini_name: "W2", theater_mask: 12, width: 2, height: 2 }, // TEMPLATE_WATER2
    TemplateDef { enum_id: 3, ini_name: "SH1", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE1
    TemplateDef { enum_id: 4, ini_name: "SH2", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE2
    TemplateDef { enum_id: 5, ini_name: "SH3", theater_mask: 12, width: 1, height: 1 }, // TEMPLATE_SHORE3
    TemplateDef { enum_id: 6, ini_name: "SH4", theater_mask: 12, width: 2, height: 1 }, // TEMPLATE_SHORE4
    TemplateDef { enum_id: 7, ini_name: "SH5", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE5
    TemplateDef { enum_id: 8, ini_name: "SH11", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE11
    TemplateDef { enum_id: 9, ini_name: "SH12", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE12
    TemplateDef { enum_id: 10, ini_name: "SH13", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE13
    TemplateDef { enum_id: 11, ini_name: "SH14", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE14
    TemplateDef { enum_id: 12, ini_name: "SH15", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE15
    TemplateDef { enum_id: 13, ini_name: "S01", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE1
    TemplateDef { enum_id: 14, ini_name: "S02", theater_mask: 13, width: 2, height: 3 }, // TEMPLATE_SLOPE2
    TemplateDef { enum_id: 15, ini_name: "S03", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE3
    TemplateDef { enum_id: 16, ini_name: "S04", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE4
    TemplateDef { enum_id: 17, ini_name: "S05", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE5
    TemplateDef { enum_id: 18, ini_name: "S06", theater_mask: 13, width: 2, height: 3 }, // TEMPLATE_SLOPE6
    TemplateDef { enum_id: 19, ini_name: "S07", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE7
    TemplateDef { enum_id: 20, ini_name: "S08", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE8
    TemplateDef { enum_id: 21, ini_name: "S09", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_SLOPE9
    TemplateDef { enum_id: 22, ini_name: "S10", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE10
    TemplateDef { enum_id: 23, ini_name: "S11", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE11
    TemplateDef { enum_id: 24, ini_name: "S12", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE12
    TemplateDef { enum_id: 25, ini_name: "S13", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_SLOPE13
    TemplateDef { enum_id: 26, ini_name: "S14", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE14
    TemplateDef { enum_id: 27, ini_name: "S15", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE15
    TemplateDef { enum_id: 28, ini_name: "S16", theater_mask: 13, width: 2, height: 3 }, // TEMPLATE_SLOPE16
    TemplateDef { enum_id: 29, ini_name: "S17", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE17
    TemplateDef { enum_id: 30, ini_name: "S18", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE18
    TemplateDef { enum_id: 31, ini_name: "S19", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE19
    TemplateDef { enum_id: 32, ini_name: "S20", theater_mask: 13, width: 2, height: 3 }, // TEMPLATE_SLOPE20
    TemplateDef { enum_id: 33, ini_name: "S21", theater_mask: 13, width: 1, height: 2 }, // TEMPLATE_SLOPE21
    TemplateDef { enum_id: 34, ini_name: "S22", theater_mask: 13, width: 2, height: 1 }, // TEMPLATE_SLOPE22
    TemplateDef { enum_id: 35, ini_name: "S23", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_SLOPE23
    TemplateDef { enum_id: 36, ini_name: "S24", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE24
    TemplateDef { enum_id: 37, ini_name: "S25", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE25
    TemplateDef { enum_id: 38, ini_name: "S26", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE26
    TemplateDef { enum_id: 39, ini_name: "S27", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_SLOPE27
    TemplateDef { enum_id: 40, ini_name: "S28", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE28
    TemplateDef { enum_id: 41, ini_name: "S29", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE29
    TemplateDef { enum_id: 42, ini_name: "S30", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE30
    TemplateDef { enum_id: 43, ini_name: "S31", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE31
    TemplateDef { enum_id: 44, ini_name: "S32", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE32
    TemplateDef { enum_id: 45, ini_name: "S33", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE33
    TemplateDef { enum_id: 46, ini_name: "S34", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE34
    TemplateDef { enum_id: 47, ini_name: "S35", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE35
    TemplateDef { enum_id: 48, ini_name: "S36", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE36
    TemplateDef { enum_id: 49, ini_name: "S37", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE37
    TemplateDef { enum_id: 50, ini_name: "S38", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SLOPE38
    TemplateDef { enum_id: 51, ini_name: "SH32", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE32
    TemplateDef { enum_id: 52, ini_name: "SH33", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE33
    TemplateDef { enum_id: 53, ini_name: "SH20", theater_mask: 1, width: 4, height: 1 }, // TEMPLATE_SHORE20
    TemplateDef { enum_id: 54, ini_name: "SH21", theater_mask: 1, width: 3, height: 1 }, // TEMPLATE_SHORE21
    TemplateDef { enum_id: 55, ini_name: "SH22", theater_mask: 1, width: 6, height: 2 }, // TEMPLATE_SHORE22
    TemplateDef { enum_id: 56, ini_name: "SH23", theater_mask: 1, width: 2, height: 2 }, // TEMPLATE_SHORE23
    TemplateDef { enum_id: 57, ini_name: "BR1", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_BRUSH1
    TemplateDef { enum_id: 58, ini_name: "BR2", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_BRUSH2
    TemplateDef { enum_id: 59, ini_name: "BR3", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_BRUSH3
    TemplateDef { enum_id: 60, ini_name: "BR4", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_BRUSH4
    TemplateDef { enum_id: 61, ini_name: "BR5", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_BRUSH5
    TemplateDef { enum_id: 62, ini_name: "BR6", theater_mask: 1, width: 2, height: 2 }, // TEMPLATE_BRUSH6
    TemplateDef { enum_id: 63, ini_name: "BR7", theater_mask: 1, width: 2, height: 2 }, // TEMPLATE_BRUSH7
    TemplateDef { enum_id: 64, ini_name: "BR8", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_BRUSH8
    TemplateDef { enum_id: 65, ini_name: "BR9", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_BRUSH9
    TemplateDef { enum_id: 66, ini_name: "BR10", theater_mask: 1, width: 2, height: 1 }, // TEMPLATE_BRUSH10
    TemplateDef { enum_id: 67, ini_name: "P01", theater_mask: 5, width: 1, height: 1 }, // TEMPLATE_PATCH1
    TemplateDef { enum_id: 68, ini_name: "P02", theater_mask: 5, width: 1, height: 1 }, // TEMPLATE_PATCH2
    TemplateDef { enum_id: 69, ini_name: "P03", theater_mask: 5, width: 1, height: 1 }, // TEMPLATE_PATCH3
    TemplateDef { enum_id: 70, ini_name: "P04", theater_mask: 5, width: 1, height: 1 }, // TEMPLATE_PATCH4
    TemplateDef { enum_id: 71, ini_name: "P05", theater_mask: 1, width: 2, height: 2 }, // TEMPLATE_PATCH5
    TemplateDef { enum_id: 72, ini_name: "P06", theater_mask: 1, width: 6, height: 4 }, // TEMPLATE_PATCH6
    TemplateDef { enum_id: 73, ini_name: "P07", theater_mask: 13, width: 4, height: 2 }, // TEMPLATE_PATCH7
    TemplateDef { enum_id: 74, ini_name: "P08", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_PATCH8
    TemplateDef { enum_id: 75, ini_name: "SH16", theater_mask: 12, width: 3, height: 2 }, // TEMPLATE_SHORE16
    TemplateDef { enum_id: 76, ini_name: "SH17", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SHORE17
    TemplateDef { enum_id: 77, ini_name: "SH18", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_SHORE18
    TemplateDef { enum_id: 78, ini_name: "SH19", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_SHORE19
    TemplateDef { enum_id: 79, ini_name: "P13", theater_mask: 12, width: 3, height: 2 }, // TEMPLATE_PATCH13
    TemplateDef { enum_id: 80, ini_name: "P14", theater_mask: 12, width: 2, height: 1 }, // TEMPLATE_PATCH14
    TemplateDef { enum_id: 81, ini_name: "P15", theater_mask: 12, width: 4, height: 2 }, // TEMPLATE_PATCH15
    TemplateDef { enum_id: 82, ini_name: "B1", theater_mask: 13, width: 1, height: 1 }, // TEMPLATE_BOULDER1
    TemplateDef { enum_id: 83, ini_name: "B2", theater_mask: 13, width: 2, height: 1 }, // TEMPLATE_BOULDER2
    TemplateDef { enum_id: 84, ini_name: "B3", theater_mask: 12, width: 3, height: 1 }, // TEMPLATE_BOULDER3
    TemplateDef { enum_id: 85, ini_name: "B4", theater_mask: 4, width: 1, height: 1 }, // TEMPLATE_BOULDER4
    TemplateDef { enum_id: 86, ini_name: "B5", theater_mask: 4, width: 1, height: 1 }, // TEMPLATE_BOULDER5
    TemplateDef { enum_id: 87, ini_name: "B6", theater_mask: 4, width: 1, height: 1 }, // TEMPLATE_BOULDER6
    TemplateDef { enum_id: 88, ini_name: "SH6", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE6
    TemplateDef { enum_id: 89, ini_name: "SH7", theater_mask: 12, width: 2, height: 2 }, // TEMPLATE_SHORE7
    TemplateDef { enum_id: 90, ini_name: "SH8", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE8
    TemplateDef { enum_id: 91, ini_name: "SH9", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE9
    TemplateDef { enum_id: 92, ini_name: "SH10", theater_mask: 12, width: 2, height: 2 }, // TEMPLATE_SHORE10
    TemplateDef { enum_id: 93, ini_name: "D01", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD1
    TemplateDef { enum_id: 94, ini_name: "D02", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD2
    TemplateDef { enum_id: 95, ini_name: "D03", theater_mask: 13, width: 1, height: 2 }, // TEMPLATE_ROAD3
    TemplateDef { enum_id: 96, ini_name: "D04", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD4
    TemplateDef { enum_id: 97, ini_name: "D05", theater_mask: 13, width: 3, height: 4 }, // TEMPLATE_ROAD5
    TemplateDef { enum_id: 98, ini_name: "D06", theater_mask: 13, width: 2, height: 3 }, // TEMPLATE_ROAD6
    TemplateDef { enum_id: 99, ini_name: "D07", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_ROAD7
    TemplateDef { enum_id: 100, ini_name: "D08", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_ROAD8
    TemplateDef { enum_id: 101, ini_name: "D09", theater_mask: 13, width: 4, height: 3 }, // TEMPLATE_ROAD9
    TemplateDef { enum_id: 102, ini_name: "D10", theater_mask: 13, width: 4, height: 2 }, // TEMPLATE_ROAD10
    TemplateDef { enum_id: 103, ini_name: "D11", theater_mask: 13, width: 2, height: 3 }, // TEMPLATE_ROAD11
    TemplateDef { enum_id: 104, ini_name: "D12", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD12
    TemplateDef { enum_id: 105, ini_name: "D13", theater_mask: 13, width: 4, height: 3 }, // TEMPLATE_ROAD13
    TemplateDef { enum_id: 106, ini_name: "D14", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD14
    TemplateDef { enum_id: 107, ini_name: "D15", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD15
    TemplateDef { enum_id: 108, ini_name: "D16", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD16
    TemplateDef { enum_id: 109, ini_name: "D17", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_ROAD17
    TemplateDef { enum_id: 110, ini_name: "D18", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD18
    TemplateDef { enum_id: 111, ini_name: "D19", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD19
    TemplateDef { enum_id: 112, ini_name: "D20", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD20
    TemplateDef { enum_id: 113, ini_name: "D21", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_ROAD21
    TemplateDef { enum_id: 114, ini_name: "D22", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD22
    TemplateDef { enum_id: 115, ini_name: "D23", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD23
    TemplateDef { enum_id: 116, ini_name: "D24", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD24
    TemplateDef { enum_id: 117, ini_name: "D25", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD25
    TemplateDef { enum_id: 118, ini_name: "D26", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD26
    TemplateDef { enum_id: 119, ini_name: "D27", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD27
    TemplateDef { enum_id: 120, ini_name: "D28", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD28
    TemplateDef { enum_id: 121, ini_name: "D29", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD29
    TemplateDef { enum_id: 122, ini_name: "D30", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD30
    TemplateDef { enum_id: 123, ini_name: "D31", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD31
    TemplateDef { enum_id: 124, ini_name: "D32", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD32
    TemplateDef { enum_id: 125, ini_name: "D33", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD33
    TemplateDef { enum_id: 126, ini_name: "D34", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD34
    TemplateDef { enum_id: 127, ini_name: "D35", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_ROAD35
    TemplateDef { enum_id: 128, ini_name: "D36", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD36
    TemplateDef { enum_id: 129, ini_name: "D37", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD37
    TemplateDef { enum_id: 130, ini_name: "D38", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD38
    TemplateDef { enum_id: 131, ini_name: "D39", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD39
    TemplateDef { enum_id: 132, ini_name: "D40", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD40
    TemplateDef { enum_id: 133, ini_name: "D41", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD41
    TemplateDef { enum_id: 134, ini_name: "D42", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD42
    TemplateDef { enum_id: 135, ini_name: "D43", theater_mask: 13, width: 2, height: 2 }, // TEMPLATE_ROAD43
    TemplateDef { enum_id: 136, ini_name: "RV01", theater_mask: 12, width: 5, height: 4 }, // TEMPLATE_RIVER1
    TemplateDef { enum_id: 137, ini_name: "RV02", theater_mask: 12, width: 5, height: 3 }, // TEMPLATE_RIVER2
    TemplateDef { enum_id: 138, ini_name: "RV03", theater_mask: 12, width: 4, height: 4 }, // TEMPLATE_RIVER3
    TemplateDef { enum_id: 139, ini_name: "RV04", theater_mask: 12, width: 4, height: 4 }, // TEMPLATE_RIVER4
    TemplateDef { enum_id: 140, ini_name: "RV05", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_RIVER5
    TemplateDef { enum_id: 141, ini_name: "RV06", theater_mask: 12, width: 3, height: 2 }, // TEMPLATE_RIVER6
    TemplateDef { enum_id: 142, ini_name: "RV07", theater_mask: 12, width: 3, height: 2 }, // TEMPLATE_RIVER7
    TemplateDef { enum_id: 143, ini_name: "RV08", theater_mask: 12, width: 2, height: 2 }, // TEMPLATE_RIVER8
    TemplateDef { enum_id: 144, ini_name: "RV09", theater_mask: 12, width: 2, height: 2 }, // TEMPLATE_RIVER9
    TemplateDef { enum_id: 145, ini_name: "RV10", theater_mask: 12, width: 2, height: 2 }, // TEMPLATE_RIVER10
    TemplateDef { enum_id: 146, ini_name: "RV11", theater_mask: 12, width: 2, height: 2 }, // TEMPLATE_RIVER11
    TemplateDef { enum_id: 147, ini_name: "RV12", theater_mask: 12, width: 3, height: 4 }, // TEMPLATE_RIVER12
    TemplateDef { enum_id: 148, ini_name: "RV13", theater_mask: 12, width: 4, height: 4 }, // TEMPLATE_RIVER13
    TemplateDef { enum_id: 149, ini_name: "RV14", theater_mask: 1, width: 4, height: 3 }, // TEMPLATE_RIVER14
    TemplateDef { enum_id: 150, ini_name: "RV15", theater_mask: 1, width: 4, height: 3 }, // TEMPLATE_RIVER15
    TemplateDef { enum_id: 151, ini_name: "RV16", theater_mask: 1, width: 6, height: 4 }, // TEMPLATE_RIVER16
    TemplateDef { enum_id: 152, ini_name: "RV17", theater_mask: 1, width: 6, height: 5 }, // TEMPLATE_RIVER17
    TemplateDef { enum_id: 153, ini_name: "RV18", theater_mask: 1, width: 4, height: 4 }, // TEMPLATE_RIVER18
    TemplateDef { enum_id: 154, ini_name: "RV19", theater_mask: 1, width: 4, height: 4 }, // TEMPLATE_RIVER19
    TemplateDef { enum_id: 155, ini_name: "RV20", theater_mask: 1, width: 6, height: 8 }, // TEMPLATE_RIVER20
    TemplateDef { enum_id: 156, ini_name: "RV21", theater_mask: 1, width: 5, height: 8 }, // TEMPLATE_RIVER21
    TemplateDef { enum_id: 157, ini_name: "RV22", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_RIVER22
    TemplateDef { enum_id: 158, ini_name: "RV23", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_RIVER23
    TemplateDef { enum_id: 159, ini_name: "RV24", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_RIVER24
    TemplateDef { enum_id: 160, ini_name: "RV25", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_RIVER25
    TemplateDef { enum_id: 161, ini_name: "FORD1", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_FORD1
    TemplateDef { enum_id: 162, ini_name: "FORD2", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_FORD2
    TemplateDef { enum_id: 163, ini_name: "FALLS1", theater_mask: 13, width: 3, height: 3 }, // TEMPLATE_FALLS1
    TemplateDef { enum_id: 164, ini_name: "FALLS2", theater_mask: 13, width: 3, height: 2 }, // TEMPLATE_FALLS2
    TemplateDef { enum_id: 165, ini_name: "BRIDGE1", theater_mask: 12, width: 4, height: 4 }, // TEMPLATE_BRIDGE1
    TemplateDef { enum_id: 166, ini_name: "BRIDGE1D", theater_mask: 12, width: 4, height: 4 }, // TEMPLATE_BRIDGE1D
    TemplateDef { enum_id: 167, ini_name: "BRIDGE2", theater_mask: 12, width: 5, height: 5 }, // TEMPLATE_BRIDGE2
    TemplateDef { enum_id: 168, ini_name: "BRIDGE2D", theater_mask: 12, width: 5, height: 5 }, // TEMPLATE_BRIDGE2D
    TemplateDef { enum_id: 169, ini_name: "BRIDGE3", theater_mask: 1, width: 6, height: 5 }, // TEMPLATE_BRIDGE3
    TemplateDef { enum_id: 170, ini_name: "BRIDGE3D", theater_mask: 1, width: 6, height: 5 }, // TEMPLATE_BRIDGE3D
    TemplateDef { enum_id: 171, ini_name: "BRIDGE4", theater_mask: 1, width: 6, height: 4 }, // TEMPLATE_BRIDGE4
    TemplateDef { enum_id: 172, ini_name: "BRIDGE4D", theater_mask: 1, width: 6, height: 4 }, // TEMPLATE_BRIDGE4D
    TemplateDef { enum_id: 173, ini_name: "SH24", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE24
    TemplateDef { enum_id: 174, ini_name: "SH25", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_SHORE25
    TemplateDef { enum_id: 175, ini_name: "SH26", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_SHORE26
    TemplateDef { enum_id: 176, ini_name: "SH27", theater_mask: 1, width: 4, height: 1 }, // TEMPLATE_SHORE27
    TemplateDef { enum_id: 177, ini_name: "SH28", theater_mask: 1, width: 3, height: 1 }, // TEMPLATE_SHORE28
    TemplateDef { enum_id: 178, ini_name: "SH29", theater_mask: 1, width: 6, height: 2 }, // TEMPLATE_SHORE29
    TemplateDef { enum_id: 179, ini_name: "SH30", theater_mask: 1, width: 2, height: 2 }, // TEMPLATE_SHORE30
    TemplateDef { enum_id: 180, ini_name: "SH31", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE31
    TemplateDef { enum_id: 181, ini_name: "P16", theater_mask: 8, width: 2, height: 2 }, // TEMPLATE_PATCH16
    TemplateDef { enum_id: 182, ini_name: "P17", theater_mask: 8, width: 4, height: 2 }, // TEMPLATE_PATCH17
    TemplateDef { enum_id: 183, ini_name: "P18", theater_mask: 8, width: 4, height: 3 }, // TEMPLATE_PATCH18
    TemplateDef { enum_id: 184, ini_name: "P19", theater_mask: 8, width: 4, height: 3 }, // TEMPLATE_PATCH19
    TemplateDef { enum_id: 185, ini_name: "P20", theater_mask: 8, width: 4, height: 3 }, // TEMPLATE_PATCH20
    TemplateDef { enum_id: 186, ini_name: "SH34", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE34
    TemplateDef { enum_id: 187, ini_name: "SH35", theater_mask: 12, width: 3, height: 3 }, // TEMPLATE_SHORE35
    TemplateDef { enum_id: 188, ini_name: "SH36", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_SHORE36
    TemplateDef { enum_id: 189, ini_name: "SH37", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_SHORE37
    TemplateDef { enum_id: 190, ini_name: "SH38", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_SHORE38
    TemplateDef { enum_id: 191, ini_name: "SH39", theater_mask: 1, width: 1, height: 1 }, // TEMPLATE_SHORE39
    TemplateDef { enum_id: 192, ini_name: "SH40", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE40
    TemplateDef { enum_id: 193, ini_name: "SH41", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE41
    TemplateDef { enum_id: 194, ini_name: "SH42", theater_mask: 1, width: 1, height: 2 }, // TEMPLATE_SHORE42
    TemplateDef { enum_id: 195, ini_name: "SH43", theater_mask: 1, width: 1, height: 3 }, // TEMPLATE_SHORE43
    TemplateDef { enum_id: 196, ini_name: "SH44", theater_mask: 1, width: 1, height: 3 }, // TEMPLATE_SHORE44
    TemplateDef { enum_id: 197, ini_name: "SH45", theater_mask: 1, width: 1, height: 2 }, // TEMPLATE_SHORE45
    TemplateDef { enum_id: 198, ini_name: "SH46", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE46
    TemplateDef { enum_id: 199, ini_name: "SH47", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE47
    TemplateDef { enum_id: 200, ini_name: "SH48", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE48
    TemplateDef { enum_id: 201, ini_name: "SH49", theater_mask: 1, width: 3, height: 3 }, // TEMPLATE_SHORE49
    TemplateDef { enum_id: 202, ini_name: "SH50", theater_mask: 1, width: 4, height: 3 }, // TEMPLATE_SHORE50
    TemplateDef { enum_id: 203, ini_name: "SH51", theater_mask: 1, width: 4, height: 3 }, // TEMPLATE_SHORE51
    TemplateDef { enum_id: 204, ini_name: "SH52", theater_mask: 1, width: 4, height: 3 }, // TEMPLATE_SHORE52
    TemplateDef { enum_id: 205, ini_name: "SH53", theater_mask: 1, width: 4, height: 3 }, // TEMPLATE_SHORE53
    TemplateDef { enum_id: 206, ini_name: "SH54", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_SHORE54
    TemplateDef { enum_id: 207, ini_name: "SH55", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_SHORE55
    TemplateDef { enum_id: 208, ini_name: "SH56", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_SHORE56
    TemplateDef { enum_id: 209, ini_name: "SH57", theater_mask: 1, width: 3, height: 2 }, // TEMPLATE_SHORE57
    TemplateDef { enum_id: 210, ini_name: "SH58", theater_mask: 1, width: 2, height: 3 }, // TEMPLATE_SHORE58
    TemplateDef { enum_id: 211, ini_name: "SH59", theater_mask: 1, width: 2, height: 3 }, // TEMPLATE_SHORE59
    TemplateDef { enum_id: 212, ini_name: "SH60", theater_mask: 1, width: 2, height: 3 }, // TEMPLATE_SHORE60
    TemplateDef { enum_id: 213, ini_name: "SH61", theater_mask: 1, width: 2, height: 3 }, // TEMPLATE_SHORE61
    TemplateDef { enum_id: 214, ini_name: "SH62", theater_mask: 1, width: 6, height: 1 }, // TEMPLATE_SHORE62
    TemplateDef { enum_id: 215, ini_name: "SH63", theater_mask: 1, width: 4, height: 1 }, // TEMPLATE_SHORE63
];

/// Vendor theater name -> template-set suffix.
/// Ground truth: TIBERIANDAWN/CONST.CPP:425-430.
pub fn theater_suffix(theater: &str) -> Option<&'static str> {
    match theater {
        "DESERT" => Some("DES"),
        "JUNGLE" => Some("JUN"),
        "TEMPERATE" | "TEMPERAT" => Some("TEM"),
        "WINTER" => Some("WIN"),
        _ => None,
    }
}
