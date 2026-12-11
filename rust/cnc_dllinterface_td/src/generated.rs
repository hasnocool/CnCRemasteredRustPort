use std::ffi::{c_char, c_void};
pub type KindType = u8;
pub const KindType_KIND_NONE: KindType = 0;
pub const KindType_KIND_CELL: KindType = 1;
pub const KindType_KIND_UNIT: KindType = 2;
pub const KindType_KIND_INFANTRY: KindType = 3;
pub const KindType_KIND_BUILDING: KindType = 4;
pub const KindType_KIND_TERRAIN: KindType = 5;
pub const KindType_KIND_AIRCRAFT: KindType = 6;
pub const KindType_KIND_TEMPLATE: KindType = 7;
pub const KindType_KIND_BULLET: KindType = 8;
pub const KindType_KIND_ANIMATION: KindType = 9;
pub const KindType_KIND_TRIGGER: KindType = 10;
pub const KindType_KIND_TEAM: KindType = 11;
pub const KindType_KIND_TEAMTYPE: KindType = 12;
pub type KeyNumConstants = u32;
pub const KeyNumConstants_KN_NONE: KeyNumConstants = 0;
pub const KeyNumConstants_KN_LMOUSE: KeyNumConstants = 1025;
pub const KeyNumConstants_KN_RMOUSE: KeyNumConstants = 1026;
pub const KeyNumConstants_KN_RLSE_BIT: KeyNumConstants = 2048;
pub type ShapeFlagConstants = u32;
pub const ShapeFlagConstants_SHAPE_NORMAL: ShapeFlagConstants = 0;
pub const ShapeFlagConstants_SHAPE_HORZ_REV: ShapeFlagConstants = 1;
pub const ShapeFlagConstants_SHAPE_VERT_REV: ShapeFlagConstants = 2;
pub const ShapeFlagConstants_SHAPE_SCALING: ShapeFlagConstants = 4;
pub const ShapeFlagConstants_SHAPE_VIEWPORT_REL: ShapeFlagConstants = 16;
pub const ShapeFlagConstants_SHAPE_WIN_REL: ShapeFlagConstants = 16;
pub const ShapeFlagConstants_SHAPE_CENTER: ShapeFlagConstants = 32;
pub const ShapeFlagConstants_SHAPE_BOTTOM: ShapeFlagConstants = 64;
pub const ShapeFlagConstants_SHAPE_FADING: ShapeFlagConstants = 256;
pub const ShapeFlagConstants_SHAPE_PREDATOR: ShapeFlagConstants = 512;
pub const ShapeFlagConstants_SHAPE_COMPACT: ShapeFlagConstants = 1024;
pub const ShapeFlagConstants_SHAPE_PRIORITY: ShapeFlagConstants = 2048;
pub const ShapeFlagConstants_SHAPE_GHOST: ShapeFlagConstants = 4096;
pub const ShapeFlagConstants_SHAPE_SHADOW: ShapeFlagConstants = 8192;
pub const ShapeFlagConstants_SHAPE_PARTIAL: ShapeFlagConstants = 16384;
pub const ShapeFlagConstants_SHAPE_COLOR: ShapeFlagConstants = 32768;
pub type ContextType = u32;
pub const ContextType_CONTEXT_NONE: ContextType = 0;
pub const ContextType_CONTEXT_GAME: ContextType = 1;
pub const ContextType_CONTEXT_MENU: ContextType = 2;
pub type anon_0 = i32;
pub const anon_0_HOUSE_NONE: anon_0 = -1;
pub const anon_0_HOUSE_GOOD: anon_0 = 0;
pub const anon_0_HOUSE_BAD: anon_0 = 1;
pub const anon_0_HOUSE_NEUTRAL: anon_0 = 2;
pub const anon_0_HOUSE_JP: anon_0 = 3;
pub const anon_0_HOUSE_MULTI1: anon_0 = 4;
pub const anon_0_HOUSE_MULTI2: anon_0 = 5;
pub const anon_0_HOUSE_MULTI3: anon_0 = 6;
pub const anon_0_HOUSE_MULTI4: anon_0 = 7;
pub const anon_0_HOUSE_MULTI5: anon_0 = 8;
pub const anon_0_HOUSE_MULTI6: anon_0 = 9;
pub const anon_0_HOUSE_COUNT: anon_0 = 10;
pub const anon_0_HOUSE_FIRST: anon_0 = 0;
pub type ScenarioPlayerEnum = c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GDI: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NOD: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub type ScenarioDirEnum = c_char;
pub const ScenarioDirEnum_SCEN_DIR_NONE: ScenarioDirEnum = -1;
pub const ScenarioDirEnum_SCEN_DIR_EAST: ScenarioDirEnum = 0;
pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;
pub const ScenarioDirEnum_SCEN_DIR_COUNT: ScenarioDirEnum = 2;
pub const ScenarioDirEnum_SCEN_DIR_FIRST: ScenarioDirEnum = 0;
pub type ScenarioVarEnum = c_char;
pub const ScenarioVarEnum_SCEN_VAR_NONE: ScenarioVarEnum = -1;
pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;
pub const ScenarioVarEnum_SCEN_VAR_B: ScenarioVarEnum = 1;
pub const ScenarioVarEnum_SCEN_VAR_C: ScenarioVarEnum = 2;
pub const ScenarioVarEnum_SCEN_VAR_D: ScenarioVarEnum = 3;
pub const ScenarioVarEnum_SCEN_VAR_COUNT: ScenarioVarEnum = 4;
pub const ScenarioVarEnum_SCEN_VAR_LOSE: ScenarioVarEnum = 5;
pub const ScenarioVarEnum_SCEN_VAR_FIRST: ScenarioVarEnum = 0;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub type SpecialWeaponType = u8;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
pub type ThemeType = c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub const ThemeType_THEME_80MX: ThemeType = 1;
pub const ThemeType_THEME_CHRG: ThemeType = 2;
pub const ThemeType_THEME_CREP: ThemeType = 3;
pub const ThemeType_THEME_DRIL: ThemeType = 4;
pub const ThemeType_THEME_DRON: ThemeType = 5;
pub const ThemeType_THEME_FIST: ThemeType = 6;
pub const ThemeType_THEME_RECON: ThemeType = 7;
pub const ThemeType_THEME_VOICE: ThemeType = 8;
pub const ThemeType_THEME_HEAVYG: ThemeType = 9;
pub const ThemeType_THEME_J1: ThemeType = 10;
pub const ThemeType_THEME_JDI_V2: ThemeType = 11;
pub const ThemeType_THEME_RADIO: ThemeType = 12;
pub const ThemeType_THEME_RAIN: ThemeType = 13;
pub const ThemeType_THEME_AOI: ThemeType = 14;
pub const ThemeType_THEME_CCTHANG: ThemeType = 15;
pub const ThemeType_THEME_DIE: ThemeType = 16;
pub const ThemeType_THEME_FWP: ThemeType = 17;
pub const ThemeType_THEME_IND: ThemeType = 18;
pub const ThemeType_THEME_IND2: ThemeType = 19;
pub const ThemeType_THEME_JUSTDOIT: ThemeType = 20;
pub const ThemeType_THEME_LINEFIRE: ThemeType = 21;
pub const ThemeType_THEME_MARCH: ThemeType = 22;
pub const ThemeType_THEME_MECHMAN: ThemeType = 23;
pub const ThemeType_THEME_NOMERCY: ThemeType = 24;
pub const ThemeType_THEME_OTP: ThemeType = 25;
pub const ThemeType_THEME_PRP: ThemeType = 26;
pub const ThemeType_THEME_ROUT: ThemeType = 27;
pub const ThemeType_THEME_HEART: ThemeType = 28;
pub const ThemeType_THEME_STOPTHEM: ThemeType = 29;
pub const ThemeType_THEME_TROUBLE: ThemeType = 30;
pub const ThemeType_THEME_WARFARE: ThemeType = 31;
pub const ThemeType_THEME_BFEARED: ThemeType = 32;
pub const ThemeType_THEME_IAM: ThemeType = 33;
pub const ThemeType_THEME_WIN1: ThemeType = 34;
pub const ThemeType_THEME_MAP1: ThemeType = 35;
pub const ThemeType_THEME_VALKYRIE: ThemeType = 36;
pub const ThemeType_THEME_COUNT: ThemeType = 37;
pub const ThemeType_THEME_LAST: ThemeType = 32;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub type ActionType = u8;
pub const ActionType_ACTION_NONE: ActionType = 0;
pub const ActionType_ACTION_MOVE: ActionType = 1;
pub const ActionType_ACTION_NOMOVE: ActionType = 2;
pub const ActionType_ACTION_ENTER: ActionType = 3;
pub const ActionType_ACTION_SELF: ActionType = 4;
pub const ActionType_ACTION_ATTACK: ActionType = 5;
pub const ActionType_ACTION_HARVEST: ActionType = 6;
pub const ActionType_ACTION_SELECT: ActionType = 7;
pub const ActionType_ACTION_TOGGLE_SELECT: ActionType = 8;
pub const ActionType_ACTION_CAPTURE: ActionType = 9;
pub const ActionType_ACTION_REPAIR: ActionType = 10;
pub const ActionType_ACTION_SELL: ActionType = 11;
pub const ActionType_ACTION_SELL_UNIT: ActionType = 12;
pub const ActionType_ACTION_NO_SELL: ActionType = 13;
pub const ActionType_ACTION_NO_REPAIR: ActionType = 14;
pub const ActionType_ACTION_SABOTAGE: ActionType = 15;
pub const ActionType_ACTION_ION: ActionType = 16;
pub const ActionType_ACTION_NUKE_BOMB: ActionType = 17;
pub const ActionType_ACTION_AIR_STRIKE: ActionType = 18;
pub const ActionType_ACTION_GUARD_AREA: ActionType = 19;
pub const ActionType_ACTION_TOGGLE_PRIMARY: ActionType = 20;
pub const ActionType_ACTION_NO_DEPLOY: ActionType = 21;
pub const ActionType_ACTION_COUNT: ActionType = 22;
pub type PlayerColorType = c_char;
pub const PlayerColorType_REMAP_NONE: PlayerColorType = -1;
pub const PlayerColorType_REMAP_GOLD: PlayerColorType = 0;
pub const PlayerColorType_REMAP_FIRST: PlayerColorType = 0;
pub const PlayerColorType_REMAP_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_REMAP_RED: PlayerColorType = 2;
pub const PlayerColorType_REMAP_GREEN: PlayerColorType = 3;
pub const PlayerColorType_REMAP_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_REMAP_BLUE: PlayerColorType = 5;
pub const PlayerColorType_REMAP_LAST: PlayerColorType = 5;
pub const PlayerColorType_REMAP_COUNT: PlayerColorType = 6;
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type anon_1 = i32;
pub const anon_1_STRUCT_NONE: anon_1 = -1;
pub const anon_1_STRUCT_WEAP: anon_1 = 0;
pub const anon_1_STRUCT_GTOWER: anon_1 = 1;
pub const anon_1_STRUCT_ATOWER: anon_1 = 2;
pub const anon_1_STRUCT_OBELISK: anon_1 = 3;
pub const anon_1_STRUCT_RADAR: anon_1 = 4;
pub const anon_1_STRUCT_TURRET: anon_1 = 5;
pub const anon_1_STRUCT_CONST: anon_1 = 6;
pub const anon_1_STRUCT_REFINERY: anon_1 = 7;
pub const anon_1_STRUCT_STORAGE: anon_1 = 8;
pub const anon_1_STRUCT_HELIPAD: anon_1 = 9;
pub const anon_1_STRUCT_SAM: anon_1 = 10;
pub const anon_1_STRUCT_AIRSTRIP: anon_1 = 11;
pub const anon_1_STRUCT_POWER: anon_1 = 12;
pub const anon_1_STRUCT_ADVANCED_POWER: anon_1 = 13;
pub const anon_1_STRUCT_HOSPITAL: anon_1 = 14;
pub const anon_1_STRUCT_BARRACKS: anon_1 = 15;
pub const anon_1_STRUCT_TANKER: anon_1 = 16;
pub const anon_1_STRUCT_REPAIR: anon_1 = 17;
pub const anon_1_STRUCT_BIO_LAB: anon_1 = 18;
pub const anon_1_STRUCT_HAND: anon_1 = 19;
pub const anon_1_STRUCT_TEMPLE: anon_1 = 20;
pub const anon_1_STRUCT_EYE: anon_1 = 21;
pub const anon_1_STRUCT_MISSION: anon_1 = 22;
pub const anon_1_STRUCT_V01: anon_1 = 23;
pub const anon_1_STRUCT_V02: anon_1 = 24;
pub const anon_1_STRUCT_V03: anon_1 = 25;
pub const anon_1_STRUCT_V04: anon_1 = 26;
pub const anon_1_STRUCT_V05: anon_1 = 27;
pub const anon_1_STRUCT_V06: anon_1 = 28;
pub const anon_1_STRUCT_V07: anon_1 = 29;
pub const anon_1_STRUCT_V08: anon_1 = 30;
pub const anon_1_STRUCT_V09: anon_1 = 31;
pub const anon_1_STRUCT_V10: anon_1 = 32;
pub const anon_1_STRUCT_V11: anon_1 = 33;
pub const anon_1_STRUCT_V12: anon_1 = 34;
pub const anon_1_STRUCT_V13: anon_1 = 35;
pub const anon_1_STRUCT_V14: anon_1 = 36;
pub const anon_1_STRUCT_V15: anon_1 = 37;
pub const anon_1_STRUCT_V16: anon_1 = 38;
pub const anon_1_STRUCT_V17: anon_1 = 39;
pub const anon_1_STRUCT_V18: anon_1 = 40;
pub const anon_1_STRUCT_PUMP: anon_1 = 41;
pub const anon_1_STRUCT_V20: anon_1 = 42;
pub const anon_1_STRUCT_V21: anon_1 = 43;
pub const anon_1_STRUCT_V22: anon_1 = 44;
pub const anon_1_STRUCT_V23: anon_1 = 45;
pub const anon_1_STRUCT_V24: anon_1 = 46;
pub const anon_1_STRUCT_V25: anon_1 = 47;
pub const anon_1_STRUCT_V26: anon_1 = 48;
pub const anon_1_STRUCT_V27: anon_1 = 49;
pub const anon_1_STRUCT_V28: anon_1 = 50;
pub const anon_1_STRUCT_V29: anon_1 = 51;
pub const anon_1_STRUCT_V30: anon_1 = 52;
pub const anon_1_STRUCT_V31: anon_1 = 53;
pub const anon_1_STRUCT_V32: anon_1 = 54;
pub const anon_1_STRUCT_V33: anon_1 = 55;
pub const anon_1_STRUCT_V34: anon_1 = 56;
pub const anon_1_STRUCT_V35: anon_1 = 57;
pub const anon_1_STRUCT_V36: anon_1 = 58;
pub const anon_1_STRUCT_V37: anon_1 = 59;
pub const anon_1_STRUCT_SANDBAG_WALL: anon_1 = 60;
pub const anon_1_STRUCT_CYCLONE_WALL: anon_1 = 61;
pub const anon_1_STRUCT_BRICK_WALL: anon_1 = 62;
pub const anon_1_STRUCT_BARBWIRE_WALL: anon_1 = 63;
pub const anon_1_STRUCT_WOOD_WALL: anon_1 = 64;
pub const anon_1_STRUCT_COUNT: anon_1 = 65;
pub const anon_1_STRUCT_FIRST: anon_1 = 0;
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_CONCRETE: OverlayType = 0;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 5;
pub const OverlayType_OVERLAY_TIBERIUM1: OverlayType = 6;
pub const OverlayType_OVERLAY_TIBERIUM2: OverlayType = 7;
pub const OverlayType_OVERLAY_TIBERIUM3: OverlayType = 8;
pub const OverlayType_OVERLAY_TIBERIUM4: OverlayType = 9;
pub const OverlayType_OVERLAY_TIBERIUM5: OverlayType = 10;
pub const OverlayType_OVERLAY_TIBERIUM6: OverlayType = 11;
pub const OverlayType_OVERLAY_TIBERIUM7: OverlayType = 12;
pub const OverlayType_OVERLAY_TIBERIUM8: OverlayType = 13;
pub const OverlayType_OVERLAY_TIBERIUM9: OverlayType = 14;
pub const OverlayType_OVERLAY_TIBERIUM10: OverlayType = 15;
pub const OverlayType_OVERLAY_TIBERIUM11: OverlayType = 16;
pub const OverlayType_OVERLAY_TIBERIUM12: OverlayType = 17;
pub const OverlayType_OVERLAY_ROAD: OverlayType = 18;
pub const OverlayType_OVERLAY_SQUISH: OverlayType = 19;
pub const OverlayType_OVERLAY_V12: OverlayType = 20;
pub const OverlayType_OVERLAY_V13: OverlayType = 21;
pub const OverlayType_OVERLAY_V14: OverlayType = 22;
pub const OverlayType_OVERLAY_V15: OverlayType = 23;
pub const OverlayType_OVERLAY_V16: OverlayType = 24;
pub const OverlayType_OVERLAY_V17: OverlayType = 25;
pub const OverlayType_OVERLAY_V18: OverlayType = 26;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 27;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 28;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 29;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 30;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type anon_2 = i32;
pub const anon_2_INFANTRY_NONE: anon_2 = -1;
pub const anon_2_INFANTRY_E1: anon_2 = 0;
pub const anon_2_INFANTRY_E2: anon_2 = 1;
pub const anon_2_INFANTRY_E3: anon_2 = 2;
pub const anon_2_INFANTRY_E4: anon_2 = 3;
pub const anon_2_INFANTRY_E5: anon_2 = 4;
pub const anon_2_INFANTRY_E7: anon_2 = 5;
pub const anon_2_INFANTRY_RAMBO: anon_2 = 6;
pub const anon_2_INFANTRY_C1: anon_2 = 7;
pub const anon_2_INFANTRY_C2: anon_2 = 8;
pub const anon_2_INFANTRY_C3: anon_2 = 9;
pub const anon_2_INFANTRY_C4: anon_2 = 10;
pub const anon_2_INFANTRY_C5: anon_2 = 11;
pub const anon_2_INFANTRY_C6: anon_2 = 12;
pub const anon_2_INFANTRY_C7: anon_2 = 13;
pub const anon_2_INFANTRY_C8: anon_2 = 14;
pub const anon_2_INFANTRY_C9: anon_2 = 15;
pub const anon_2_INFANTRY_C10: anon_2 = 16;
pub const anon_2_INFANTRY_MOEBIUS: anon_2 = 17;
pub const anon_2_INFANTRY_DELPHI: anon_2 = 18;
pub const anon_2_INFANTRY_CHAN: anon_2 = 19;
pub const anon_2_INFANTRY_COUNT: anon_2 = 20;
pub const anon_2_INFANTRY_FIRST: anon_2 = 0;
pub type anon_3 = i32;
pub const anon_3_UNIT_NONE: anon_3 = -1;
pub const anon_3_UNIT_HTANK: anon_3 = 0;
pub const anon_3_UNIT_MTANK: anon_3 = 1;
pub const anon_3_UNIT_LTANK: anon_3 = 2;
pub const anon_3_UNIT_STANK: anon_3 = 3;
pub const anon_3_UNIT_FTANK: anon_3 = 4;
pub const anon_3_UNIT_VICE: anon_3 = 5;
pub const anon_3_UNIT_APC: anon_3 = 6;
pub const anon_3_UNIT_MLRS: anon_3 = 7;
pub const anon_3_UNIT_JEEP: anon_3 = 8;
pub const anon_3_UNIT_BUGGY: anon_3 = 9;
pub const anon_3_UNIT_HARVESTER: anon_3 = 10;
pub const anon_3_UNIT_ARTY: anon_3 = 11;
pub const anon_3_UNIT_MSAM: anon_3 = 12;
pub const anon_3_UNIT_HOVER: anon_3 = 13;
pub const anon_3_UNIT_MHQ: anon_3 = 14;
pub const anon_3_UNIT_GUNBOAT: anon_3 = 15;
pub const anon_3_UNIT_MCV: anon_3 = 16;
pub const anon_3_UNIT_BIKE: anon_3 = 17;
pub const anon_3_UNIT_TRIC: anon_3 = 18;
pub const anon_3_UNIT_TREX: anon_3 = 19;
pub const anon_3_UNIT_RAPT: anon_3 = 20;
pub const anon_3_UNIT_STEG: anon_3 = 21;
pub const anon_3_UNIT_COUNT: anon_3 = 22;
pub const anon_3_UNIT_FIRST: anon_3 = 0;
pub type anon_4 = i32;
pub const anon_4_AIRCRAFT_TRANSPORT: anon_4 = 0;
pub const anon_4_AIRCRAFT_A10: anon_4 = 1;
pub const anon_4_AIRCRAFT_HELICOPTER: anon_4 = 2;
pub const anon_4_AIRCRAFT_CARGO: anon_4 = 3;
pub const anon_4_AIRCRAFT_ORCA: anon_4 = 4;
pub const anon_4_AIRCRAFT_COUNT: anon_4 = 5;
pub const anon_4_AIRCRAFT_NONE: anon_4 = -1;
pub const anon_4_AIRCRAFT_FIRST: anon_4 = 0;
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 0;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 1;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 2;
pub const WeaponType_WEAPON_M16: WeaponType = 3;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_FLAMETHROWER: WeaponType = 5;
pub const WeaponType_WEAPON_FLAME_TONGUE: WeaponType = 6;
pub const WeaponType_WEAPON_CHEMSPRAY: WeaponType = 7;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 8;
pub const WeaponType_WEAPON_75MM: WeaponType = 9;
pub const WeaponType_WEAPON_105MM: WeaponType = 10;
pub const WeaponType_WEAPON_120MM: WeaponType = 11;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 12;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 13;
pub const WeaponType_WEAPON_MLRS: WeaponType = 14;
pub const WeaponType_WEAPON_155MM: WeaponType = 15;
pub const WeaponType_WEAPON_M60MG: WeaponType = 16;
pub const WeaponType_WEAPON_TOMAHAWK: WeaponType = 17;
pub const WeaponType_WEAPON_TOW_TWO: WeaponType = 18;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 19;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_NIKE: WeaponType = 21;
pub const WeaponType_WEAPON_HONEST_JOHN: WeaponType = 22;
pub const WeaponType_WEAPON_STEG: WeaponType = 23;
pub const WeaponType_WEAPON_TREX: WeaponType = 24;
pub const WeaponType_WEAPON_COUNT: WeaponType = 25;
pub type anon_5 = i32;
pub const anon_5_FACING_NONE: anon_5 = -1;
pub const anon_5_FACING_N: anon_5 = 0;
pub const anon_5_FACING_NE: anon_5 = 1;
pub const anon_5_FACING_E: anon_5 = 2;
pub const anon_5_FACING_SE: anon_5 = 3;
pub const anon_5_FACING_S: anon_5 = 4;
pub const anon_5_FACING_SW: anon_5 = 5;
pub const anon_5_FACING_W: anon_5 = 6;
pub const anon_5_FACING_NW: anon_5 = 7;
pub const anon_5_FACING_COUNT: anon_5 = 8;
pub const anon_5_FACING_FIRST: anon_5 = 0;
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
pub type VocType = c_char;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_RAMBO_PRESENT: VocType = 0;
pub const VocType_VOC_RAMBO_CMON: VocType = 1;
pub const VocType_VOC_RAMBO_UGOTIT: VocType = 2;
pub const VocType_VOC_RAMBO_COMIN: VocType = 3;
pub const VocType_VOC_RAMBO_LAUGH: VocType = 4;
pub const VocType_VOC_RAMBO_LEFTY: VocType = 5;
pub const VocType_VOC_RAMBO_NOPROB: VocType = 6;
pub const VocType_VOC_RAMBO_ONIT: VocType = 7;
pub const VocType_VOC_RAMBO_YELL: VocType = 8;
pub const VocType_VOC_RAMBO_ROCK: VocType = 9;
pub const VocType_VOC_RAMBO_TUFF: VocType = 10;
pub const VocType_VOC_RAMBO_YEA: VocType = 11;
pub const VocType_VOC_RAMBO_YES: VocType = 12;
pub const VocType_VOC_RAMBO_YO: VocType = 13;
pub const VocType_VOC_GIRL_OKAY: VocType = 14;
pub const VocType_VOC_GIRL_YEAH: VocType = 15;
pub const VocType_VOC_GUY_OKAY: VocType = 16;
pub const VocType_VOC_GUY_YEAH: VocType = 17;
pub const VocType_VOC_2DANGER: VocType = 18;
pub const VocType_VOC_ACKNOWL: VocType = 19;
pub const VocType_VOC_AFFIRM: VocType = 20;
pub const VocType_VOC_AWAIT: VocType = 21;
pub const VocType_VOC_MOVEOUT: VocType = 22;
pub const VocType_VOC_NEGATIVE: VocType = 23;
pub const VocType_VOC_NO_PROB: VocType = 24;
pub const VocType_VOC_READY: VocType = 25;
pub const VocType_VOC_REPORT: VocType = 26;
pub const VocType_VOC_RIGHT_AWAY: VocType = 27;
pub const VocType_VOC_ROGER: VocType = 28;
pub const VocType_VOC_UGOTIT: VocType = 29;
pub const VocType_VOC_UNIT: VocType = 30;
pub const VocType_VOC_VEHIC: VocType = 31;
pub const VocType_VOC_YESSIR: VocType = 32;
pub const VocType_VOC_BAZOOKA: VocType = 33;
pub const VocType_VOC_BLEEP: VocType = 34;
pub const VocType_VOC_BOMB1: VocType = 35;
pub const VocType_VOC_BUTTON: VocType = 36;
pub const VocType_VOC_RADAR_ON: VocType = 37;
pub const VocType_VOC_CONSTRUCTION: VocType = 38;
pub const VocType_VOC_CRUMBLE: VocType = 39;
pub const VocType_VOC_FLAMER1: VocType = 40;
pub const VocType_VOC_RIFLE: VocType = 41;
pub const VocType_VOC_M60: VocType = 42;
pub const VocType_VOC_GUN20: VocType = 43;
pub const VocType_VOC_M60A: VocType = 44;
pub const VocType_VOC_MINI: VocType = 45;
pub const VocType_VOC_RELOAD: VocType = 46;
pub const VocType_VOC_SLAM: VocType = 47;
pub const VocType_VOC_HVYGUN10: VocType = 48;
pub const VocType_VOC_ION_CANNON: VocType = 49;
pub const VocType_VOC_MGUN11: VocType = 50;
pub const VocType_VOC_MGUN2: VocType = 51;
pub const VocType_VOC_NUKE_FIRE: VocType = 52;
pub const VocType_VOC_NUKE_EXPLODE: VocType = 53;
pub const VocType_VOC_LASER: VocType = 54;
pub const VocType_VOC_LASER_POWER: VocType = 55;
pub const VocType_VOC_RADAR_OFF: VocType = 56;
pub const VocType_VOC_SNIPER: VocType = 57;
pub const VocType_VOC_ROCKET1: VocType = 58;
pub const VocType_VOC_ROCKET2: VocType = 59;
pub const VocType_VOC_MOTOR: VocType = 60;
pub const VocType_VOC_SCOLD: VocType = 61;
pub const VocType_VOC_SIDEBAR_OPEN: VocType = 62;
pub const VocType_VOC_SIDEBAR_CLOSE: VocType = 63;
pub const VocType_VOC_SQUISH2: VocType = 64;
pub const VocType_VOC_TANK1: VocType = 65;
pub const VocType_VOC_TANK2: VocType = 66;
pub const VocType_VOC_TANK3: VocType = 67;
pub const VocType_VOC_TANK4: VocType = 68;
pub const VocType_VOC_UP: VocType = 69;
pub const VocType_VOC_DOWN: VocType = 70;
pub const VocType_VOC_TARGET: VocType = 71;
pub const VocType_VOC_SONAR: VocType = 72;
pub const VocType_VOC_TOSS: VocType = 73;
pub const VocType_VOC_CLOAK: VocType = 74;
pub const VocType_VOC_BURN: VocType = 75;
pub const VocType_VOC_TURRET: VocType = 76;
pub const VocType_VOC_XPLOBIG4: VocType = 77;
pub const VocType_VOC_XPLOBIG6: VocType = 78;
pub const VocType_VOC_XPLOBIG7: VocType = 79;
pub const VocType_VOC_XPLODE: VocType = 80;
pub const VocType_VOC_XPLOS: VocType = 81;
pub const VocType_VOC_XPLOSML2: VocType = 82;
pub const VocType_VOC_SCREAM1: VocType = 83;
pub const VocType_VOC_SCREAM3: VocType = 84;
pub const VocType_VOC_SCREAM4: VocType = 85;
pub const VocType_VOC_SCREAM5: VocType = 86;
pub const VocType_VOC_SCREAM6: VocType = 87;
pub const VocType_VOC_SCREAM7: VocType = 88;
pub const VocType_VOC_SCREAM10: VocType = 89;
pub const VocType_VOC_SCREAM11: VocType = 90;
pub const VocType_VOC_SCREAM12: VocType = 91;
pub const VocType_VOC_YELL1: VocType = 92;
pub const VocType_VOC_YES: VocType = 93;
pub const VocType_VOC_COMMANDER: VocType = 94;
pub const VocType_VOC_HELLO: VocType = 95;
pub const VocType_VOC_HMMM: VocType = 96;
pub const VocType_VOC_EXCELLENT3: VocType = 97;
pub const VocType_VOC_OF_COURSE: VocType = 98;
pub const VocType_VOC_YESYES: VocType = 99;
pub const VocType_VOC_QUIP1: VocType = 100;
pub const VocType_VOC_THANKS: VocType = 101;
pub const VocType_VOC_CASHTURN: VocType = 102;
pub const VocType_VOC_BLEEPY3: VocType = 103;
pub const VocType_VOC_DINOMOUT: VocType = 104;
pub const VocType_VOC_DINOYES: VocType = 105;
pub const VocType_VOC_DINOATK1: VocType = 106;
pub const VocType_VOC_DINODIE1: VocType = 107;
pub const VocType_VOC_BEACON: VocType = 108;
pub const VocType_VOC_COUNT: VocType = 109;
pub const VocType_VOC_BUILD_SELECT: VocType = 71;
pub const VocType_VOC_FIRST: VocType = 0;
pub type VoxType = c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_DEAD_GDI: VoxType = 7;
pub const VoxType_VOX_DEAD_NOD: VoxType = 8;
pub const VoxType_VOX_DEAD_CIV: VoxType = 9;
pub const VoxType_VOX_NO_CASH: VoxType = 10;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 11;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 12;
pub const VoxType_VOX_CANCELED: VoxType = 13;
pub const VoxType_VOX_BUILDING: VoxType = 14;
pub const VoxType_VOX_LOW_POWER: VoxType = 15;
pub const VoxType_VOX_NO_POWER: VoxType = 16;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 17;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 18;
pub const VoxType_VOX_INCOMING_MISSILE: VoxType = 19;
pub const VoxType_VOX_ENEMY_PLANES: VoxType = 20;
pub const VoxType_VOX_INCOMING_NUKE: VoxType = 21;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 22;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 23;
pub const VoxType_VOX_NOD_CAPTURED: VoxType = 24;
pub const VoxType_VOX_GDI_CAPTURED: VoxType = 25;
pub const VoxType_VOX_ION_CHARGING: VoxType = 26;
pub const VoxType_VOX_ION_READY: VoxType = 27;
pub const VoxType_VOX_NUKE_AVAILABLE: VoxType = 28;
pub const VoxType_VOX_NUKE_LAUNCHED: VoxType = 29;
pub const VoxType_VOX_UNIT_LOST: VoxType = 30;
pub const VoxType_VOX_STRUCTURE_LOST: VoxType = 31;
pub const VoxType_VOX_NEED_HARVESTER: VoxType = 32;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 33;
pub const VoxType_VOX_AIRSTRIKE_READY: VoxType = 34;
pub const VoxType_VOX_NOT_READY: VoxType = 35;
pub const VoxType_VOX_TRANSPORT_SIGHTED: VoxType = 36;
pub const VoxType_VOX_TRANSPORT_LOADED: VoxType = 37;
pub const VoxType_VOX_PREPARE: VoxType = 38;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 39;
pub const VoxType_VOX_SUSPENDED: VoxType = 40;
pub const VoxType_VOX_REPAIRING: VoxType = 41;
pub const VoxType_VOX_ENEMY_STRUCTURE: VoxType = 42;
pub const VoxType_VOX_GDI_STRUCTURE: VoxType = 43;
pub const VoxType_VOX_NOD_STRUCTURE: VoxType = 44;
pub const VoxType_VOX_ENEMY_UNIT: VoxType = 45;
pub const VoxType_VOX_COUNT: VoxType = 46;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
pub type BulletType = c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_SNIPER: BulletType = 0;
pub const BulletType_BULLET_BULLET: BulletType = 1;
pub const BulletType_BULLET_APDS: BulletType = 2;
pub const BulletType_BULLET_HE: BulletType = 3;
pub const BulletType_BULLET_SSM: BulletType = 4;
pub const BulletType_BULLET_SSM2: BulletType = 5;
pub const BulletType_BULLET_SAM: BulletType = 6;
pub const BulletType_BULLET_TOW: BulletType = 7;
pub const BulletType_BULLET_FLAME: BulletType = 8;
pub const BulletType_BULLET_CHEMSPRAY: BulletType = 9;
pub const BulletType_BULLET_NAPALM: BulletType = 10;
pub const BulletType_BULLET_GRENADE: BulletType = 11;
pub const BulletType_BULLET_LASER: BulletType = 12;
pub const BulletType_BULLET_NUKE_UP: BulletType = 13;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 14;
pub const BulletType_BULLET_HONEST_JOHN: BulletType = 15;
pub const BulletType_BULLET_SPREADFIRE: BulletType = 16;
pub const BulletType_BULLET_HEADBUTT: BulletType = 17;
pub const BulletType_BULLET_TREXBITE: BulletType = 18;
pub const BulletType_BULLET_COUNT: BulletType = 19;
pub const BulletType_BULLET_FIRST: BulletType = 0;
pub type SmudgeType = c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_GRENADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_FRAG2: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_NAPALM1: AnimType = 8;
pub const AnimType_ANIM_NAPALM2: AnimType = 9;
pub const AnimType_ANIM_NAPALM3: AnimType = 10;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 11;
pub const AnimType_ANIM_PIFF: AnimType = 12;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 13;
pub const AnimType_ANIM_FLAME_N: AnimType = 14;
pub const AnimType_ANIM_FLAME_NE: AnimType = 15;
pub const AnimType_ANIM_FLAME_E: AnimType = 16;
pub const AnimType_ANIM_FLAME_SE: AnimType = 17;
pub const AnimType_ANIM_FLAME_S: AnimType = 18;
pub const AnimType_ANIM_FLAME_SW: AnimType = 19;
pub const AnimType_ANIM_FLAME_W: AnimType = 20;
pub const AnimType_ANIM_FLAME_NW: AnimType = 21;
pub const AnimType_ANIM_CHEM_N: AnimType = 22;
pub const AnimType_ANIM_CHEM_NE: AnimType = 23;
pub const AnimType_ANIM_CHEM_E: AnimType = 24;
pub const AnimType_ANIM_CHEM_SE: AnimType = 25;
pub const AnimType_ANIM_CHEM_S: AnimType = 26;
pub const AnimType_ANIM_CHEM_SW: AnimType = 27;
pub const AnimType_ANIM_CHEM_W: AnimType = 28;
pub const AnimType_ANIM_CHEM_NW: AnimType = 29;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 30;
pub const AnimType_ANIM_FIRE_MED: AnimType = 31;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 32;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 33;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 34;
pub const AnimType_ANIM_SMOKE_M: AnimType = 35;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 36;
pub const AnimType_ANIM_BURN_MED: AnimType = 37;
pub const AnimType_ANIM_BURN_BIG: AnimType = 38;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 39;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 40;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 41;
pub const AnimType_ANIM_SAM_N: AnimType = 42;
pub const AnimType_ANIM_SAM_NE: AnimType = 43;
pub const AnimType_ANIM_SAM_E: AnimType = 44;
pub const AnimType_ANIM_SAM_SE: AnimType = 45;
pub const AnimType_ANIM_SAM_S: AnimType = 46;
pub const AnimType_ANIM_SAM_SW: AnimType = 47;
pub const AnimType_ANIM_SAM_W: AnimType = 48;
pub const AnimType_ANIM_SAM_NW: AnimType = 49;
pub const AnimType_ANIM_GUN_N: AnimType = 50;
pub const AnimType_ANIM_GUN_NE: AnimType = 51;
pub const AnimType_ANIM_GUN_E: AnimType = 52;
pub const AnimType_ANIM_GUN_SE: AnimType = 53;
pub const AnimType_ANIM_GUN_S: AnimType = 54;
pub const AnimType_ANIM_GUN_SW: AnimType = 55;
pub const AnimType_ANIM_GUN_W: AnimType = 56;
pub const AnimType_ANIM_GUN_NW: AnimType = 57;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 58;
pub const AnimType_ANIM_ION_CANNON: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 61;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 62;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 63;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 64;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 65;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 66;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 67;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 68;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 69;
pub const AnimType_ANIM_ATOM_DOOR: AnimType = 70;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 71;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 72;
pub const AnimType_ANIM_TRIC_DIE: AnimType = 73;
pub const AnimType_ANIM_TREX_DIE: AnimType = 74;
pub const AnimType_ANIM_STEG_DIE: AnimType = 75;
pub const AnimType_ANIM_RAPT_DIE: AnimType = 76;
pub const AnimType_ANIM_CHEM_BALL: AnimType = 77;
pub const AnimType_ANIM_FLAG: AnimType = 78;
pub const AnimType_ANIM_BEACON: AnimType = 79;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 80;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 81;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 82;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 83;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_COUNT: AnimType = 85;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type BStateType = c_char;
pub const BStateType_BSTATE_NONE: BStateType = -1;
pub const BStateType_BSTATE_CONSTRUCTION: BStateType = 0;
pub const BStateType_BSTATE_IDLE: BStateType = 1;
pub const BStateType_BSTATE_ACTIVE: BStateType = 2;
pub const BStateType_BSTATE_FULL: BStateType = 3;
pub const BStateType_BSTATE_AUX1: BStateType = 4;
pub const BStateType_BSTATE_AUX2: BStateType = 5;
pub const BStateType_BSTATE_COUNT: BStateType = 6;
pub type CloakType = u8;
pub const CloakType_UNCLOAKED: CloakType = 0;
pub const CloakType_CLOAKING: CloakType = 1;
pub const CloakType_CLOAKED: CloakType = 2;
pub const CloakType_UNCLOAKING: CloakType = 3;
pub type MissionType = c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_LASTPOINT: TextPrintType = 0;
pub const TextPrintType_TPF_6POINT: TextPrintType = 1;
pub const TextPrintType_TPF_8POINT: TextPrintType = 2;
pub const TextPrintType_TPF_3POINT: TextPrintType = 3;
pub const TextPrintType_TPF_LED: TextPrintType = 4;
pub const TextPrintType_TPF_VCR: TextPrintType = 5;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_MAP: TextPrintType = 7;
pub const TextPrintType_TPF_GREEN12: TextPrintType = 8;
pub const TextPrintType_TPF_GREEN12_GRAD: TextPrintType = 9;
pub const TextPrintType_TPF_LASTSHADOW: TextPrintType = 0;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_DROPSHADOW: TextPrintType = 32;
pub const TextPrintType_TPF_FULLSHADOW: TextPrintType = 64;
pub const TextPrintType_TPF_LIGHTSHADOW: TextPrintType = 128;
pub const TextPrintType_TPF_CENTER: TextPrintType = 256;
pub const TextPrintType_TPF_RIGHT: TextPrintType = 512;
pub const TextPrintType_TPF_MEDIUM_COLOR: TextPrintType = 4096;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub type RadarEnum = u8;
pub const RadarEnum_RADAR_NONE: RadarEnum = 0;
pub const RadarEnum_RADAR_OFF: RadarEnum = 1;
pub const RadarEnum_RADAR_ON: RadarEnum = 2;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type TemplateType = u8;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_SHORE1: TemplateType = 3;
pub const TemplateType_TEMPLATE_SHORE2: TemplateType = 4;
pub const TemplateType_TEMPLATE_SHORE3: TemplateType = 5;
pub const TemplateType_TEMPLATE_SHORE4: TemplateType = 6;
pub const TemplateType_TEMPLATE_SHORE5: TemplateType = 7;
pub const TemplateType_TEMPLATE_SHORE11: TemplateType = 8;
pub const TemplateType_TEMPLATE_SHORE12: TemplateType = 9;
pub const TemplateType_TEMPLATE_SHORE13: TemplateType = 10;
pub const TemplateType_TEMPLATE_SHORE14: TemplateType = 11;
pub const TemplateType_TEMPLATE_SHORE15: TemplateType = 12;
pub const TemplateType_TEMPLATE_SLOPE1: TemplateType = 13;
pub const TemplateType_TEMPLATE_SLOPE2: TemplateType = 14;
pub const TemplateType_TEMPLATE_SLOPE3: TemplateType = 15;
pub const TemplateType_TEMPLATE_SLOPE4: TemplateType = 16;
pub const TemplateType_TEMPLATE_SLOPE5: TemplateType = 17;
pub const TemplateType_TEMPLATE_SLOPE6: TemplateType = 18;
pub const TemplateType_TEMPLATE_SLOPE7: TemplateType = 19;
pub const TemplateType_TEMPLATE_SLOPE8: TemplateType = 20;
pub const TemplateType_TEMPLATE_SLOPE9: TemplateType = 21;
pub const TemplateType_TEMPLATE_SLOPE10: TemplateType = 22;
pub const TemplateType_TEMPLATE_SLOPE11: TemplateType = 23;
pub const TemplateType_TEMPLATE_SLOPE12: TemplateType = 24;
pub const TemplateType_TEMPLATE_SLOPE13: TemplateType = 25;
pub const TemplateType_TEMPLATE_SLOPE14: TemplateType = 26;
pub const TemplateType_TEMPLATE_SLOPE15: TemplateType = 27;
pub const TemplateType_TEMPLATE_SLOPE16: TemplateType = 28;
pub const TemplateType_TEMPLATE_SLOPE17: TemplateType = 29;
pub const TemplateType_TEMPLATE_SLOPE18: TemplateType = 30;
pub const TemplateType_TEMPLATE_SLOPE19: TemplateType = 31;
pub const TemplateType_TEMPLATE_SLOPE20: TemplateType = 32;
pub const TemplateType_TEMPLATE_SLOPE21: TemplateType = 33;
pub const TemplateType_TEMPLATE_SLOPE22: TemplateType = 34;
pub const TemplateType_TEMPLATE_SLOPE23: TemplateType = 35;
pub const TemplateType_TEMPLATE_SLOPE24: TemplateType = 36;
pub const TemplateType_TEMPLATE_SLOPE25: TemplateType = 37;
pub const TemplateType_TEMPLATE_SLOPE26: TemplateType = 38;
pub const TemplateType_TEMPLATE_SLOPE27: TemplateType = 39;
pub const TemplateType_TEMPLATE_SLOPE28: TemplateType = 40;
pub const TemplateType_TEMPLATE_SLOPE29: TemplateType = 41;
pub const TemplateType_TEMPLATE_SLOPE30: TemplateType = 42;
pub const TemplateType_TEMPLATE_SLOPE31: TemplateType = 43;
pub const TemplateType_TEMPLATE_SLOPE32: TemplateType = 44;
pub const TemplateType_TEMPLATE_SLOPE33: TemplateType = 45;
pub const TemplateType_TEMPLATE_SLOPE34: TemplateType = 46;
pub const TemplateType_TEMPLATE_SLOPE35: TemplateType = 47;
pub const TemplateType_TEMPLATE_SLOPE36: TemplateType = 48;
pub const TemplateType_TEMPLATE_SLOPE37: TemplateType = 49;
pub const TemplateType_TEMPLATE_SLOPE38: TemplateType = 50;
pub const TemplateType_TEMPLATE_SHORE32: TemplateType = 51;
pub const TemplateType_TEMPLATE_SHORE33: TemplateType = 52;
pub const TemplateType_TEMPLATE_SHORE20: TemplateType = 53;
pub const TemplateType_TEMPLATE_SHORE21: TemplateType = 54;
pub const TemplateType_TEMPLATE_SHORE22: TemplateType = 55;
pub const TemplateType_TEMPLATE_SHORE23: TemplateType = 56;
pub const TemplateType_TEMPLATE_BRUSH1: TemplateType = 57;
pub const TemplateType_TEMPLATE_BRUSH2: TemplateType = 58;
pub const TemplateType_TEMPLATE_BRUSH3: TemplateType = 59;
pub const TemplateType_TEMPLATE_BRUSH4: TemplateType = 60;
pub const TemplateType_TEMPLATE_BRUSH5: TemplateType = 61;
pub const TemplateType_TEMPLATE_BRUSH6: TemplateType = 62;
pub const TemplateType_TEMPLATE_BRUSH7: TemplateType = 63;
pub const TemplateType_TEMPLATE_BRUSH8: TemplateType = 64;
pub const TemplateType_TEMPLATE_BRUSH9: TemplateType = 65;
pub const TemplateType_TEMPLATE_BRUSH10: TemplateType = 66;
pub const TemplateType_TEMPLATE_PATCH1: TemplateType = 67;
pub const TemplateType_TEMPLATE_PATCH2: TemplateType = 68;
pub const TemplateType_TEMPLATE_PATCH3: TemplateType = 69;
pub const TemplateType_TEMPLATE_PATCH4: TemplateType = 70;
pub const TemplateType_TEMPLATE_PATCH5: TemplateType = 71;
pub const TemplateType_TEMPLATE_PATCH6: TemplateType = 72;
pub const TemplateType_TEMPLATE_PATCH7: TemplateType = 73;
pub const TemplateType_TEMPLATE_PATCH8: TemplateType = 74;
pub const TemplateType_TEMPLATE_SHORE16: TemplateType = 75;
pub const TemplateType_TEMPLATE_SHORE17: TemplateType = 76;
pub const TemplateType_TEMPLATE_SHORE18: TemplateType = 77;
pub const TemplateType_TEMPLATE_SHORE19: TemplateType = 78;
pub const TemplateType_TEMPLATE_PATCH13: TemplateType = 79;
pub const TemplateType_TEMPLATE_PATCH14: TemplateType = 80;
pub const TemplateType_TEMPLATE_PATCH15: TemplateType = 81;
pub const TemplateType_TEMPLATE_BOULDER1: TemplateType = 82;
pub const TemplateType_TEMPLATE_BOULDER2: TemplateType = 83;
pub const TemplateType_TEMPLATE_BOULDER3: TemplateType = 84;
pub const TemplateType_TEMPLATE_BOULDER4: TemplateType = 85;
pub const TemplateType_TEMPLATE_BOULDER5: TemplateType = 86;
pub const TemplateType_TEMPLATE_BOULDER6: TemplateType = 87;
pub const TemplateType_TEMPLATE_SHORE6: TemplateType = 88;
pub const TemplateType_TEMPLATE_SHORE7: TemplateType = 89;
pub const TemplateType_TEMPLATE_SHORE8: TemplateType = 90;
pub const TemplateType_TEMPLATE_SHORE9: TemplateType = 91;
pub const TemplateType_TEMPLATE_SHORE10: TemplateType = 92;
pub const TemplateType_TEMPLATE_ROAD1: TemplateType = 93;
pub const TemplateType_TEMPLATE_ROAD2: TemplateType = 94;
pub const TemplateType_TEMPLATE_ROAD3: TemplateType = 95;
pub const TemplateType_TEMPLATE_ROAD4: TemplateType = 96;
pub const TemplateType_TEMPLATE_ROAD5: TemplateType = 97;
pub const TemplateType_TEMPLATE_ROAD6: TemplateType = 98;
pub const TemplateType_TEMPLATE_ROAD7: TemplateType = 99;
pub const TemplateType_TEMPLATE_ROAD8: TemplateType = 100;
pub const TemplateType_TEMPLATE_ROAD9: TemplateType = 101;
pub const TemplateType_TEMPLATE_ROAD10: TemplateType = 102;
pub const TemplateType_TEMPLATE_ROAD11: TemplateType = 103;
pub const TemplateType_TEMPLATE_ROAD12: TemplateType = 104;
pub const TemplateType_TEMPLATE_ROAD13: TemplateType = 105;
pub const TemplateType_TEMPLATE_ROAD14: TemplateType = 106;
pub const TemplateType_TEMPLATE_ROAD15: TemplateType = 107;
pub const TemplateType_TEMPLATE_ROAD16: TemplateType = 108;
pub const TemplateType_TEMPLATE_ROAD17: TemplateType = 109;
pub const TemplateType_TEMPLATE_ROAD18: TemplateType = 110;
pub const TemplateType_TEMPLATE_ROAD19: TemplateType = 111;
pub const TemplateType_TEMPLATE_ROAD20: TemplateType = 112;
pub const TemplateType_TEMPLATE_ROAD21: TemplateType = 113;
pub const TemplateType_TEMPLATE_ROAD22: TemplateType = 114;
pub const TemplateType_TEMPLATE_ROAD23: TemplateType = 115;
pub const TemplateType_TEMPLATE_ROAD24: TemplateType = 116;
pub const TemplateType_TEMPLATE_ROAD25: TemplateType = 117;
pub const TemplateType_TEMPLATE_ROAD26: TemplateType = 118;
pub const TemplateType_TEMPLATE_ROAD27: TemplateType = 119;
pub const TemplateType_TEMPLATE_ROAD28: TemplateType = 120;
pub const TemplateType_TEMPLATE_ROAD29: TemplateType = 121;
pub const TemplateType_TEMPLATE_ROAD30: TemplateType = 122;
pub const TemplateType_TEMPLATE_ROAD31: TemplateType = 123;
pub const TemplateType_TEMPLATE_ROAD32: TemplateType = 124;
pub const TemplateType_TEMPLATE_ROAD33: TemplateType = 125;
pub const TemplateType_TEMPLATE_ROAD34: TemplateType = 126;
pub const TemplateType_TEMPLATE_ROAD35: TemplateType = 127;
pub const TemplateType_TEMPLATE_ROAD36: TemplateType = 128;
pub const TemplateType_TEMPLATE_ROAD37: TemplateType = 129;
pub const TemplateType_TEMPLATE_ROAD38: TemplateType = 130;
pub const TemplateType_TEMPLATE_ROAD39: TemplateType = 131;
pub const TemplateType_TEMPLATE_ROAD40: TemplateType = 132;
pub const TemplateType_TEMPLATE_ROAD41: TemplateType = 133;
pub const TemplateType_TEMPLATE_ROAD42: TemplateType = 134;
pub const TemplateType_TEMPLATE_ROAD43: TemplateType = 135;
pub const TemplateType_TEMPLATE_RIVER1: TemplateType = 136;
pub const TemplateType_TEMPLATE_RIVER2: TemplateType = 137;
pub const TemplateType_TEMPLATE_RIVER3: TemplateType = 138;
pub const TemplateType_TEMPLATE_RIVER4: TemplateType = 139;
pub const TemplateType_TEMPLATE_RIVER5: TemplateType = 140;
pub const TemplateType_TEMPLATE_RIVER6: TemplateType = 141;
pub const TemplateType_TEMPLATE_RIVER7: TemplateType = 142;
pub const TemplateType_TEMPLATE_RIVER8: TemplateType = 143;
pub const TemplateType_TEMPLATE_RIVER9: TemplateType = 144;
pub const TemplateType_TEMPLATE_RIVER10: TemplateType = 145;
pub const TemplateType_TEMPLATE_RIVER11: TemplateType = 146;
pub const TemplateType_TEMPLATE_RIVER12: TemplateType = 147;
pub const TemplateType_TEMPLATE_RIVER13: TemplateType = 148;
pub const TemplateType_TEMPLATE_RIVER14: TemplateType = 149;
pub const TemplateType_TEMPLATE_RIVER15: TemplateType = 150;
pub const TemplateType_TEMPLATE_RIVER16: TemplateType = 151;
pub const TemplateType_TEMPLATE_RIVER17: TemplateType = 152;
pub const TemplateType_TEMPLATE_RIVER18: TemplateType = 153;
pub const TemplateType_TEMPLATE_RIVER19: TemplateType = 154;
pub const TemplateType_TEMPLATE_RIVER20: TemplateType = 155;
pub const TemplateType_TEMPLATE_RIVER21: TemplateType = 156;
pub const TemplateType_TEMPLATE_RIVER22: TemplateType = 157;
pub const TemplateType_TEMPLATE_RIVER23: TemplateType = 158;
pub const TemplateType_TEMPLATE_RIVER24: TemplateType = 159;
pub const TemplateType_TEMPLATE_RIVER25: TemplateType = 160;
pub const TemplateType_TEMPLATE_FORD1: TemplateType = 161;
pub const TemplateType_TEMPLATE_FORD2: TemplateType = 162;
pub const TemplateType_TEMPLATE_FALLS1: TemplateType = 163;
pub const TemplateType_TEMPLATE_FALLS2: TemplateType = 164;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 165;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 166;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 167;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 168;
pub const TemplateType_TEMPLATE_BRIDGE3: TemplateType = 169;
pub const TemplateType_TEMPLATE_BRIDGE3D: TemplateType = 170;
pub const TemplateType_TEMPLATE_BRIDGE4: TemplateType = 171;
pub const TemplateType_TEMPLATE_BRIDGE4D: TemplateType = 172;
pub const TemplateType_TEMPLATE_SHORE24: TemplateType = 173;
pub const TemplateType_TEMPLATE_SHORE25: TemplateType = 174;
pub const TemplateType_TEMPLATE_SHORE26: TemplateType = 175;
pub const TemplateType_TEMPLATE_SHORE27: TemplateType = 176;
pub const TemplateType_TEMPLATE_SHORE28: TemplateType = 177;
pub const TemplateType_TEMPLATE_SHORE29: TemplateType = 178;
pub const TemplateType_TEMPLATE_SHORE30: TemplateType = 179;
pub const TemplateType_TEMPLATE_SHORE31: TemplateType = 180;
pub const TemplateType_TEMPLATE_PATCH16: TemplateType = 181;
pub const TemplateType_TEMPLATE_PATCH17: TemplateType = 182;
pub const TemplateType_TEMPLATE_PATCH18: TemplateType = 183;
pub const TemplateType_TEMPLATE_PATCH19: TemplateType = 184;
pub const TemplateType_TEMPLATE_PATCH20: TemplateType = 185;
pub const TemplateType_TEMPLATE_SHORE34: TemplateType = 186;
pub const TemplateType_TEMPLATE_SHORE35: TemplateType = 187;
pub const TemplateType_TEMPLATE_SHORE36: TemplateType = 188;
pub const TemplateType_TEMPLATE_SHORE37: TemplateType = 189;
pub const TemplateType_TEMPLATE_SHORE38: TemplateType = 190;
pub const TemplateType_TEMPLATE_SHORE39: TemplateType = 191;
pub const TemplateType_TEMPLATE_SHORE40: TemplateType = 192;
pub const TemplateType_TEMPLATE_SHORE41: TemplateType = 193;
pub const TemplateType_TEMPLATE_SHORE42: TemplateType = 194;
pub const TemplateType_TEMPLATE_SHORE43: TemplateType = 195;
pub const TemplateType_TEMPLATE_SHORE44: TemplateType = 196;
pub const TemplateType_TEMPLATE_SHORE45: TemplateType = 197;
pub const TemplateType_TEMPLATE_SHORE46: TemplateType = 198;
pub const TemplateType_TEMPLATE_SHORE47: TemplateType = 199;
pub const TemplateType_TEMPLATE_SHORE48: TemplateType = 200;
pub const TemplateType_TEMPLATE_SHORE49: TemplateType = 201;
pub const TemplateType_TEMPLATE_SHORE50: TemplateType = 202;
pub const TemplateType_TEMPLATE_SHORE51: TemplateType = 203;
pub const TemplateType_TEMPLATE_SHORE52: TemplateType = 204;
pub const TemplateType_TEMPLATE_SHORE53: TemplateType = 205;
pub const TemplateType_TEMPLATE_SHORE54: TemplateType = 206;
pub const TemplateType_TEMPLATE_SHORE55: TemplateType = 207;
pub const TemplateType_TEMPLATE_SHORE56: TemplateType = 208;
pub const TemplateType_TEMPLATE_SHORE57: TemplateType = 209;
pub const TemplateType_TEMPLATE_SHORE58: TemplateType = 210;
pub const TemplateType_TEMPLATE_SHORE59: TemplateType = 211;
pub const TemplateType_TEMPLATE_SHORE60: TemplateType = 212;
pub const TemplateType_TEMPLATE_SHORE61: TemplateType = 213;
pub const TemplateType_TEMPLATE_SHORE62: TemplateType = 214;
pub const TemplateType_TEMPLATE_SHORE63: TemplateType = 215;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 216;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub type GameStateRequestEnum = u32;
pub const GameStateRequestEnum_GAME_STATE_NONE: GameStateRequestEnum = 0;
pub const GameStateRequestEnum_GAME_STATE_STATIC_MAP: GameStateRequestEnum = 1;
pub const GameStateRequestEnum_GAME_STATE_DYNAMIC_MAP: GameStateRequestEnum = 2;
pub const GameStateRequestEnum_GAME_STATE_LAYERS: GameStateRequestEnum = 3;
pub const GameStateRequestEnum_GAME_STATE_SIDEBAR: GameStateRequestEnum = 4;
pub const GameStateRequestEnum_GAME_STATE_PLACEMENT: GameStateRequestEnum = 5;
pub const GameStateRequestEnum_GAME_STATE_SHROUD: GameStateRequestEnum = 6;
pub const GameStateRequestEnum_GAME_STATE_OCCUPIER: GameStateRequestEnum = 7;
pub const GameStateRequestEnum_GAME_STATE_PLAYER_INFO: GameStateRequestEnum = 8;
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCStaticCellStruct {
    pub TemplateTypeName: [c_char; 32],
    pub IconNumber: i32,
}
pub type CnCTheaterType = i32;
pub const CnCTheaterType_CNC_THEATER_NONE: CnCTheaterType = -1;
pub const CnCTheaterType_CNC_THEATER_DESERT: CnCTheaterType = 0;
pub const CnCTheaterType_CNC_THEATER_JUNGLE: CnCTheaterType = 1;
pub const CnCTheaterType_CNC_THEATER_TEMPERATE: CnCTheaterType = 2;
pub const CnCTheaterType_CNC_THEATER_WINTER: CnCTheaterType = 3;
pub const CnCTheaterType_CNC_THEATER_COUNT: CnCTheaterType = 4;
pub const CnCTheaterType_CNC_THEATER_FIRST: CnCTheaterType = 0;
#[repr(C, packed(1))]
#[derive(Copy, Clone)]
pub struct CNCMapDataStruct {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub OriginalMapCellX: i32,
    pub OriginalMapCellY: i32,
    pub OriginalMapCellWidth: i32,
    pub OriginalMapCellHeight: i32,
    pub Theater: CnCTheaterType,
    pub ScenarioName: [c_char; 512],
    pub StaticCells: [CNCStaticCellStruct; 16384],
}
impl Default for CNCMapDataStruct {
    fn default() -> Self {
        unsafe {
            CNCMapDataStruct {
                MapCellX: 0_i32,
                MapCellY: 0_i32,
                MapCellWidth: 0_i32,
                MapCellHeight: 0_i32,
                OriginalMapCellX: 0_i32,
                OriginalMapCellY: 0_i32,
                OriginalMapCellWidth: 0_i32,
                OriginalMapCellHeight: 0_i32,
                Theater: 0_i32,
                ScenarioName: [(0 as c_char); 512],
                StaticCells: [<CNCStaticCellStruct>::default(); 16384],
            }
        }
    }
}
pub type DllObjectTypeEnum = u32;
pub const DllObjectTypeEnum_UNKNOWN: DllObjectTypeEnum = 0;
pub const DllObjectTypeEnum_INFANTRY: DllObjectTypeEnum = 1;
pub const DllObjectTypeEnum_UNIT: DllObjectTypeEnum = 2;
pub const DllObjectTypeEnum_AIRCRAFT: DllObjectTypeEnum = 3;
pub const DllObjectTypeEnum_BUILDING: DllObjectTypeEnum = 4;
pub const DllObjectTypeEnum_TERRAIN: DllObjectTypeEnum = 5;
pub const DllObjectTypeEnum_ANIM: DllObjectTypeEnum = 6;
pub const DllObjectTypeEnum_BULLET: DllObjectTypeEnum = 7;
pub const DllObjectTypeEnum_OVERLAY: DllObjectTypeEnum = 8;
pub const DllObjectTypeEnum_SMUDGE: DllObjectTypeEnum = 9;
pub const DllObjectTypeEnum_OBJECT: DllObjectTypeEnum = 10;
pub const DllObjectTypeEnum_SPECIAL: DllObjectTypeEnum = 11;
pub const DllObjectTypeEnum_INFANTRY_TYPE: DllObjectTypeEnum = 12;
pub const DllObjectTypeEnum_UNIT_TYPE: DllObjectTypeEnum = 13;
pub const DllObjectTypeEnum_AIRCRAFT_TYPE: DllObjectTypeEnum = 14;
pub const DllObjectTypeEnum_BUILDING_TYPE: DllObjectTypeEnum = 15;
pub const DllObjectTypeEnum_VESSEL: DllObjectTypeEnum = 16;
pub const DllObjectTypeEnum_VESSEL_TYPE: DllObjectTypeEnum = 17;
pub type DllActionTypeEnum = u8;
pub const DllActionTypeEnum_DAT_NONE: DllActionTypeEnum = 0;
pub const DllActionTypeEnum_DAT_MOVE: DllActionTypeEnum = 1;
pub const DllActionTypeEnum_DAT_NOMOVE: DllActionTypeEnum = 2;
pub const DllActionTypeEnum_DAT_ENTER: DllActionTypeEnum = 3;
pub const DllActionTypeEnum_DAT_SELF: DllActionTypeEnum = 4;
pub const DllActionTypeEnum_DAT_ATTACK: DllActionTypeEnum = 5;
pub const DllActionTypeEnum_DAT_ATTACK_OUT_OF_RANGE: DllActionTypeEnum = 6;
pub const DllActionTypeEnum_DAT_GUARD: DllActionTypeEnum = 7;
pub const DllActionTypeEnum_DAT_SELECT: DllActionTypeEnum = 8;
pub const DllActionTypeEnum_DAT_CAPTURE: DllActionTypeEnum = 9;
pub const DllActionTypeEnum_DAT_SABOTAGE: DllActionTypeEnum = 10;
pub const DllActionTypeEnum_DAT_HEAL: DllActionTypeEnum = 11;
pub const DllActionTypeEnum_DAT_DAMAGE: DllActionTypeEnum = 12;
pub const DllActionTypeEnum_DAT_TOGGLE_PRIMARY: DllActionTypeEnum = 13;
pub const DllActionTypeEnum_DAT_CANT_DEPLOY: DllActionTypeEnum = 14;
pub const DllActionTypeEnum_DAT_REPAIR: DllActionTypeEnum = 15;
pub const DllActionTypeEnum_DAT_CANT_REPAIR: DllActionTypeEnum = 16;
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCObjectLineStruct {
    pub X: i32,
    pub Y: i32,
    pub X1: i32,
    pub Y1: i32,
    pub Frame: i32,
    pub Color: u8,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VISIBLE_FLAGS_ALL_6_SyncCell<T>(T);
impl<T> std::ops::Deref for VISIBLE_FLAGS_ALL_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VISIBLE_FLAGS_ALL_6_SyncCell<T> {}
unsafe impl<T> Send for VISIBLE_FLAGS_ALL_6_SyncCell<T> {}

unsafe fn __static_init_VISIBLE_FLAGS_ALL_6() -> VISIBLE_FLAGS_ALL_6_SyncCell<u32> {
    VISIBLE_FLAGS_ALL_6_SyncCell(unsafe {  4294967295_u32 
    })
}

/// The static, initialised exactly once.
pub static VISIBLE_FLAGS_ALL_6: std::sync::OnceLock<VISIBLE_FLAGS_ALL_6_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VISIBLE_FLAGS_ALL_6_get() -> &'static u32 {
    &VISIBLE_FLAGS_ALL_6.get_or_init(|| unsafe { __static_init_VISIBLE_FLAGS_ALL_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VISIBLE_FLAGS_ALL_6_get_mut() -> &'static mut u32 {
    let cell = VISIBLE_FLAGS_ALL_6.get_or_init(|| unsafe { __static_init_VISIBLE_FLAGS_ALL_6() });
    &mut (*(cell as *const VISIBLE_FLAGS_ALL_6_SyncCell<u32> as *mut VISIBLE_FLAGS_ALL_6_SyncCell<u32>)).0
}
#[repr(C, packed(1))]
#[derive(Copy, Clone)]
pub struct CNCObjectStruct {
    pub CNCInternalObjectPointer: *mut c_void,
    pub TypeName: [c_char; 16],
    pub AssetName: [c_char; 16],
    pub Type: DllObjectTypeEnum,
    pub ID: i32,
    pub BaseObjectID: i32,
    pub BaseObjectType: DllObjectTypeEnum,
    pub PositionX: i32,
    pub PositionY: i32,
    pub Width: i32,
    pub Height: i32,
    pub Altitude: i32,
    pub SortOrder: i32,
    pub Scale: i32,
    pub DrawFlags: i32,
    pub MaxStrength: i16,
    pub Strength: i16,
    pub ShapeIndex: u16,
    pub CellX: u16,
    pub CellY: u16,
    pub CenterCoordX: u16,
    pub CenterCoordY: u16,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub DimensionX: u8,
    pub DimensionY: u8,
    pub Rotation: u8,
    pub MaxSpeed: u8,
    pub Owner: c_char,
    pub RemapColor: c_char,
    pub SubObject: c_char,
    pub IsSelectable: bool,
    pub IsSelectedMask: u32,
    pub IsRepairing: bool,
    pub IsDumping: bool,
    pub IsTheaterSpecific: bool,
    pub FlashingFlags: u32,
    pub Cloak: u8,
    pub CanRepair: bool,
    pub CanDemolish: bool,
    pub CanDemolishUnit: bool,
    pub OccupyList: [i16; 36],
    pub OccupyListLength: i32,
    pub Pips: [i32; 18],
    pub NumPips: i32,
    pub MaxPips: i32,
    pub Lines: [CNCObjectLineStruct; 3],
    pub NumLines: i32,
    pub RecentlyCreated: bool,
    pub IsALoaner: bool,
    pub IsFactory: bool,
    pub IsPrimaryFactory: bool,
    pub IsDeployable: bool,
    pub IsAntiGround: bool,
    pub IsAntiAircraft: bool,
    pub IsSubSurface: bool,
    pub IsNominal: bool,
    pub IsDog: bool,
    pub IsIronCurtain: bool,
    pub IsInFormation: bool,
    pub CanMove: [bool; 32],
    pub CanFire: [bool; 32],
    pub CanDeploy: bool,
    pub CanHarvest: bool,
    pub CanPlaceBombs: bool,
    pub IsFixedWingedAircraft: bool,
    pub IsFake: bool,
    pub ControlGroup: u8,
    pub VisibleFlags: u32,
    pub SpiedByFlags: u32,
    pub ProductionAssetName: [c_char; 16],
    pub OverrideDisplayName: *const c_char,
    pub ActionWithSelected: [DllActionTypeEnum; 32],
}
impl Default for CNCObjectStruct {
    fn default() -> Self {
        unsafe {
            CNCObjectStruct {
                CNCInternalObjectPointer: std::ptr::null_mut(),
                TypeName: [(0 as c_char); 16],
                AssetName: [(0 as c_char); 16],
                Type: 0_u32,
                ID: 0_i32,
                BaseObjectID: 0_i32,
                BaseObjectType: 0_u32,
                PositionX: 0_i32,
                PositionY: 0_i32,
                Width: 0_i32,
                Height: 0_i32,
                Altitude: 0_i32,
                SortOrder: 0_i32,
                Scale: 0_i32,
                DrawFlags: 0_i32,
                MaxStrength: 0_i16,
                Strength: 0_i16,
                ShapeIndex: 0_u16,
                CellX: 0_u16,
                CellY: 0_u16,
                CenterCoordX: 0_u16,
                CenterCoordY: 0_u16,
                SimLeptonX: 0_i16,
                SimLeptonY: 0_i16,
                DimensionX: 0_u8,
                DimensionY: 0_u8,
                Rotation: 0_u8,
                MaxSpeed: 0_u8,
                Owner: (0 as c_char),
                RemapColor: (0 as c_char),
                SubObject: (0 as c_char),
                IsSelectable: false,
                IsSelectedMask: 0_u32,
                IsRepairing: false,
                IsDumping: false,
                IsTheaterSpecific: false,
                FlashingFlags: 0_u32,
                Cloak: 0_u8,
                CanRepair: false,
                CanDemolish: false,
                CanDemolishUnit: false,
                OccupyList: [0_i16; 36],
                OccupyListLength: 0_i32,
                Pips: [0_i32; 18],
                NumPips: 0_i32,
                MaxPips: 0_i32,
                Lines: [<CNCObjectLineStruct>::default(); 3],
                NumLines: 0_i32,
                RecentlyCreated: false,
                IsALoaner: false,
                IsFactory: false,
                IsPrimaryFactory: false,
                IsDeployable: false,
                IsAntiGround: false,
                IsAntiAircraft: false,
                IsSubSurface: false,
                IsNominal: false,
                IsDog: false,
                IsIronCurtain: false,
                IsInFormation: false,
                CanMove: [false; 32],
                CanFire: [false; 32],
                CanDeploy: false,
                CanHarvest: false,
                CanPlaceBombs: false,
                IsFixedWingedAircraft: false,
                IsFake: false,
                ControlGroup: 0_u8,
                VisibleFlags: 0_u32,
                SpiedByFlags: 0_u32,
                ProductionAssetName: [(0 as c_char); 16],
                OverrideDisplayName: std::ptr::null(),
                ActionWithSelected: [0_u8; 32],
            }
        }
    }
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCObjectListStruct {
    pub Count: i32,
    pub Objects: [CNCObjectStruct; 1],
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCPlacementCellInfoStruct {
    pub PassesProximityCheck: bool,
    pub GenerallyClear: bool,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCPlacementInfoStruct {
    pub Count: i32,
    pub CellInfo: [CNCPlacementCellInfoStruct; 1],
}
pub type DllSuperweaponTypeEnum = u32;
pub const DllSuperweaponTypeEnum_SW_NONE: DllSuperweaponTypeEnum = 0;
pub const DllSuperweaponTypeEnum_SW_UNKNOWN: DllSuperweaponTypeEnum = 1;
pub const DllSuperweaponTypeEnum_SW_NUKE: DllSuperweaponTypeEnum = 2;
pub const DllSuperweaponTypeEnum_SW_AIR_STRIKE: DllSuperweaponTypeEnum = 3;
pub const DllSuperweaponTypeEnum_SW_ION_CANNON: DllSuperweaponTypeEnum = 4;
pub const DllSuperweaponTypeEnum_SW_SONAR_PULSE: DllSuperweaponTypeEnum = 5;
pub const DllSuperweaponTypeEnum_SW_CHRONOSPHERE: DllSuperweaponTypeEnum = 6;
pub const DllSuperweaponTypeEnum_SW_PARA_BOMB: DllSuperweaponTypeEnum = 7;
pub const DllSuperweaponTypeEnum_SW_PARA_INFANTRY: DllSuperweaponTypeEnum = 8;
pub const DllSuperweaponTypeEnum_SW_SPY_MISSION: DllSuperweaponTypeEnum = 9;
pub const DllSuperweaponTypeEnum_SW_IRON_CURTAIN: DllSuperweaponTypeEnum = 10;
pub const DllSuperweaponTypeEnum_SW_GPS: DllSuperweaponTypeEnum = 11;
pub const DllSuperweaponTypeEnum_SW_CHRONOSPHERE_DESTINATION: DllSuperweaponTypeEnum = 12;
#[repr(C, packed(1))]
#[derive(Copy, Clone)]
pub struct CNCSidebarEntryStruct {
    pub AssetName: [c_char; 16],
    pub BuildableType: i32,
    pub BuildableID: i32,
    pub Type: DllObjectTypeEnum,
    pub SuperWeaponType: DllSuperweaponTypeEnum,
    pub Cost: i32,
    pub PowerProvided: i32,
    pub BuildTime: i32,
    pub Progress: f32,
    pub PlacementList: [i16; 36],
    pub PlacementListLength: i32,
    pub Completed: bool,
    pub Constructing: bool,
    pub ConstructionOnHold: bool,
    pub Busy: bool,
    pub BuildableViaCapture: bool,
    pub Fake: bool,
}
impl Default for CNCSidebarEntryStruct {
    fn default() -> Self {
        unsafe {
            CNCSidebarEntryStruct {
                AssetName: [(0 as c_char); 16],
                BuildableType: 0_i32,
                BuildableID: 0_i32,
                Type: 0_u32,
                SuperWeaponType: 0_u32,
                Cost: 0_i32,
                PowerProvided: 0_i32,
                BuildTime: 0_i32,
                Progress: 0_f32,
                PlacementList: [0_i16; 36],
                PlacementListLength: 0_i32,
                Completed: false,
                Constructing: false,
                ConstructionOnHold: false,
                Busy: false,
                BuildableViaCapture: false,
                Fake: false,
            }
        }
    }
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCSidebarStruct {
    pub EntryCount: [i32; 2],
    pub Credits: i32,
    pub CreditsCounter: i32,
    pub Tiberium: i32,
    pub MaxTiberium: i32,
    pub PowerProduced: i32,
    pub PowerDrained: i32,
    pub MissionTimer: i32,
    pub UnitsKilled: u32,
    pub BuildingsKilled: u32,
    pub UnitsLost: u32,
    pub BuildingsLost: u32,
    pub TotalHarvestedCredits: u32,
    pub RepairBtnEnabled: bool,
    pub SellBtnEnabled: bool,
    pub RadarMapActive: bool,
    pub Entries: [CNCSidebarEntryStruct; 1],
}
pub type SidebarRequestEnum = u32;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION: SidebarRequestEnum = 0;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION: SidebarRequestEnum = 1;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION: SidebarRequestEnum = 2;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT: SidebarRequestEnum = 3;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_PLACE: SidebarRequestEnum = 4;
pub const SidebarRequestEnum_SIDEBAR_CANCEL_PLACE: SidebarRequestEnum = 5;
pub const SidebarRequestEnum_SIDEBAR_CLICK_REPAIR: SidebarRequestEnum = 6;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_ENABLE_QUEUE: SidebarRequestEnum = 7;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_DISABLE_QUEUE: SidebarRequestEnum = 8;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION_MULTI: SidebarRequestEnum = 9;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION_MULTI: SidebarRequestEnum = 10;
pub type SuperWeaponRequestEnum = u32;
pub const SuperWeaponRequestEnum_SUPERWEAPON_REQUEST_PLACE_SUPER_WEAPON: SuperWeaponRequestEnum = 0;
pub type ControlGroupRequestEnum = u32;
pub const ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_CREATE: ControlGroupRequestEnum = 0;
pub const ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_TOGGLE: ControlGroupRequestEnum = 1;
pub const ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_ADDITIVE_SELECTION:
    ControlGroupRequestEnum = 2;
pub type InputRequestEnum = u32;
pub const InputRequestEnum_INPUT_REQUEST_NONE: InputRequestEnum = 0;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_MOVE: InputRequestEnum = 1;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_LEFT_CLICK: InputRequestEnum = 2;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_DOWN: InputRequestEnum = 3;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_CLICK: InputRequestEnum = 4;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_AREA: InputRequestEnum = 5;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_AREA_ADDITIVE: InputRequestEnum = 6;
pub const InputRequestEnum_INPUT_REQUEST_SELL_AT_POSITION: InputRequestEnum = 7;
pub const InputRequestEnum_INPUT_REQUEST_SELECT_AT_POSITION: InputRequestEnum = 8;
pub const InputRequestEnum_INPUT_REQUEST_COMMAND_AT_POSITION: InputRequestEnum = 9;
pub const InputRequestEnum_INPUT_REQUEST_SPECIAL_KEYS: InputRequestEnum = 10;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_1_AT_POSITION: InputRequestEnum = 11;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_2_AT_POSITION: InputRequestEnum = 12;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_3_AT_POSITION: InputRequestEnum = 13;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_4_AT_POSITION: InputRequestEnum = 14;
pub type StructureRequestEnum = u32;
pub const StructureRequestEnum_INPUT_STRUCTURE_NONE: StructureRequestEnum = 0;
pub const StructureRequestEnum_INPUT_STRUCTURE_REPAIR_START: StructureRequestEnum = 1;
pub const StructureRequestEnum_INPUT_STRUCTURE_REPAIR: StructureRequestEnum = 2;
pub const StructureRequestEnum_INPUT_STRUCTURE_SELL_START: StructureRequestEnum = 3;
pub const StructureRequestEnum_INPUT_STRUCTURE_SELL: StructureRequestEnum = 4;
pub const StructureRequestEnum_INPUT_STRUCTURE_CANCEL: StructureRequestEnum = 5;
pub type UnitRequestEnum = u32;
pub const UnitRequestEnum_INPUT_UNIT_NONE: UnitRequestEnum = 0;
pub const UnitRequestEnum_INPUT_UNIT_SCATTER: UnitRequestEnum = 1;
pub const UnitRequestEnum_INPUT_UNIT_SELECT_NEXT: UnitRequestEnum = 2;
pub const UnitRequestEnum_INPUT_UNIT_SELECT_PREVIOUS: UnitRequestEnum = 3;
pub const UnitRequestEnum_INPUT_UNIT_GUARD_MODE: UnitRequestEnum = 4;
pub const UnitRequestEnum_INPUT_UNIT_STOP: UnitRequestEnum = 5;
pub const UnitRequestEnum_INPUT_UNIT_FORMATION_TOGGLE: UnitRequestEnum = 6;
pub const UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_ON: UnitRequestEnum = 7;
pub const UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_OFF: UnitRequestEnum = 8;
pub type GameRequestEnum = u32;
pub const GameRequestEnum_INPUT_GAME_MOVIE_DONE: GameRequestEnum = 0;
pub const GameRequestEnum_INPUT_GAME_LOADING_DONE: GameRequestEnum = 1;
pub type BeaconRequestEnum = u32;
pub const BeaconRequestEnum_INPUT_BEACON_NONE: BeaconRequestEnum = 0;
pub const BeaconRequestEnum_INPUT_BEACON_PLACE: BeaconRequestEnum = 1;
pub type SpecialKeyRequestEnum = u32;
pub const SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_CTRL: SpecialKeyRequestEnum = 1;
pub const SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_ALT: SpecialKeyRequestEnum = 2;
pub const SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_SHIFT: SpecialKeyRequestEnum = 4;
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCDynamicMapEntryStruct {
    pub AssetName: [c_char; 16],
    pub PositionX: i32,
    pub PositionY: i32,
    pub Width: i32,
    pub Height: i32,
    pub Type: i16,
    pub Owner: c_char,
    pub DrawFlags: i32,
    pub CellX: u8,
    pub CellY: u8,
    pub ShapeIndex: u8,
    pub IsSmudge: bool,
    pub IsOverlay: bool,
    pub IsResource: bool,
    pub IsSellable: bool,
    pub IsTheaterShape: bool,
    pub IsFlag: bool,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCDynamicMapStruct {
    pub VortexActive: bool,
    pub VortexX: i32,
    pub VortexY: i32,
    pub VortexWidth: i32,
    pub VortexHeight: i32,
    pub Count: i32,
    pub Entries: [CNCDynamicMapEntryStruct; 1],
}
pub type EventCallbackType = i32;
pub const EventCallbackType_CALLBACK_EVENT_INVALID: EventCallbackType = -1;
pub const EventCallbackType_CALLBACK_EVENT_SOUND_EFFECT: EventCallbackType = 0;
pub const EventCallbackType_CALLBACK_EVENT_SPEECH: EventCallbackType = 1;
pub const EventCallbackType_CALLBACK_EVENT_GAME_OVER: EventCallbackType = 2;
pub const EventCallbackType_CALLBACK_EVENT_DEBUG_PRINT: EventCallbackType = 3;
pub const EventCallbackType_CALLBACK_EVENT_MOVIE: EventCallbackType = 4;
pub const EventCallbackType_CALLBACK_EVENT_MESSAGE: EventCallbackType = 5;
pub const EventCallbackType_CALLBACK_EVENT_UPDATE_MAP_CELL: EventCallbackType = 6;
pub const EventCallbackType_CALLBACK_EVENT_ACHIEVEMENT: EventCallbackType = 7;
pub const EventCallbackType_CALLBACK_EVENT_STORE_CARRYOVER_OBJECTS: EventCallbackType = 8;
pub const EventCallbackType_CALLBACK_EVENT_SPECIAL_WEAPON_TARGETTING: EventCallbackType = 9;
pub const EventCallbackType_CALLBACK_EVENT_BRIEFING_SCREEN: EventCallbackType = 10;
pub const EventCallbackType_CALLBACK_EVENT_CENTER_CAMERA: EventCallbackType = 11;
pub const EventCallbackType_CALLBACK_EVENT_PING: EventCallbackType = 12;
#[repr(C, packed(1))]
#[derive(Copy, Clone)]
pub struct GameOverMultiPlayerStatsStruct {
    pub GlyphXPlayerID: i64,
    pub IsHuman: bool,
    pub WasHuman: bool,
    pub IsWinner: bool,
    pub ResourcesGathered: i32,
    pub TotalUnitsKilled: i32,
    pub TotalStructuresKilled: i32,
    pub Efficiency: i32,
    pub Score: i32,
}
impl Default for GameOverMultiPlayerStatsStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOverMultiPlayerStatsStruct =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type EventCallbackMessageEnum = u32;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_DIRECT: EventCallbackMessageEnum = 0;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_PLAYER_DEFEATED: EventCallbackMessageEnum = 1;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_COMPUTER_TAUNT: EventCallbackMessageEnum = 2;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_PLAYER_DISCONNECTED: EventCallbackMessageEnum = 3;
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__SoundEffectEvent {
    pub SFXIndex: i32,
    pub Variation: i32,
    pub PixelX: i32,
    pub PixelY: i32,
    pub PlayerID: i32,
    pub SoundEffectName: [c_char; 16],
    pub SoundEffectPriority: i32,
    pub SoundEffectContext: i32,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__SpeechEvent {
    pub SpeechIndex: i32,
    pub PlayerID: i32,
    pub SpeechName: [c_char; 16],
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__GameOverEvent {
    pub Multiplayer: bool,
    pub IsHuman: bool,
    pub PlayerWins: bool,
    pub MovieName: *const c_char,
    pub MovieName2: *const c_char,
    pub MovieName3: *const c_char,
    pub MovieName4: *const c_char,
    pub AfterScoreMovieName: *const c_char,
    pub Score: i32,
    pub Leadership: i32,
    pub Efficiency: i32,
    pub CategoryTotal: i32,
    pub NODKilled: i32,
    pub GDIKilled: i32,
    pub CiviliansKilled: i32,
    pub NODBuildingsDestroyed: i32,
    pub GDIBuildingsDestroyed: i32,
    pub CiviliansBuildingsDestroyed: i32,
    pub RemainingCredits: i32,
    pub SabotagedStructureType: i32,
    pub TimerRemaining: i32,
    pub MultiPlayerTotalPlayers: i32,
    pub MultiPlayerPlayersData: [GameOverMultiPlayerStatsStruct; 8],
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__DebugPrintEvent {
    pub PrintString: *const c_char,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__MovieEvent {
    pub MovieName: *const c_char,
    pub Theme: i32,
    pub Immediate: bool,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__MessageEvent {
    pub Message: *const c_char,
    pub TimeoutSeconds: f32,
    pub MessageType: EventCallbackMessageEnum,
    pub MessageParam1: i64,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__UpdateMapCellEvent {
    pub CellX: i32,
    pub CellY: i32,
    pub TemplateTypeName: [c_char; 32],
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__AchievementEvent {
    pub AchievementType: *const c_char,
    pub AchievementReason: *const c_char,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__StoreCarryoverObjectsEvent {
    pub CarryoverList: *mut CarryoverObjectStruct,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__SpecialWeaponTargettingEvent {
    pub Type: i32,
    pub ID: i32,
    pub Name: [c_char; 16],
    pub WeaponType: DllSuperweaponTypeEnum,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__CenterCameraEvent {
    pub CoordX: i32,
    pub CoordY: i32,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct EventCallbackStruct__anonymous_union__PingEvent {
    pub CoordX: i32,
    pub CoordY: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_7 {
    pub SoundEffect: EventCallbackStruct__anonymous_union__SoundEffectEvent,
    pub Speech: EventCallbackStruct__anonymous_union__SpeechEvent,
    pub GameOver: EventCallbackStruct__anonymous_union__GameOverEvent,
    pub DebugPrint: EventCallbackStruct__anonymous_union__DebugPrintEvent,
    pub Movie: EventCallbackStruct__anonymous_union__MovieEvent,
    pub Message: EventCallbackStruct__anonymous_union__MessageEvent,
    pub UpdateMapCell: EventCallbackStruct__anonymous_union__UpdateMapCellEvent,
    pub Achievement: EventCallbackStruct__anonymous_union__AchievementEvent,
    pub StoreCarryoverObjects: EventCallbackStruct__anonymous_union__StoreCarryoverObjectsEvent,
    pub SpecialWeaponTargetting: EventCallbackStruct__anonymous_union__SpecialWeaponTargettingEvent,
    pub CenterCamera: EventCallbackStruct__anonymous_union__CenterCameraEvent,
    pub Ping: EventCallbackStruct__anonymous_union__PingEvent,
}
impl Default for anon_7 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C, packed(1))]
#[derive(Copy, Clone)]
pub struct EventCallbackStruct {
    pub EventType: EventCallbackType,
    pub GlyphXPlayerID: i64,
    pub anon_7: anon_7,
}
impl Default for EventCallbackStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventCallbackStruct = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCMultiplayerOptionsStruct {
    pub MPlayerCount: i32,
    pub MPlayerBases: i32,
    pub MPlayerCredits: i32,
    pub MPlayerTiberium: i32,
    pub MPlayerGoodies: i32,
    pub MPlayerGhosts: i32,
    pub MPlayerSolo: i32,
    pub MPlayerUnitCount: i32,
    pub IsMCVDeploy: bool,
    pub SpawnVisceroids: bool,
    pub EnableSuperweapons: bool,
    pub MPlayerShadowRegrow: bool,
    pub MPlayerAftermathUnits: bool,
    pub CaptureTheFlag: bool,
    pub DestroyStructures: bool,
    pub ModernBalance: bool,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCSpiedInfoStruct {
    pub Power: i32,
    pub Drain: i32,
    pub Money: i32,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone)]
pub struct CNCPlayerInfoStruct {
    pub Name: [c_char; 64],
    pub House: u8,
    pub ColorIndex: i32,
    pub GlyphxPlayerID: u64,
    pub Team: i32,
    pub StartLocationIndex: i32,
    pub HomeCellX: u8,
    pub HomeCellY: u8,
    pub IsAI: bool,
    pub AllyFlags: u32,
    pub IsDefeated: bool,
    pub SpiedPowerFlags: u32,
    pub SpiedMoneyFlags: u32,
    pub SpiedInfo: [CNCSpiedInfoStruct; 32],
    pub SelectedID: i32,
    pub SelectedType: DllObjectTypeEnum,
    pub ActionWithSelected: [DllActionTypeEnum; 16384],
    pub ActionWithSelectedCount: u32,
    pub ScreenShake: u32,
    pub IsRadarJammed: bool,
}
impl Default for CNCPlayerInfoStruct {
    fn default() -> Self {
        unsafe {
            CNCPlayerInfoStruct {
                Name: [(0 as c_char); 64],
                House: 0_u8,
                ColorIndex: 0_i32,
                GlyphxPlayerID: 0_u64,
                Team: 0_i32,
                StartLocationIndex: 0_i32,
                HomeCellX: 0_u8,
                HomeCellY: 0_u8,
                IsAI: false,
                AllyFlags: 0_u32,
                IsDefeated: false,
                SpiedPowerFlags: 0_u32,
                SpiedMoneyFlags: 0_u32,
                SpiedInfo: [<CNCSpiedInfoStruct>::default(); 32],
                SelectedID: 0_i32,
                SelectedType: 0_u32,
                ActionWithSelected: [0_u8; 16384],
                ActionWithSelectedCount: 0_u32,
                ScreenShake: 0_u32,
                IsRadarJammed: false,
            }
        }
    }
}
pub type GameRequestType = u32;
pub const GameRequestType_GAME_REQUEST_MOVIE_DONE: GameRequestType = 0;
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCDifficultyDataStruct {
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
    pub RepairDelay: f32,
    pub BuildDelay: f32,
    pub IsBuildSlowdown: bool,
    pub IsWallDestroyer: bool,
    pub IsContentScan: bool,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCRulesDataStruct {
    pub Difficulties: [CNCDifficultyDataStruct; 3],
}
pub type DebugRequestEnum = u32;
pub const DebugRequestEnum_DEBUG_REQUEST_SPAWN_OBJECT: DebugRequestEnum = 0;
pub const DebugRequestEnum_DEBUG_REQUEST_END_GAME: DebugRequestEnum = 1;
pub const DebugRequestEnum_DEBUG_REQUEST_UNSHROUD: DebugRequestEnum = 2;
pub const DebugRequestEnum_DEBUG_REQUEST_SUPERWEAPON_RECHARGE: DebugRequestEnum = 3;
pub const DebugRequestEnum_DEBUG_REQUEST_KILL_OBJECT: DebugRequestEnum = 4;
pub const DebugRequestEnum_DEBUG_REQUEST_END_PRODUCTION: DebugRequestEnum = 5;
pub const DebugRequestEnum_DEBUG_REQUEST_ADD_RESOURCES: DebugRequestEnum = 6;
pub const DebugRequestEnum_DEBUG_REQUEST_UNLOCK_BUILDABLES: DebugRequestEnum = 7;
pub const DebugRequestEnum_DEBUG_REQUEST_FORCE_CRASH: DebugRequestEnum = 8;
pub const DebugRequestEnum_DEBUG_REQUEST_SET_GLOBAL_FLAG: DebugRequestEnum = 9;
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCShroudEntryStruct {
    pub ShadowIndex: c_char,
    pub IsVisible: bool,
    pub IsMapped: bool,
    pub IsJamming: bool,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCShroudStruct {
    pub Count: i32,
    pub Entries: [CNCShroudEntryStruct; 1],
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCOccupierObjectStruct {
    pub Type: DllObjectTypeEnum,
    pub ID: i32,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCOccupierEntryHeaderStruct {
    pub Count: i32,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, Default)]
pub struct CNCOccupierHeaderStruct {
    pub Count: i32,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone)]
pub struct CarryoverObjectStruct {
    pub Next: *mut CarryoverObjectStruct,
    pub RTTI: i32,
    pub Type: i32,
    pub Cell: i32,
    pub Strength: i32,
    pub House: i32,
}
impl Default for CarryoverObjectStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverObjectStruct = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagSAFEARRAYBOUND {
    pub lLbound: i32,
    pub cElements: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagSAFEARRAY {
    pub vt: u16,
    pub dims: u32,
    pub cElements: u32,
    pub data: *mut c_void,
}
pub unsafe fn XY_Cell_8(mut x: i32, mut y: i32) -> i16 {
    return ((((y) << (6)) | (x)) as i16);
}
pub unsafe fn XY_Coord_9(mut x: i32, mut y: i32) -> u32 {
    return (((((y) as u16) as u64) | ((((x) as u16) as u64) << (16))) as u32);
}
pub unsafe fn Coord_X_10(mut coord: u32) -> i32 {
    return ((((coord) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_11(mut coord: u32) -> i32 {
    return ((((((coord) as u64) >> (16)) as u16) as i16) as i32);
}
pub unsafe fn Cell_X_12(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_13(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn Cell_Coord_14(mut cell: i16) -> u32 {
    return ((((((((cell as i32) & (4032)) << (2)) | (128)) as u16) as u64)
        | ((((((((cell as i32) & (63)) << (1)) + (1)) << (7)) as u16) as u64) << (16)))
        as u32);
}
pub unsafe fn XYPixel_Coord_15(mut x: i32, mut y: i32) -> u32 {
    return ((((((((y as i64) * (256_i64)) / (24_i64)) as i32) as u16) as u64)
        | (((((((x as i64) * (256_i64)) / (24_i64)) as i32) as u16) as u64) << (16)))
        as u32);
}
pub unsafe fn Dir_Facing_16(mut facing: DirType) -> i32 {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as i32);
}
pub unsafe fn Facing_Dir_17(mut facing: i32) -> DirType {
    return (((facing as i32) << (5)) as DirType);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    pub Items: [*mut ObjectClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_BaseNodeClass_ptr_ {
    pub Items: [*mut BaseNodeClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_BaseNodeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_BaseNodeClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type WindowListIndex = u32;
pub const WindowListIndex_WINDOWX: WindowListIndex = 0;
pub const WindowListIndex_WINDOWY: WindowListIndex = 1;
pub const WindowListIndex_WINDOWWIDTH: WindowListIndex = 2;
pub const WindowListIndex_WINDOWHEIGHT: WindowListIndex = 3;
pub const WindowListIndex_WINDOWFCOL: WindowListIndex = 4;
pub const WindowListIndex_WINDOWBCOL: WindowListIndex = 5;
pub const WindowListIndex_WINDOWCURSORX: WindowListIndex = 6;
pub const WindowListIndex_WINDOWCURSORY: WindowListIndex = 7;
pub type KeyShiftConstants = u32;
pub const KeyShiftConstants_KN_LCTRL: KeyShiftConstants = 256;
pub const KeyShiftConstants_KN_LSHIFT: KeyShiftConstants = 512;
pub const KeyShiftConstants_KN_LALT: KeyShiftConstants = 1024;
pub unsafe fn Pixel_To_Lepton_74(mut pixel: i32) -> i32 {
    return (((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn Lepton_To_Pixel_75(mut lepton: i32) -> i32 {
    return (((((lepton) * (24)) + ((256) / (2)))
        - (if ((lepton) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn Cardinal_To_Fixed_76(mut base: u32, mut cardinal: u32) -> u32 {
    return ((base) << (8)).wrapping_div((if (cardinal != 0) { cardinal } else { 1_u32 }));
}
pub unsafe fn Fixed_To_Cardinal_77(mut base: u32, mut fixed: u32) -> u32 {
    return (((base).wrapping_mul(fixed)) >> (8));
}
pub unsafe fn MPlayerID_To_ColorIndex_78(mut id: u16) -> PlayerColorType {
    return (((id as i32) >> (4)) as PlayerColorType);
}
pub unsafe fn MPlayerID_To_HousesType_79(mut id: u16) -> i32 {
    return (((id as i32) & (15)) as i32);
}
pub unsafe fn Build_MPlayerID_80(mut c_idx: i32, mut htype: i32) -> u16 {
    return ((((c_idx) << (4)) | (htype)) as u16);
}
pub unsafe fn Coord_Add_82(mut coord1: u32, mut coord2: u32) -> u32 {
    return (((((((*(((&mut coord1 as *mut u32) as *mut i16).offset((1) as isize))) as i32)
        + ((*(((&mut coord2 as *mut u32) as *mut i16).offset((1) as isize))) as i32))
        as u16) as u64)
        | ((((((*((&mut coord1 as *mut u32) as *mut i16)) as i32)
            + ((*((&mut coord2 as *mut u32) as *mut i16)) as i32)) as u16) as u64)
            << (16))) as u32);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Filename: *const c_char,
}
impl CCFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*Stub_CCFileCtorCount_83_get_mut()).postfix_inc();
        (*this).Filename = filename;
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return false;
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        return 0;
    }
pub unsafe fn Clear_Search_Drives() {
        (*Stub_ClearSearchDrivesCount_143_get_mut())
            .postfix_inc();
    }
pub unsafe fn Reset_Raw_Path() {
        (*Stub_ResetRawPathCount_144_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Search_Drives(mut path: *mut c_char) {
        (*Stub_SetSearchDrivesCount_145_get_mut())
            .postfix_inc();
        if !(path).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_SetSearchDrivesLast_146_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 260]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, (path).cast_const(), ___n)
            });
        }
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {
    pub Filename: *const c_char,
}
impl MixFileClass {
pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*Stub_MixFileCtorCount_84_get_mut()).postfix_inc();
        (*this).Filename = filename;
    }
pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*Stub_MixFileRetrieveCount_147_get_mut())
            .postfix_inc();
        return std::ptr::null();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FileClass {
    pub Filename: *const c_char,
}
impl FileClass {
pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*Stub_FileCtorCount_85_get_mut()).postfix_inc();
        (*this).Filename = filename;
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return false;
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        return 0;
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        return 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut u8,
}
impl GraphicBufferClass {
pub unsafe fn construct_1(this: *mut Self, mut width: i32, mut height: i32) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (*this).Width = width;
        (*this).Height = height;
        (*this).Buffer = ((crate::cnc_dllinterface_td_calloc(
            ((if ((width) > (0)) { width } else { 1 }) as usize)
                .wrapping_mul(((if ((height) > (0)) { height } else { 1 }) as usize)),
            1_usize,
        )) as *mut u8);
    }
pub unsafe fn Clear(this: *mut Self) {
        if !((*this).Buffer).is_null() {
            {
                let mut __tmp_14 = { ((*this).Buffer as *mut c_void) };
                let mut byte_0 = __tmp_14 as *mut u8;
                for offset in 0..((*this).Width as usize).wrapping_mul(((*this).Height as usize)) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_14
            };
        }
    }
pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Buffer;
    }
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Buffer;
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return (((*this).Width as i32) * ((*this).Height as i32));
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (*this).Width = 0;
        (*this).Height = 0;
    }
pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Clear(this: *mut Self) {}
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,

    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Cost: i32,
    pub IsFactory: bool,
    pub IsFixedWing: bool,
    pub IsNominal: bool,
    pub MaxSpeed: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Cost: i32,
    pub IsFactory: bool,
    pub IsFixedWing: bool,
    pub IsNominal: bool,
    pub MaxSpeed: u8,

    pub Type: i32,
    pub Power: i32,
    pub Drain: i32,
    pub IsBuildable: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub Type: i32,
    pub IsBuildable: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {
    pub Type: i32,
    pub IsBuildable: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Cost: i32,
    pub IsFactory: bool,
    pub IsFixedWing: bool,
    pub IsNominal: bool,
    pub MaxSpeed: u8,

    pub Type: i32,
    pub IsBuildable: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,

    pub IsAntiAircraft: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,

    pub IsTheater: bool,
    pub IsTiberium: bool,
    pub IsWall: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {
    pub Name: [c_char; 32],
    pub IniName: *const c_char,
    pub ImageData: *const c_void,
    pub IsSelectable: bool,
    pub MaxStrength: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WeaponTypeClass {
    pub Fires: BulletType,
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,

    pub Class: *mut TechnoTypeClass,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub IsALoaner: bool,
    pub IsTethered: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FootClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
    pub Class: *mut TechnoTypeClass,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub IsALoaner: bool,
    pub IsTethered: bool,

    pub Group: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub IsALoaner: bool,
    pub IsTethered: bool,
    pub Group: i32,

    pub Class: *mut InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut house: *mut HouseClass) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: i32, mut house: i32) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub IsALoaner: bool,
    pub IsTethered: bool,
    pub Group: i32,

    pub Class: *mut UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut house: *mut HouseClass) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: i32, mut house: i32) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub IsALoaner: bool,
    pub IsTethered: bool,
    pub Group: i32,

    pub Class: *mut AircraftTypeClass,
    pub Altitude: i32,
}
impl AircraftClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut house: *mut HouseClass) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Altitude).write(0_i32);
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: i32, mut house: i32) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Altitude).write(0_i32);
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub IsALoaner: bool,
    pub IsTethered: bool,

    pub Class: *mut BuildingTypeClass,
    pub BState: BStateType,
    pub IsLeader: bool,
    pub IsRepairing: bool,
}
impl BuildingClass {
pub unsafe fn construct_1(
        this: *mut Self,
        type_: *const BuildingTypeClass,
        mut house: *mut HouseClass,
    ) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).BState).write((0 as c_char));
        (&raw mut (*this).IsLeader).write(false);
        (&raw mut (*this).IsRepairing).write(false);
    }
pub unsafe fn construct_2(this: *mut Self, type_: *const BuildingTypeClass, mut house: i32) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).BState).write((0 as c_char));
        (&raw mut (*this).IsLeader).write(false);
        (&raw mut (*this).IsRepairing).write(false);
    }
pub unsafe fn construct_3(this: *mut Self, mut type_: i32, mut house: *mut HouseClass) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).BState).write((0 as c_char));
        (&raw mut (*this).IsLeader).write(false);
        (&raw mut (*this).IsRepairing).write(false);
    }
pub unsafe fn construct_4(this: *mut Self, mut type_: i32, mut house: i32) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).BState).write((0 as c_char));
        (&raw mut (*this).IsLeader).write(false);
        (&raw mut (*this).IsRepairing).write(false);
    }
pub unsafe fn operator_eq(this: *const Self, mut type_: i32) -> bool {
        return (!((*this).Class).is_null()) && (((*(*this).Class).Type) == (type_));
    }
pub unsafe fn operator_ne(this: *const Self, mut type_: i32) -> bool {
        return !(unsafe { BuildingClass::operator_eq(&raw const (*this), type_) });
    }
pub unsafe fn Limbo(this: *mut Self) {}
pub unsafe fn Repair(this: *mut Self, mut amount: i32) {}
pub unsafe fn Sell_Back(this: *mut Self, mut amount: i32) {}
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,

    pub OwnerHouse: i32,
}
impl AnimClass {
pub unsafe fn construct_1(this: *mut Self, mut type_: AnimType, mut cell: i16) {
        (&raw mut (*this).OwnerHouse).write(0_i32);
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: AnimType,
        mut cell: i16,
        mut house: *mut HouseClass,
    ) {
        (&raw mut (*this).OwnerHouse).write(0_i32);
    }
pub unsafe fn operator_eq(this: *const Self, mut type_: AnimType) -> bool {
        return false;
    }
pub unsafe fn operator_ne(this: *const Self, mut type_: AnimType) -> bool {
        return true;
    }
pub unsafe fn Get_Visible_Flags(this: *const Self) -> u32 {
        return 0_u32;
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
}
impl OverlayClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: OverlayType, mut cell: i16) {}
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsSelectedMask: u16,
    pub Strength: i16,
    pub Next: *mut ObjectClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DriveClass {
    pub Drive: i32,
    pub SimLeptonX: i32,
    pub SimLeptonY: i32,
}
pub type anon_87 = u32;
pub const anon_87_ANIMATION_STAGES: anon_87 = 102;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SuperClass {
    pub SuperWeaponType: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTrackerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VisibleCreditsStub {
    pub Current: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass_ScreenShakeStub {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub WasHuman: bool,
    pub IsHuman: bool,
    pub IsStarted: bool,
    pub IsBaseBuilding: bool,
    pub IsDefeated: bool,
    pub IsActive: bool,
    pub IsRecalcNeeded: bool,
    pub DebugUnlockBuildables: bool,
    pub IQ: i32,
    pub StartLocationOverride: i32,
    pub InitialCredits: i32,
    pub Credits: i32,
    pub Tiberium: i32,
    pub Capacity: i32,
    pub Power: i32,
    pub Drain: i32,
    pub BScan: i32,
    pub Radar: i32,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub BuildingFactory: i32,
    pub AircraftFactory: i32,
    pub CurUnits: u32,
    pub CurBuildings: u32,
    pub CurInfantry: u32,
    pub CurAircraft: u32,
    pub UnitsKilled: [u32; 10],
    pub BuildingsKilled: [u32; 10],
    pub UnitsLost: u32,
    pub BuildingsLost: u32,
    pub HarvestedCredits: u32,
    pub CostBias: f32,
    pub RemapColor: PlayerColorType,
    pub Name: [c_char; 12],
    pub VisibleCredits: VisibleCreditsStub,
    pub DestroyedBuildings: *mut UnitTrackerClass,
    pub DestroyedUnits: *mut UnitTrackerClass,
    pub DestroyedInfantry: *mut UnitTrackerClass,
    pub DestroyedAircraft: *mut UnitTrackerClass,
    pub AirStrike: SuperClass,
    pub IonCannon: SuperClass,
    pub NukeStrike: SuperClass,
    pub ScreenShakeTime: HouseClass_ScreenShakeStub,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DifficultyStub {
    pub FirepowerBias: i32,
    pub GroundspeedBias: i32,
    pub AirspeedBias: i32,
    pub ArmorBias: i32,
    pub ROFBias: i32,
    pub CostBias: i32,
    pub BuildSpeedBias: i32,
    pub RepairDelay: i32,
    pub BuildDelay: i32,
    pub IsBuildSlowdown: i32,
    pub IsWallDestroyer: i32,
    pub IsContentScan: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RulesClass {
    pub Diff: [DifficultyStub; 3],
    pub MaxIQ: i32,
    pub AllowSuperWeapons: bool,
}
pub type SpecialClass_eHealthBarDisplayMode = u32;
pub const SpecialClass_eHealthBarDisplayMode_HB_DAMAGED: SpecialClass_eHealthBarDisplayMode = 0;
pub const SpecialClass_eHealthBarDisplayMode_HB_ALWAYS: SpecialClass_eHealthBarDisplayMode = 1;
pub const SpecialClass_eHealthBarDisplayMode_HB_SELECTED: SpecialClass_eHealthBarDisplayMode = 2;
pub type SpecialClass_eResourceBarDisplayMode = u32;
pub const SpecialClass_eResourceBarDisplayMode_RB_SELECTED: SpecialClass_eResourceBarDisplayMode =
    0;
pub const SpecialClass_eResourceBarDisplayMode_RB_ALWAYS: SpecialClass_eResourceBarDisplayMode = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub HealthBarDisplayMode: SpecialClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: SpecialClass_eResourceBarDisplayMode,
    pub IsJuvenile: bool,
    pub IsMCVDeploy: bool,
    pub IsVisceroids: bool,
    pub IsCaptureTheFlag: bool,
    pub IsEarlyWin: bool,
    pub ModernBalance: bool,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub IsJurassic: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapLayerStub {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarBuildableStub {
    pub BuildableID: i32,
    pub BuildableType: RTTIType,
    pub BuildableViaCapture: bool,
    pub Factory: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SidebarColumnStub {
    pub BuildableCount: i32,
    pub Buildables: [SidebarBuildableStub; 64],
}
impl Default for SidebarColumnStub {
    fn default() -> Self {
        unsafe {
            SidebarColumnStub {
                BuildableCount: 0_i32,
                Buildables: [<SidebarBuildableStub>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Column: [SidebarColumnStub; 2],
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *mut ObjectClass,
    pub PendingHouse: i32,
    pub ZoneCell: i16,
    pub ZoneOffset: i16,
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub Theater: i32,
    pub TacticalCoord: u32,
    pub ShadowShapes: *const c_void,
    pub ShadowTrans: [u8; 256],
    pub Layer: [MapLayerStub; 3],
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                Column: [<SidebarColumnStub>::default(); 2],
                PendingObjectPtr: std::ptr::null_mut(),
                PendingObject: std::ptr::null_mut(),
                PendingHouse: 0_i32,
                ZoneCell: 0_i16,
                ZoneOffset: 0_i16,
                MapCellX: 0_i32,
                MapCellY: 0_i32,
                MapCellWidth: 0_i32,
                MapCellHeight: 0_i32,
                Theater: 0_i32,
                TacticalCoord: 0_u32,
                ShadowShapes: std::ptr::null(),
                ShadowTrans: [0_u8; 256],
                Layer: [<MapLayerStub>::default(); 3],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {
    pub TType: i32,
    pub Overlay: OverlayType,
    pub Smudge: SmudgeType,
    pub OverlayData: u8,
    pub SmudgeData: u8,
    pub Owner: i32,
    pub IsFlagged: bool,
    pub IsVisible: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TacticalClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DisplayClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LogicClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseNodeClass {
    pub NodeID: i32,
    pub Type: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseClass {
    pub Nodes: DynamicVectorClass_BaseNodeClass_ptr_,
}
pub type anon_96 = u32;
pub const anon_96_STEP_COUNT: anon_96 = 108;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FactoryClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarGlyphxClass {
    pub Column: [SidebarColumnStub; 2],
    pub EntryCount: [i32; 2],
    pub Entries: *mut CNCSidebarEntryStruct,
    pub UnitsKilled: u32,
    pub UnitsLost: u32,
    pub BuildingsKilled: u32,
    pub BuildingsLost: u32,
    pub TotalHarvestedCredits: u32,
    pub Credits: i32,
    pub CreditsCounter: i32,
    pub Tiberium: i32,
    pub MaxTiberium: i32,
    pub PowerProduced: i32,
    pub PowerDrained: i32,
    pub RepairBtnEnabled: bool,
    pub SellBtnEnabled: bool,
    pub RadarMapActive: bool,
}
pub type EventClass_EventType = u32;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 0;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 1;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 2;
pub const EventClass_EventType_PLACE: EventClass_EventType = 3;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 4;
pub const EventClass_EventType_SELL: EventClass_EventType = 5;
pub const EventClass_EventType_STOP: EventClass_EventType = 6;
pub const EventClass_EventType_GUARD: EventClass_EventType = 7;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 8;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 9;
pub const EventClass_EventType_ENTER: EventClass_EventType = 10;
pub const EventClass_EventType_CAPTURE: EventClass_EventType = 11;
pub const EventClass_EventType_ATTACK: EventClass_EventType = 12;
pub const EventClass_EventType_MOVE: EventClass_EventType = 13;
pub const EventClass_EventType_IDLE: EventClass_EventType = 14;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 15;
pub const EventClass_EventType_NONE: EventClass_EventType = 16;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub IsExecuted: bool,
    pub Frame: u32,
    pub Type: EventClass_EventType,
    pub RTTI: RTTIType,
    pub ID: i32,
}
impl EventClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut rtti: RTTIType,
        mut id: i32,
    ) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).Type).write(0_u32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
        (*this).Type = EventClass_EventType_NONE;
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).ID = 0;
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut rtti: i32,
        mut id: i32,
    ) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).Type).write(0_u32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
        (*this).Type = EventClass_EventType_NONE;
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).ID = 0;
    }
pub unsafe fn construct_3(this: *mut Self, mut type_: EventClass_EventType, mut target: u16) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).Type).write(0_u32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
        (*this).Type = EventClass_EventType_NONE;
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).ID = 0;
    }
pub unsafe fn construct_4(
        this: *mut Self,
        mut type_: AnimType,
        mut house: i32,
        mut coord: u32,
        mut allies: u32,
    ) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).Type).write(0_u32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
        (*this).Type = EventClass_EventType_NONE;
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).ID = 0;
    }
pub unsafe fn construct_5(this: *mut Self, mut target: u16, mut mission: MissionType) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).Type).write(0_u32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
        (*this).Type = EventClass_EventType_NONE;
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).ID = 0;
    }
pub unsafe fn Execute(this: *mut Self) {}
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__64_ {
    pub Items: [EventClass; 64],
    pub Head: i32,
    pub Tail: i32,
    pub Count: i32,
}
impl Default for QueueClass_EventClass__64_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__64_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__512_ {
    pub Items: [EventClass; 512],
    pub Head: i32,
    pub Tail: i32,
    pub Count: i32,
}
impl Default for QueueClass_EventClass__512_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__512_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_UnitClass_ {
    pub Items: [*mut UnitClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_UnitClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_FactoryClass_ {
    pub Items: [*mut FactoryClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_FactoryClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_InfantryClass_ {
    pub Items: [*mut InfantryClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_InfantryClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BuildingClass_ {
    pub Items: [*mut BuildingClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BuildingClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AnimClass_ {
    pub Items: [*mut AnimClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_AnimClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AnimClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AircraftClass_ {
    pub Items: [*mut AircraftClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AircraftClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_HouseClass_ {
    pub Items: [*mut HouseClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_HouseClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BulletClass_ {
    pub Items: [*mut BulletClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_BulletClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BulletClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_SmudgeClass_ {
    pub Items: [*mut SmudgeClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_SmudgeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_SmudgeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TerrainClass_ {
    pub Items: [*mut TerrainClass; 64],
    pub Count_: i32,
}
impl Default for TFixedIHeapClass_TerrainClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TerrainClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SelectedObjectsType {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
pub type GadgetClass_GadgetFlags = u32;
pub const GadgetClass_GadgetFlags_LEFTPRESS: GadgetClass_GadgetFlags = 1;
pub const GadgetClass_GadgetFlags_LEFTHELD: GadgetClass_GadgetFlags = 2;
pub const GadgetClass_GadgetFlags_LEFTRELEASE: GadgetClass_GadgetFlags = 4;
pub const GadgetClass_GadgetFlags_RIGHTPRESS: GadgetClass_GadgetFlags = 16;
pub const GadgetClass_GadgetFlags_RIGHTHELD: GadgetClass_GadgetFlags = 32;
pub const GadgetClass_GadgetFlags_RIGHTRELEASE: GadgetClass_GadgetFlags = 64;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {
    pub GadgetID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamClass {
    pub TeamID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerClass {
    pub TriggerID: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RenderCount_115_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RenderCount_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RenderCount_115_SyncCell<T> {}
unsafe impl<T> Send for Stub_RenderCount_115_SyncCell<T> {}

unsafe fn __static_init_Stub_RenderCount_115() -> Stub_RenderCount_115_SyncCell<i32> {
    Stub_RenderCount_115_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_RenderCount_115: std::sync::OnceLock<Stub_RenderCount_115_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RenderCount_115_get() -> &'static i32 {
    &Stub_RenderCount_115.get_or_init(|| unsafe { __static_init_Stub_RenderCount_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RenderCount_115_get_mut() -> &'static mut i32 {
    let cell = Stub_RenderCount_115.get_or_init(|| unsafe { __static_init_Stub_RenderCount_115() });
    &mut (*(cell as *const Stub_RenderCount_115_SyncCell<i32> as *mut Stub_RenderCount_115_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CleanCount_116_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CleanCount_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CleanCount_116_SyncCell<T> {}
unsafe impl<T> Send for Stub_CleanCount_116_SyncCell<T> {}

unsafe fn __static_init_Stub_CleanCount_116() -> Stub_CleanCount_116_SyncCell<i32> {
    Stub_CleanCount_116_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_CleanCount_116: std::sync::OnceLock<Stub_CleanCount_116_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CleanCount_116_get() -> &'static i32 {
    &Stub_CleanCount_116.get_or_init(|| unsafe { __static_init_Stub_CleanCount_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CleanCount_116_get_mut() -> &'static mut i32 {
    let cell = Stub_CleanCount_116.get_or_init(|| unsafe { __static_init_Stub_CleanCount_116() });
    &mut (*(cell as *const Stub_CleanCount_116_SyncCell<i32> as *mut Stub_CleanCount_116_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ValidateCount_117_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ValidateCount_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ValidateCount_117_SyncCell<T> {}
unsafe impl<T> Send for Stub_ValidateCount_117_SyncCell<T> {}

unsafe fn __static_init_Stub_ValidateCount_117() -> Stub_ValidateCount_117_SyncCell<i32> {
    Stub_ValidateCount_117_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ValidateCount_117: std::sync::OnceLock<Stub_ValidateCount_117_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ValidateCount_117_get() -> &'static i32 {
    &Stub_ValidateCount_117.get_or_init(|| unsafe { __static_init_Stub_ValidateCount_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ValidateCount_117_get_mut() -> &'static mut i32 {
    let cell = Stub_ValidateCount_117.get_or_init(|| unsafe { __static_init_Stub_ValidateCount_117() });
    &mut (*(cell as *const Stub_ValidateCount_117_SyncCell<i32> as *mut Stub_ValidateCount_117_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FlagRedrawCount_118_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FlagRedrawCount_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FlagRedrawCount_118_SyncCell<T> {}
unsafe impl<T> Send for Stub_FlagRedrawCount_118_SyncCell<T> {}

unsafe fn __static_init_Stub_FlagRedrawCount_118() -> Stub_FlagRedrawCount_118_SyncCell<i32> {
    Stub_FlagRedrawCount_118_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_FlagRedrawCount_118: std::sync::OnceLock<Stub_FlagRedrawCount_118_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FlagRedrawCount_118_get() -> &'static i32 {
    &Stub_FlagRedrawCount_118.get_or_init(|| unsafe { __static_init_Stub_FlagRedrawCount_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FlagRedrawCount_118_get_mut() -> &'static mut i32 {
    let cell = Stub_FlagRedrawCount_118.get_or_init(|| unsafe { __static_init_Stub_FlagRedrawCount_118() });
    &mut (*(cell as *const Stub_FlagRedrawCount_118_SyncCell<i32> as *mut Stub_FlagRedrawCount_118_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_InputCount_119_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_InputCount_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_InputCount_119_SyncCell<T> {}
unsafe impl<T> Send for Stub_InputCount_119_SyncCell<T> {}

unsafe fn __static_init_Stub_InputCount_119() -> Stub_InputCount_119_SyncCell<i32> {
    Stub_InputCount_119_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_InputCount_119: std::sync::OnceLock<Stub_InputCount_119_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_InputCount_119_get() -> &'static i32 {
    &Stub_InputCount_119.get_or_init(|| unsafe { __static_init_Stub_InputCount_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_InputCount_119_get_mut() -> &'static mut i32 {
    let cell = Stub_InputCount_119.get_or_init(|| unsafe { __static_init_Stub_InputCount_119() });
    &mut (*(cell as *const Stub_InputCount_119_SyncCell<i32> as *mut Stub_InputCount_119_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetTacticalCount_120_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetTacticalCount_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetTacticalCount_120_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetTacticalCount_120_SyncCell<T> {}

unsafe fn __static_init_Stub_SetTacticalCount_120() -> Stub_SetTacticalCount_120_SyncCell<i32> {
    Stub_SetTacticalCount_120_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetTacticalCount_120: std::sync::OnceLock<Stub_SetTacticalCount_120_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetTacticalCount_120_get() -> &'static i32 {
    &Stub_SetTacticalCount_120.get_or_init(|| unsafe { __static_init_Stub_SetTacticalCount_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetTacticalCount_120_get_mut() -> &'static mut i32 {
    let cell = Stub_SetTacticalCount_120.get_or_init(|| unsafe { __static_init_Stub_SetTacticalCount_120() });
    &mut (*(cell as *const Stub_SetTacticalCount_120_SyncCell<i32> as *mut Stub_SetTacticalCount_120_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ClearScenarioCount_121_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ClearScenarioCount_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ClearScenarioCount_121_SyncCell<T> {}
unsafe impl<T> Send for Stub_ClearScenarioCount_121_SyncCell<T> {}

unsafe fn __static_init_Stub_ClearScenarioCount_121() -> Stub_ClearScenarioCount_121_SyncCell<i32> {
    Stub_ClearScenarioCount_121_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ClearScenarioCount_121: std::sync::OnceLock<Stub_ClearScenarioCount_121_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearScenarioCount_121_get() -> &'static i32 {
    &Stub_ClearScenarioCount_121.get_or_init(|| unsafe { __static_init_Stub_ClearScenarioCount_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearScenarioCount_121_get_mut() -> &'static mut i32 {
    let cell = Stub_ClearScenarioCount_121.get_or_init(|| unsafe { __static_init_Stub_ClearScenarioCount_121() });
    &mut (*(cell as *const Stub_ClearScenarioCount_121_SyncCell<i32> as *mut Stub_ClearScenarioCount_121_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_QueueAICount_122_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_QueueAICount_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_QueueAICount_122_SyncCell<T> {}
unsafe impl<T> Send for Stub_QueueAICount_122_SyncCell<T> {}

unsafe fn __static_init_Stub_QueueAICount_122() -> Stub_QueueAICount_122_SyncCell<i32> {
    Stub_QueueAICount_122_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_QueueAICount_122: std::sync::OnceLock<Stub_QueueAICount_122_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_QueueAICount_122_get() -> &'static i32 {
    &Stub_QueueAICount_122.get_or_init(|| unsafe { __static_init_Stub_QueueAICount_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_QueueAICount_122_get_mut() -> &'static mut i32 {
    let cell = Stub_QueueAICount_122.get_or_init(|| unsafe { __static_init_Stub_QueueAICount_122() });
    &mut (*(cell as *const Stub_QueueAICount_122_SyncCell<i32> as *mut Stub_QueueAICount_122_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetDifficultyLast_123_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetDifficultyLast_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetDifficultyLast_123_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetDifficultyLast_123_SyncCell<T> {}

unsafe fn __static_init_Stub_SetDifficultyLast_123() -> Stub_SetDifficultyLast_123_SyncCell<i32> {
    Stub_SetDifficultyLast_123_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetDifficultyLast_123: std::sync::OnceLock<Stub_SetDifficultyLast_123_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetDifficultyLast_123_get() -> &'static i32 {
    &Stub_SetDifficultyLast_123.get_or_init(|| unsafe { __static_init_Stub_SetDifficultyLast_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetDifficultyLast_123_get_mut() -> &'static mut i32 {
    let cell = Stub_SetDifficultyLast_123.get_or_init(|| unsafe { __static_init_Stub_SetDifficultyLast_123() });
    &mut (*(cell as *const Stub_SetDifficultyLast_123_SyncCell<i32> as *mut Stub_SetDifficultyLast_123_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetDifficultyCount_124_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetDifficultyCount_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetDifficultyCount_124_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetDifficultyCount_124_SyncCell<T> {}

unsafe fn __static_init_Stub_SetDifficultyCount_124() -> Stub_SetDifficultyCount_124_SyncCell<i32> {
    Stub_SetDifficultyCount_124_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetDifficultyCount_124: std::sync::OnceLock<Stub_SetDifficultyCount_124_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetDifficultyCount_124_get() -> &'static i32 {
    &Stub_SetDifficultyCount_124.get_or_init(|| unsafe { __static_init_Stub_SetDifficultyCount_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetDifficultyCount_124_get_mut() -> &'static mut i32 {
    let cell = Stub_SetDifficultyCount_124.get_or_init(|| unsafe { __static_init_Stub_SetDifficultyCount_124() });
    &mut (*(cell as *const Stub_SetDifficultyCount_124_SyncCell<i32> as *mut Stub_SetDifficultyCount_124_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_PlayMovieCount_125_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_PlayMovieCount_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_PlayMovieCount_125_SyncCell<T> {}
unsafe impl<T> Send for Stub_PlayMovieCount_125_SyncCell<T> {}

unsafe fn __static_init_Stub_PlayMovieCount_125() -> Stub_PlayMovieCount_125_SyncCell<i32> {
    Stub_PlayMovieCount_125_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_PlayMovieCount_125: std::sync::OnceLock<Stub_PlayMovieCount_125_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_PlayMovieCount_125_get() -> &'static i32 {
    &Stub_PlayMovieCount_125.get_or_init(|| unsafe { __static_init_Stub_PlayMovieCount_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_PlayMovieCount_125_get_mut() -> &'static mut i32 {
    let cell = Stub_PlayMovieCount_125.get_or_init(|| unsafe { __static_init_Stub_PlayMovieCount_125() });
    &mut (*(cell as *const Stub_PlayMovieCount_125_SyncCell<i32> as *mut Stub_PlayMovieCount_125_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetPaletteCount_126_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetPaletteCount_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetPaletteCount_126_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetPaletteCount_126_SyncCell<T> {}

unsafe fn __static_init_Stub_SetPaletteCount_126() -> Stub_SetPaletteCount_126_SyncCell<i32> {
    Stub_SetPaletteCount_126_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetPaletteCount_126: std::sync::OnceLock<Stub_SetPaletteCount_126_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteCount_126_get() -> &'static i32 {
    &Stub_SetPaletteCount_126.get_or_init(|| unsafe { __static_init_Stub_SetPaletteCount_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteCount_126_get_mut() -> &'static mut i32 {
    let cell = Stub_SetPaletteCount_126.get_or_init(|| unsafe { __static_init_Stub_SetPaletteCount_126() });
    &mut (*(cell as *const Stub_SetPaletteCount_126_SyncCell<i32> as *mut Stub_SetPaletteCount_126_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_HandleTeamCount_127_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_HandleTeamCount_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_HandleTeamCount_127_SyncCell<T> {}
unsafe impl<T> Send for Stub_HandleTeamCount_127_SyncCell<T> {}

unsafe fn __static_init_Stub_HandleTeamCount_127() -> Stub_HandleTeamCount_127_SyncCell<i32> {
    Stub_HandleTeamCount_127_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_HandleTeamCount_127: std::sync::OnceLock<Stub_HandleTeamCount_127_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_HandleTeamCount_127_get() -> &'static i32 {
    &Stub_HandleTeamCount_127.get_or_init(|| unsafe { __static_init_Stub_HandleTeamCount_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_HandleTeamCount_127_get_mut() -> &'static mut i32 {
    let cell = Stub_HandleTeamCount_127.get_or_init(|| unsafe { __static_init_Stub_HandleTeamCount_127() });
    &mut (*(cell as *const Stub_HandleTeamCount_127_SyncCell<i32> as *mut Stub_HandleTeamCount_127_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_HandleTeamLast_128_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_HandleTeamLast_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_HandleTeamLast_128_SyncCell<T> {}
unsafe impl<T> Send for Stub_HandleTeamLast_128_SyncCell<T> {}

unsafe fn __static_init_Stub_HandleTeamLast_128() -> Stub_HandleTeamLast_128_SyncCell<i32> {
    Stub_HandleTeamLast_128_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_HandleTeamLast_128: std::sync::OnceLock<Stub_HandleTeamLast_128_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_HandleTeamLast_128_get() -> &'static i32 {
    &Stub_HandleTeamLast_128.get_or_init(|| unsafe { __static_init_Stub_HandleTeamLast_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_HandleTeamLast_128_get_mut() -> &'static mut i32 {
    let cell = Stub_HandleTeamLast_128.get_or_init(|| unsafe { __static_init_Stub_HandleTeamLast_128() });
    &mut (*(cell as *const Stub_HandleTeamLast_128_SyncCell<i32> as *mut Stub_HandleTeamLast_128_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_UnselectAllCount_129_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_UnselectAllCount_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_UnselectAllCount_129_SyncCell<T> {}
unsafe impl<T> Send for Stub_UnselectAllCount_129_SyncCell<T> {}

unsafe fn __static_init_Stub_UnselectAllCount_129() -> Stub_UnselectAllCount_129_SyncCell<i32> {
    Stub_UnselectAllCount_129_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_UnselectAllCount_129: std::sync::OnceLock<Stub_UnselectAllCount_129_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnselectAllCount_129_get() -> &'static i32 {
    &Stub_UnselectAllCount_129.get_or_init(|| unsafe { __static_init_Stub_UnselectAllCount_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnselectAllCount_129_get_mut() -> &'static mut i32 {
    let cell = Stub_UnselectAllCount_129.get_or_init(|| unsafe { __static_init_Stub_UnselectAllCount_129() });
    &mut (*(cell as *const Stub_UnselectAllCount_129_SyncCell<i32> as *mut Stub_UnselectAllCount_129_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LoadGameCount_130_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LoadGameCount_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LoadGameCount_130_SyncCell<T> {}
unsafe impl<T> Send for Stub_LoadGameCount_130_SyncCell<T> {}

unsafe fn __static_init_Stub_LoadGameCount_130() -> Stub_LoadGameCount_130_SyncCell<i32> {
    Stub_LoadGameCount_130_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_LoadGameCount_130: std::sync::OnceLock<Stub_LoadGameCount_130_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadGameCount_130_get() -> &'static i32 {
    &Stub_LoadGameCount_130.get_or_init(|| unsafe { __static_init_Stub_LoadGameCount_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadGameCount_130_get_mut() -> &'static mut i32 {
    let cell = Stub_LoadGameCount_130.get_or_init(|| unsafe { __static_init_Stub_LoadGameCount_130() });
    &mut (*(cell as *const Stub_LoadGameCount_130_SyncCell<i32> as *mut Stub_LoadGameCount_130_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SaveGameCount_131_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SaveGameCount_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SaveGameCount_131_SyncCell<T> {}
unsafe impl<T> Send for Stub_SaveGameCount_131_SyncCell<T> {}

unsafe fn __static_init_Stub_SaveGameCount_131() -> Stub_SaveGameCount_131_SyncCell<i32> {
    Stub_SaveGameCount_131_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SaveGameCount_131: std::sync::OnceLock<Stub_SaveGameCount_131_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SaveGameCount_131_get() -> &'static i32 {
    &Stub_SaveGameCount_131.get_or_init(|| unsafe { __static_init_Stub_SaveGameCount_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SaveGameCount_131_get_mut() -> &'static mut i32 {
    let cell = Stub_SaveGameCount_131.get_or_init(|| unsafe { __static_init_Stub_SaveGameCount_131() });
    &mut (*(cell as *const Stub_SaveGameCount_131_SyncCell<i32> as *mut Stub_SaveGameCount_131_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_StartScenarioCount_132_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_StartScenarioCount_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_StartScenarioCount_132_SyncCell<T> {}
unsafe impl<T> Send for Stub_StartScenarioCount_132_SyncCell<T> {}

unsafe fn __static_init_Stub_StartScenarioCount_132() -> Stub_StartScenarioCount_132_SyncCell<i32> {
    Stub_StartScenarioCount_132_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_StartScenarioCount_132: std::sync::OnceLock<Stub_StartScenarioCount_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_StartScenarioCount_132_get() -> &'static i32 {
    &Stub_StartScenarioCount_132.get_or_init(|| unsafe { __static_init_Stub_StartScenarioCount_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_StartScenarioCount_132_get_mut() -> &'static mut i32 {
    let cell = Stub_StartScenarioCount_132.get_or_init(|| unsafe { __static_init_Stub_StartScenarioCount_132() });
    &mut (*(cell as *const Stub_StartScenarioCount_132_SyncCell<i32> as *mut Stub_StartScenarioCount_132_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_IRandomLastMin_133_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_IRandomLastMin_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_IRandomLastMin_133_SyncCell<T> {}
unsafe impl<T> Send for Stub_IRandomLastMin_133_SyncCell<T> {}

unsafe fn __static_init_Stub_IRandomLastMin_133() -> Stub_IRandomLastMin_133_SyncCell<i32> {
    Stub_IRandomLastMin_133_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_IRandomLastMin_133: std::sync::OnceLock<Stub_IRandomLastMin_133_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_IRandomLastMin_133_get() -> &'static i32 {
    &Stub_IRandomLastMin_133.get_or_init(|| unsafe { __static_init_Stub_IRandomLastMin_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_IRandomLastMin_133_get_mut() -> &'static mut i32 {
    let cell = Stub_IRandomLastMin_133.get_or_init(|| unsafe { __static_init_Stub_IRandomLastMin_133() });
    &mut (*(cell as *const Stub_IRandomLastMin_133_SyncCell<i32> as *mut Stub_IRandomLastMin_133_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_IRandomLastMax_134_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_IRandomLastMax_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_IRandomLastMax_134_SyncCell<T> {}
unsafe impl<T> Send for Stub_IRandomLastMax_134_SyncCell<T> {}

unsafe fn __static_init_Stub_IRandomLastMax_134() -> Stub_IRandomLastMax_134_SyncCell<i32> {
    Stub_IRandomLastMax_134_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_IRandomLastMax_134: std::sync::OnceLock<Stub_IRandomLastMax_134_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_IRandomLastMax_134_get() -> &'static i32 {
    &Stub_IRandomLastMax_134.get_or_init(|| unsafe { __static_init_Stub_IRandomLastMax_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_IRandomLastMax_134_get_mut() -> &'static mut i32 {
    let cell = Stub_IRandomLastMax_134.get_or_init(|| unsafe { __static_init_Stub_IRandomLastMax_134() });
    &mut (*(cell as *const Stub_IRandomLastMax_134_SyncCell<i32> as *mut Stub_IRandomLastMax_134_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_IRandomReturn_135_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_IRandomReturn_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_IRandomReturn_135_SyncCell<T> {}
unsafe impl<T> Send for Stub_IRandomReturn_135_SyncCell<T> {}

unsafe fn __static_init_Stub_IRandomReturn_135() -> Stub_IRandomReturn_135_SyncCell<i32> {
    Stub_IRandomReturn_135_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_IRandomReturn_135: std::sync::OnceLock<Stub_IRandomReturn_135_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_IRandomReturn_135_get() -> &'static i32 {
    &Stub_IRandomReturn_135.get_or_init(|| unsafe { __static_init_Stub_IRandomReturn_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_IRandomReturn_135_get_mut() -> &'static mut i32 {
    let cell = Stub_IRandomReturn_135.get_or_init(|| unsafe { __static_init_Stub_IRandomReturn_135() });
    &mut (*(cell as *const Stub_IRandomReturn_135_SyncCell<i32> as *mut Stub_IRandomReturn_135_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayCreateCount_136_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayCreateCount_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayCreateCount_136_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayCreateCount_136_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayCreateCount_136() -> Stub_SafeArrayCreateCount_136_SyncCell<i32> {
    Stub_SafeArrayCreateCount_136_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayCreateCount_136: std::sync::OnceLock<Stub_SafeArrayCreateCount_136_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayCreateCount_136_get() -> &'static i32 {
    &Stub_SafeArrayCreateCount_136.get_or_init(|| unsafe { __static_init_Stub_SafeArrayCreateCount_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayCreateCount_136_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayCreateCount_136.get_or_init(|| unsafe { __static_init_Stub_SafeArrayCreateCount_136() });
    &mut (*(cell as *const Stub_SafeArrayCreateCount_136_SyncCell<i32> as *mut Stub_SafeArrayCreateCount_136_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayLastVT_137_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayLastVT_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayLastVT_137_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayLastVT_137_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayLastVT_137() -> Stub_SafeArrayLastVT_137_SyncCell<i32> {
    Stub_SafeArrayLastVT_137_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayLastVT_137: std::sync::OnceLock<Stub_SafeArrayLastVT_137_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastVT_137_get() -> &'static i32 {
    &Stub_SafeArrayLastVT_137.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastVT_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastVT_137_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayLastVT_137.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastVT_137() });
    &mut (*(cell as *const Stub_SafeArrayLastVT_137_SyncCell<i32> as *mut Stub_SafeArrayLastVT_137_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayLastElements_138_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayLastElements_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayLastElements_138_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayLastElements_138_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayLastElements_138() -> Stub_SafeArrayLastElements_138_SyncCell<u32> {
    Stub_SafeArrayLastElements_138_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayLastElements_138: std::sync::OnceLock<Stub_SafeArrayLastElements_138_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastElements_138_get() -> &'static u32 {
    &Stub_SafeArrayLastElements_138.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastElements_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastElements_138_get_mut() -> &'static mut u32 {
    let cell = Stub_SafeArrayLastElements_138.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastElements_138() });
    &mut (*(cell as *const Stub_SafeArrayLastElements_138_SyncCell<u32> as *mut Stub_SafeArrayLastElements_138_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayAccessCount_139_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayAccessCount_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayAccessCount_139_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayAccessCount_139_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayAccessCount_139() -> Stub_SafeArrayAccessCount_139_SyncCell<i32> {
    Stub_SafeArrayAccessCount_139_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayAccessCount_139: std::sync::OnceLock<Stub_SafeArrayAccessCount_139_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayAccessCount_139_get() -> &'static i32 {
    &Stub_SafeArrayAccessCount_139.get_or_init(|| unsafe { __static_init_Stub_SafeArrayAccessCount_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayAccessCount_139_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayAccessCount_139.get_or_init(|| unsafe { __static_init_Stub_SafeArrayAccessCount_139() });
    &mut (*(cell as *const Stub_SafeArrayAccessCount_139_SyncCell<i32> as *mut Stub_SafeArrayAccessCount_139_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayUnaccessCount_140_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayUnaccessCount_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayUnaccessCount_140_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayUnaccessCount_140_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayUnaccessCount_140() -> Stub_SafeArrayUnaccessCount_140_SyncCell<i32> {
    Stub_SafeArrayUnaccessCount_140_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayUnaccessCount_140: std::sync::OnceLock<Stub_SafeArrayUnaccessCount_140_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayUnaccessCount_140_get() -> &'static i32 {
    &Stub_SafeArrayUnaccessCount_140.get_or_init(|| unsafe { __static_init_Stub_SafeArrayUnaccessCount_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayUnaccessCount_140_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayUnaccessCount_140.get_or_init(|| unsafe { __static_init_Stub_SafeArrayUnaccessCount_140() });
    &mut (*(cell as *const Stub_SafeArrayUnaccessCount_140_SyncCell<i32> as *mut Stub_SafeArrayUnaccessCount_140_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayFailAccess_141_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayFailAccess_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayFailAccess_141_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayFailAccess_141_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayFailAccess_141() -> Stub_SafeArrayFailAccess_141_SyncCell<i32> {
    Stub_SafeArrayFailAccess_141_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayFailAccess_141: std::sync::OnceLock<Stub_SafeArrayFailAccess_141_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayFailAccess_141_get() -> &'static i32 {
    &Stub_SafeArrayFailAccess_141.get_or_init(|| unsafe { __static_init_Stub_SafeArrayFailAccess_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayFailAccess_141_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayFailAccess_141.get_or_init(|| unsafe { __static_init_Stub_SafeArrayFailAccess_141() });
    &mut (*(cell as *const Stub_SafeArrayFailAccess_141_SyncCell<i32> as *mut Stub_SafeArrayFailAccess_141_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileCtorCount_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileCtorCount_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileCtorCount_83_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileCtorCount_83_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileCtorCount_83() -> Stub_CCFileCtorCount_83_SyncCell<i32> {
    Stub_CCFileCtorCount_83_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileCtorCount_83: std::sync::OnceLock<Stub_CCFileCtorCount_83_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileCtorCount_83_get() -> &'static i32 {
    &Stub_CCFileCtorCount_83.get_or_init(|| unsafe { __static_init_Stub_CCFileCtorCount_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileCtorCount_83_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileCtorCount_83.get_or_init(|| unsafe { __static_init_Stub_CCFileCtorCount_83() });
    &mut (*(cell as *const Stub_CCFileCtorCount_83_SyncCell<i32> as *mut Stub_CCFileCtorCount_83_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileReadCount_142_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileReadCount_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileReadCount_142_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileReadCount_142_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileReadCount_142() -> Stub_CCFileReadCount_142_SyncCell<i32> {
    Stub_CCFileReadCount_142_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileReadCount_142: std::sync::OnceLock<Stub_CCFileReadCount_142_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileReadCount_142_get() -> &'static i32 {
    &Stub_CCFileReadCount_142.get_or_init(|| unsafe { __static_init_Stub_CCFileReadCount_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileReadCount_142_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileReadCount_142.get_or_init(|| unsafe { __static_init_Stub_CCFileReadCount_142() });
    &mut (*(cell as *const Stub_CCFileReadCount_142_SyncCell<i32> as *mut Stub_CCFileReadCount_142_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ClearSearchDrivesCount_143_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ClearSearchDrivesCount_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ClearSearchDrivesCount_143_SyncCell<T> {}
unsafe impl<T> Send for Stub_ClearSearchDrivesCount_143_SyncCell<T> {}

unsafe fn __static_init_Stub_ClearSearchDrivesCount_143() -> Stub_ClearSearchDrivesCount_143_SyncCell<i32> {
    Stub_ClearSearchDrivesCount_143_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ClearSearchDrivesCount_143: std::sync::OnceLock<Stub_ClearSearchDrivesCount_143_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearSearchDrivesCount_143_get() -> &'static i32 {
    &Stub_ClearSearchDrivesCount_143.get_or_init(|| unsafe { __static_init_Stub_ClearSearchDrivesCount_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearSearchDrivesCount_143_get_mut() -> &'static mut i32 {
    let cell = Stub_ClearSearchDrivesCount_143.get_or_init(|| unsafe { __static_init_Stub_ClearSearchDrivesCount_143() });
    &mut (*(cell as *const Stub_ClearSearchDrivesCount_143_SyncCell<i32> as *mut Stub_ClearSearchDrivesCount_143_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ResetRawPathCount_144_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ResetRawPathCount_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ResetRawPathCount_144_SyncCell<T> {}
unsafe impl<T> Send for Stub_ResetRawPathCount_144_SyncCell<T> {}

unsafe fn __static_init_Stub_ResetRawPathCount_144() -> Stub_ResetRawPathCount_144_SyncCell<i32> {
    Stub_ResetRawPathCount_144_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ResetRawPathCount_144: std::sync::OnceLock<Stub_ResetRawPathCount_144_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetRawPathCount_144_get() -> &'static i32 {
    &Stub_ResetRawPathCount_144.get_or_init(|| unsafe { __static_init_Stub_ResetRawPathCount_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetRawPathCount_144_get_mut() -> &'static mut i32 {
    let cell = Stub_ResetRawPathCount_144.get_or_init(|| unsafe { __static_init_Stub_ResetRawPathCount_144() });
    &mut (*(cell as *const Stub_ResetRawPathCount_144_SyncCell<i32> as *mut Stub_ResetRawPathCount_144_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetSearchDrivesCount_145_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetSearchDrivesCount_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetSearchDrivesCount_145_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetSearchDrivesCount_145_SyncCell<T> {}

unsafe fn __static_init_Stub_SetSearchDrivesCount_145() -> Stub_SetSearchDrivesCount_145_SyncCell<i32> {
    Stub_SetSearchDrivesCount_145_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetSearchDrivesCount_145: std::sync::OnceLock<Stub_SetSearchDrivesCount_145_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesCount_145_get() -> &'static i32 {
    &Stub_SetSearchDrivesCount_145.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesCount_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesCount_145_get_mut() -> &'static mut i32 {
    let cell = Stub_SetSearchDrivesCount_145.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesCount_145() });
    &mut (*(cell as *const Stub_SetSearchDrivesCount_145_SyncCell<i32> as *mut Stub_SetSearchDrivesCount_145_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetSearchDrivesLast_146_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetSearchDrivesLast_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetSearchDrivesLast_146_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetSearchDrivesLast_146_SyncCell<T> {}

unsafe fn __static_init_Stub_SetSearchDrivesLast_146() -> Stub_SetSearchDrivesLast_146_SyncCell<[c_char; 260]> {
    Stub_SetSearchDrivesLast_146_SyncCell(unsafe {  [(0 as c_char); 260] 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetSearchDrivesLast_146: std::sync::OnceLock<Stub_SetSearchDrivesLast_146_SyncCell<[c_char; 260]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesLast_146_get() -> &'static [c_char; 260] {
    &Stub_SetSearchDrivesLast_146.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesLast_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesLast_146_get_mut() -> &'static mut [c_char; 260] {
    let cell = Stub_SetSearchDrivesLast_146.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesLast_146() });
    &mut (*(cell as *const Stub_SetSearchDrivesLast_146_SyncCell<[c_char; 260]> as *mut Stub_SetSearchDrivesLast_146_SyncCell<[c_char; 260]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FileCtorCount_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FileCtorCount_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FileCtorCount_85_SyncCell<T> {}
unsafe impl<T> Send for Stub_FileCtorCount_85_SyncCell<T> {}

unsafe fn __static_init_Stub_FileCtorCount_85() -> Stub_FileCtorCount_85_SyncCell<i32> {
    Stub_FileCtorCount_85_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_FileCtorCount_85: std::sync::OnceLock<Stub_FileCtorCount_85_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileCtorCount_85_get() -> &'static i32 {
    &Stub_FileCtorCount_85.get_or_init(|| unsafe { __static_init_Stub_FileCtorCount_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileCtorCount_85_get_mut() -> &'static mut i32 {
    let cell = Stub_FileCtorCount_85.get_or_init(|| unsafe { __static_init_Stub_FileCtorCount_85() });
    &mut (*(cell as *const Stub_FileCtorCount_85_SyncCell<i32> as *mut Stub_FileCtorCount_85_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MixFileCtorCount_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MixFileCtorCount_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MixFileCtorCount_84_SyncCell<T> {}
unsafe impl<T> Send for Stub_MixFileCtorCount_84_SyncCell<T> {}

unsafe fn __static_init_Stub_MixFileCtorCount_84() -> Stub_MixFileCtorCount_84_SyncCell<i32> {
    Stub_MixFileCtorCount_84_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_MixFileCtorCount_84: std::sync::OnceLock<Stub_MixFileCtorCount_84_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileCtorCount_84_get() -> &'static i32 {
    &Stub_MixFileCtorCount_84.get_or_init(|| unsafe { __static_init_Stub_MixFileCtorCount_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileCtorCount_84_get_mut() -> &'static mut i32 {
    let cell = Stub_MixFileCtorCount_84.get_or_init(|| unsafe { __static_init_Stub_MixFileCtorCount_84() });
    &mut (*(cell as *const Stub_MixFileCtorCount_84_SyncCell<i32> as *mut Stub_MixFileCtorCount_84_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MixFileRetrieveCount_147_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MixFileRetrieveCount_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MixFileRetrieveCount_147_SyncCell<T> {}
unsafe impl<T> Send for Stub_MixFileRetrieveCount_147_SyncCell<T> {}

unsafe fn __static_init_Stub_MixFileRetrieveCount_147() -> Stub_MixFileRetrieveCount_147_SyncCell<i32> {
    Stub_MixFileRetrieveCount_147_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_MixFileRetrieveCount_147: std::sync::OnceLock<Stub_MixFileRetrieveCount_147_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileRetrieveCount_147_get() -> &'static i32 {
    &Stub_MixFileRetrieveCount_147.get_or_init(|| unsafe { __static_init_Stub_MixFileRetrieveCount_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileRetrieveCount_147_get_mut() -> &'static mut i32 {
    let cell = Stub_MixFileRetrieveCount_147.get_or_init(|| unsafe { __static_init_Stub_MixFileRetrieveCount_147() });
    &mut (*(cell as *const Stub_MixFileRetrieveCount_147_SyncCell<i32> as *mut Stub_MixFileRetrieveCount_147_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BuildFrameCount_148_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BuildFrameCount_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BuildFrameCount_148_SyncCell<T> {}
unsafe impl<T> Send for Stub_BuildFrameCount_148_SyncCell<T> {}

unsafe fn __static_init_Stub_BuildFrameCount_148() -> Stub_BuildFrameCount_148_SyncCell<i32> {
    Stub_BuildFrameCount_148_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_BuildFrameCount_148: std::sync::OnceLock<Stub_BuildFrameCount_148_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BuildFrameCount_148_get() -> &'static i32 {
    &Stub_BuildFrameCount_148.get_or_init(|| unsafe { __static_init_Stub_BuildFrameCount_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BuildFrameCount_148_get_mut() -> &'static mut i32 {
    let cell = Stub_BuildFrameCount_148.get_or_init(|| unsafe { __static_init_Stub_BuildFrameCount_148() });
    &mut (*(cell as *const Stub_BuildFrameCount_148_SyncCell<i32> as *mut Stub_BuildFrameCount_148_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BufferFrameCount_149_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BufferFrameCount_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BufferFrameCount_149_SyncCell<T> {}
unsafe impl<T> Send for Stub_BufferFrameCount_149_SyncCell<T> {}

unsafe fn __static_init_Stub_BufferFrameCount_149() -> Stub_BufferFrameCount_149_SyncCell<i32> {
    Stub_BufferFrameCount_149_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_BufferFrameCount_149: std::sync::OnceLock<Stub_BufferFrameCount_149_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BufferFrameCount_149_get() -> &'static i32 {
    &Stub_BufferFrameCount_149.get_or_init(|| unsafe { __static_init_Stub_BufferFrameCount_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BufferFrameCount_149_get_mut() -> &'static mut i32 {
    let cell = Stub_BufferFrameCount_149.get_or_init(|| unsafe { __static_init_Stub_BufferFrameCount_149() });
    &mut (*(cell as *const Stub_BufferFrameCount_149_SyncCell<i32> as *mut Stub_BufferFrameCount_149_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetLogicPageCount_150_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetLogicPageCount_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetLogicPageCount_150_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetLogicPageCount_150_SyncCell<T> {}

unsafe fn __static_init_Stub_SetLogicPageCount_150() -> Stub_SetLogicPageCount_150_SyncCell<i32> {
    Stub_SetLogicPageCount_150_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetLogicPageCount_150: std::sync::OnceLock<Stub_SetLogicPageCount_150_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetLogicPageCount_150_get() -> &'static i32 {
    &Stub_SetLogicPageCount_150.get_or_init(|| unsafe { __static_init_Stub_SetLogicPageCount_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetLogicPageCount_150_get_mut() -> &'static mut i32 {
    let cell = Stub_SetLogicPageCount_150.get_or_init(|| unsafe { __static_init_Stub_SetLogicPageCount_150() });
    &mut (*(cell as *const Stub_SetLogicPageCount_150_SyncCell<i32> as *mut Stub_SetLogicPageCount_150_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SidebarAICount_151_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SidebarAICount_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SidebarAICount_151_SyncCell<T> {}
unsafe impl<T> Send for Stub_SidebarAICount_151_SyncCell<T> {}

unsafe fn __static_init_Stub_SidebarAICount_151() -> Stub_SidebarAICount_151_SyncCell<i32> {
    Stub_SidebarAICount_151_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SidebarAICount_151: std::sync::OnceLock<Stub_SidebarAICount_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SidebarAICount_151_get() -> &'static i32 {
    &Stub_SidebarAICount_151.get_or_init(|| unsafe { __static_init_Stub_SidebarAICount_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SidebarAICount_151_get_mut() -> &'static mut i32 {
    let cell = Stub_SidebarAICount_151.get_or_init(|| unsafe { __static_init_Stub_SidebarAICount_151() });
    &mut (*(cell as *const Stub_SidebarAICount_151_SyncCell<i32> as *mut Stub_SidebarAICount_151_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SidebarRecalcCount_152_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SidebarRecalcCount_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SidebarRecalcCount_152_SyncCell<T> {}
unsafe impl<T> Send for Stub_SidebarRecalcCount_152_SyncCell<T> {}

unsafe fn __static_init_Stub_SidebarRecalcCount_152() -> Stub_SidebarRecalcCount_152_SyncCell<i32> {
    Stub_SidebarRecalcCount_152_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SidebarRecalcCount_152: std::sync::OnceLock<Stub_SidebarRecalcCount_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SidebarRecalcCount_152_get() -> &'static i32 {
    &Stub_SidebarRecalcCount_152.get_or_init(|| unsafe { __static_init_Stub_SidebarRecalcCount_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SidebarRecalcCount_152_get_mut() -> &'static mut i32 {
    let cell = Stub_SidebarRecalcCount_152.get_or_init(|| unsafe { __static_init_Stub_SidebarRecalcCount_152() });
    &mut (*(cell as *const Stub_SidebarRecalcCount_152_SyncCell<i32> as *mut Stub_SidebarRecalcCount_152_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReadScenarioIniCount_153_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReadScenarioIniCount_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReadScenarioIniCount_153_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReadScenarioIniCount_153_SyncCell<T> {}

unsafe fn __static_init_Stub_ReadScenarioIniCount_153() -> Stub_ReadScenarioIniCount_153_SyncCell<i32> {
    Stub_ReadScenarioIniCount_153_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ReadScenarioIniCount_153: std::sync::OnceLock<Stub_ReadScenarioIniCount_153_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadScenarioIniCount_153_get() -> &'static i32 {
    &Stub_ReadScenarioIniCount_153.get_or_init(|| unsafe { __static_init_Stub_ReadScenarioIniCount_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadScenarioIniCount_153_get_mut() -> &'static mut i32 {
    let cell = Stub_ReadScenarioIniCount_153.get_or_init(|| unsafe { __static_init_Stub_ReadScenarioIniCount_153() });
    &mut (*(cell as *const Stub_ReadScenarioIniCount_153_SyncCell<i32> as *mut Stub_ReadScenarioIniCount_153_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReadScenarioIniReturn_154_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReadScenarioIniReturn_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReadScenarioIniReturn_154_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReadScenarioIniReturn_154_SyncCell<T> {}

unsafe fn __static_init_Stub_ReadScenarioIniReturn_154() -> Stub_ReadScenarioIniReturn_154_SyncCell<i32> {
    Stub_ReadScenarioIniReturn_154_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ReadScenarioIniReturn_154: std::sync::OnceLock<Stub_ReadScenarioIniReturn_154_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadScenarioIniReturn_154_get() -> &'static i32 {
    &Stub_ReadScenarioIniReturn_154.get_or_init(|| unsafe { __static_init_Stub_ReadScenarioIniReturn_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadScenarioIniReturn_154_get_mut() -> &'static mut i32 {
    let cell = Stub_ReadScenarioIniReturn_154.get_or_init(|| unsafe { __static_init_Stub_ReadScenarioIniReturn_154() });
    &mut (*(cell as *const Stub_ReadScenarioIniReturn_154_SyncCell<i32> as *mut Stub_ReadScenarioIniReturn_154_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LoadGameReturn_155_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LoadGameReturn_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LoadGameReturn_155_SyncCell<T> {}
unsafe impl<T> Send for Stub_LoadGameReturn_155_SyncCell<T> {}

unsafe fn __static_init_Stub_LoadGameReturn_155() -> Stub_LoadGameReturn_155_SyncCell<i32> {
    Stub_LoadGameReturn_155_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_LoadGameReturn_155: std::sync::OnceLock<Stub_LoadGameReturn_155_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadGameReturn_155_get() -> &'static i32 {
    &Stub_LoadGameReturn_155.get_or_init(|| unsafe { __static_init_Stub_LoadGameReturn_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadGameReturn_155_get_mut() -> &'static mut i32 {
    let cell = Stub_LoadGameReturn_155.get_or_init(|| unsafe { __static_init_Stub_LoadGameReturn_155() });
    &mut (*(cell as *const Stub_LoadGameReturn_155_SyncCell<i32> as *mut Stub_LoadGameReturn_155_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SaveGameReturn_156_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SaveGameReturn_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SaveGameReturn_156_SyncCell<T> {}
unsafe impl<T> Send for Stub_SaveGameReturn_156_SyncCell<T> {}

unsafe fn __static_init_Stub_SaveGameReturn_156() -> Stub_SaveGameReturn_156_SyncCell<i32> {
    Stub_SaveGameReturn_156_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SaveGameReturn_156: std::sync::OnceLock<Stub_SaveGameReturn_156_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SaveGameReturn_156_get() -> &'static i32 {
    &Stub_SaveGameReturn_156.get_or_init(|| unsafe { __static_init_Stub_SaveGameReturn_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SaveGameReturn_156_get_mut() -> &'static mut i32 {
    let cell = Stub_SaveGameReturn_156.get_or_init(|| unsafe { __static_init_Stub_SaveGameReturn_156() });
    &mut (*(cell as *const Stub_SaveGameReturn_156_SyncCell<i32> as *mut Stub_SaveGameReturn_156_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_StartScenarioReturn_157_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_StartScenarioReturn_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_StartScenarioReturn_157_SyncCell<T> {}
unsafe impl<T> Send for Stub_StartScenarioReturn_157_SyncCell<T> {}

unsafe fn __static_init_Stub_StartScenarioReturn_157() -> Stub_StartScenarioReturn_157_SyncCell<i32> {
    Stub_StartScenarioReturn_157_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_StartScenarioReturn_157: std::sync::OnceLock<Stub_StartScenarioReturn_157_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_StartScenarioReturn_157_get() -> &'static i32 {
    &Stub_StartScenarioReturn_157.get_or_init(|| unsafe { __static_init_Stub_StartScenarioReturn_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_StartScenarioReturn_157_get_mut() -> &'static mut i32 {
    let cell = Stub_StartScenarioReturn_157.get_or_init(|| unsafe { __static_init_Stub_StartScenarioReturn_157() });
    &mut (*(cell as *const Stub_StartScenarioReturn_157_SyncCell<i32> as *mut Stub_StartScenarioReturn_157_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TargetLegalReturn_158_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TargetLegalReturn_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TargetLegalReturn_158_SyncCell<T> {}
unsafe impl<T> Send for Stub_TargetLegalReturn_158_SyncCell<T> {}

unsafe fn __static_init_Stub_TargetLegalReturn_158() -> Stub_TargetLegalReturn_158_SyncCell<i32> {
    Stub_TargetLegalReturn_158_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_TargetLegalReturn_158: std::sync::OnceLock<Stub_TargetLegalReturn_158_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TargetLegalReturn_158_get() -> &'static i32 {
    &Stub_TargetLegalReturn_158.get_or_init(|| unsafe { __static_init_Stub_TargetLegalReturn_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TargetLegalReturn_158_get_mut() -> &'static mut i32 {
    let cell = Stub_TargetLegalReturn_158.get_or_init(|| unsafe { __static_init_Stub_TargetLegalReturn_158() });
    &mut (*(cell as *const Stub_TargetLegalReturn_158_SyncCell<i32> as *mut Stub_TargetLegalReturn_158_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BestObjectActionReturn_159_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BestObjectActionReturn_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BestObjectActionReturn_159_SyncCell<T> {}
unsafe impl<T> Send for Stub_BestObjectActionReturn_159_SyncCell<T> {}

unsafe fn __static_init_Stub_BestObjectActionReturn_159() -> Stub_BestObjectActionReturn_159_SyncCell<i32> {
    Stub_BestObjectActionReturn_159_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_BestObjectActionReturn_159: std::sync::OnceLock<Stub_BestObjectActionReturn_159_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BestObjectActionReturn_159_get() -> &'static i32 {
    &Stub_BestObjectActionReturn_159.get_or_init(|| unsafe { __static_init_Stub_BestObjectActionReturn_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BestObjectActionReturn_159_get_mut() -> &'static mut i32 {
    let cell = Stub_BestObjectActionReturn_159.get_or_init(|| unsafe { __static_init_Stub_BestObjectActionReturn_159() });
    &mut (*(cell as *const Stub_BestObjectActionReturn_159_SyncCell<i32> as *mut Stub_BestObjectActionReturn_159_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TimeGetTimeReturn_160_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TimeGetTimeReturn_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TimeGetTimeReturn_160_SyncCell<T> {}
unsafe impl<T> Send for Stub_TimeGetTimeReturn_160_SyncCell<T> {}

unsafe fn __static_init_Stub_TimeGetTimeReturn_160() -> Stub_TimeGetTimeReturn_160_SyncCell<u32> {
    Stub_TimeGetTimeReturn_160_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static Stub_TimeGetTimeReturn_160: std::sync::OnceLock<Stub_TimeGetTimeReturn_160_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TimeGetTimeReturn_160_get() -> &'static u32 {
    &Stub_TimeGetTimeReturn_160.get_or_init(|| unsafe { __static_init_Stub_TimeGetTimeReturn_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TimeGetTimeReturn_160_get_mut() -> &'static mut u32 {
    let cell = Stub_TimeGetTimeReturn_160.get_or_init(|| unsafe { __static_init_Stub_TimeGetTimeReturn_160() });
    &mut (*(cell as *const Stub_TimeGetTimeReturn_160_SyncCell<u32> as *mut Stub_TimeGetTimeReturn_160_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerWins_18_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerWins_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerWins_18_SyncCell<T> {}
unsafe impl<T> Send for PlayerWins_18_SyncCell<T> {}

unsafe fn __static_init_PlayerWins_18() -> PlayerWins_18_SyncCell<bool> {
    PlayerWins_18_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerWins_18: std::sync::OnceLock<PlayerWins_18_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_18_get() -> &'static bool {
    &PlayerWins_18.get_or_init(|| unsafe { __static_init_PlayerWins_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_18_get_mut() -> &'static mut bool {
    let cell = PlayerWins_18.get_or_init(|| unsafe { __static_init_PlayerWins_18() });
    &mut (*(cell as *const PlayerWins_18_SyncCell<bool> as *mut PlayerWins_18_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerLoses_19_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerLoses_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerLoses_19_SyncCell<T> {}
unsafe impl<T> Send for PlayerLoses_19_SyncCell<T> {}

unsafe fn __static_init_PlayerLoses_19() -> PlayerLoses_19_SyncCell<bool> {
    PlayerLoses_19_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerLoses_19: std::sync::OnceLock<PlayerLoses_19_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_19_get() -> &'static bool {
    &PlayerLoses_19.get_or_init(|| unsafe { __static_init_PlayerLoses_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_19_get_mut() -> &'static mut bool {
    let cell = PlayerLoses_19.get_or_init(|| unsafe { __static_init_PlayerLoses_19() });
    &mut (*(cell as *const PlayerLoses_19_SyncCell<bool> as *mut PlayerLoses_19_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerRestarts_20_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerRestarts_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerRestarts_20_SyncCell<T> {}
unsafe impl<T> Send for PlayerRestarts_20_SyncCell<T> {}

unsafe fn __static_init_PlayerRestarts_20() -> PlayerRestarts_20_SyncCell<bool> {
    PlayerRestarts_20_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerRestarts_20: std::sync::OnceLock<PlayerRestarts_20_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerRestarts_20_get() -> &'static bool {
    &PlayerRestarts_20.get_or_init(|| unsafe { __static_init_PlayerRestarts_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerRestarts_20_get_mut() -> &'static mut bool {
    let cell = PlayerRestarts_20.get_or_init(|| unsafe { __static_init_PlayerRestarts_20() });
    &mut (*(cell as *const PlayerRestarts_20_SyncCell<bool> as *mut PlayerRestarts_20_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SabotagedType_21_SyncCell<T>(T);
impl<T> std::ops::Deref for SabotagedType_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SabotagedType_21_SyncCell<T> {}
unsafe impl<T> Send for SabotagedType_21_SyncCell<T> {}

unsafe fn __static_init_SabotagedType_21() -> SabotagedType_21_SyncCell<i32> {
    SabotagedType_21_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static SabotagedType_21: std::sync::OnceLock<SabotagedType_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SabotagedType_21_get() -> &'static i32 {
    &SabotagedType_21.get_or_init(|| unsafe { __static_init_SabotagedType_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SabotagedType_21_get_mut() -> &'static mut i32 {
    let cell = SabotagedType_21.get_or_init(|| unsafe { __static_init_SabotagedType_21() });
    &mut (*(cell as *const SabotagedType_21_SyncCell<i32> as *mut SabotagedType_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_22_SyncCell<T> {}
unsafe impl<T> Send for Frame_22_SyncCell<T> {}

unsafe fn __static_init_Frame_22() -> Frame_22_SyncCell<i32> {
    Frame_22_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Frame_22: std::sync::OnceLock<Frame_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_22_get() -> &'static i32 {
    &Frame_22.get_or_init(|| unsafe { __static_init_Frame_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_22_get_mut() -> &'static mut i32 {
    let cell = Frame_22.get_or_init(|| unsafe { __static_init_Frame_22() });
    &mut (*(cell as *const Frame_22_SyncCell<i32> as *mut Frame_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Waypoint_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Waypoint_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Waypoint_23_SyncCell<T> {}
unsafe impl<T> Send for Waypoint_23_SyncCell<T> {}

unsafe fn __static_init_Waypoint_23() -> Waypoint_23_SyncCell<[i16; 100]> {
    Waypoint_23_SyncCell(unsafe {  [0_i16; 100] 
    })
}

/// The static, initialised exactly once.
pub static Waypoint_23: std::sync::OnceLock<Waypoint_23_SyncCell<[i16; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_23_get() -> &'static [i16; 100] {
    &Waypoint_23.get_or_init(|| unsafe { __static_init_Waypoint_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_23_get_mut() -> &'static mut [i16; 100] {
    let cell = Waypoint_23.get_or_init(|| unsafe { __static_init_Waypoint_23() });
    &mut (*(cell as *const Waypoint_23_SyncCell<[i16; 100]> as *mut Waypoint_23_SyncCell<[i16; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Whom_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Whom_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Whom_24_SyncCell<T> {}
unsafe impl<T> Send for Whom_24_SyncCell<T> {}

unsafe fn __static_init_Whom_24() -> Whom_24_SyncCell<i32> {
    Whom_24_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Whom_24: std::sync::OnceLock<Whom_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Whom_24_get() -> &'static i32 {
    &Whom_24.get_or_init(|| unsafe { __static_init_Whom_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Whom_24_get_mut() -> &'static mut i32 {
    let cell = Whom_24.get_or_init(|| unsafe { __static_init_Whom_24() });
    &mut (*(cell as *const Whom_24_SyncCell<i32> as *mut Whom_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EndCountDown_25_SyncCell<T>(T);
impl<T> std::ops::Deref for EndCountDown_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EndCountDown_25_SyncCell<T> {}
unsafe impl<T> Send for EndCountDown_25_SyncCell<T> {}

unsafe fn __static_init_EndCountDown_25() -> EndCountDown_25_SyncCell<i32> {
    EndCountDown_25_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static EndCountDown_25: std::sync::OnceLock<EndCountDown_25_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EndCountDown_25_get() -> &'static i32 {
    &EndCountDown_25.get_or_init(|| unsafe { __static_init_EndCountDown_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EndCountDown_25_get_mut() -> &'static mut i32 {
    let cell = EndCountDown_25.get_or_init(|| unsafe { __static_init_EndCountDown_25() });
    &mut (*(cell as *const EndCountDown_25_SyncCell<i32> as *mut EndCountDown_25_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_26_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_26_SyncCell<T> {}
unsafe impl<T> Send for GameActive_26_SyncCell<T> {}

unsafe fn __static_init_GameActive_26() -> GameActive_26_SyncCell<bool> {
    GameActive_26_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_26: std::sync::OnceLock<GameActive_26_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_26_get() -> &'static bool {
    &GameActive_26.get_or_init(|| unsafe { __static_init_GameActive_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_26_get_mut() -> &'static mut bool {
    let cell = GameActive_26.get_or_init(|| unsafe { __static_init_GameActive_26() });
    &mut (*(cell as *const GameActive_26_SyncCell<bool> as *mut GameActive_26_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_27_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_27_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_27_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_27() -> ScenarioInit_27_SyncCell<i32> {
    ScenarioInit_27_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_27: std::sync::OnceLock<ScenarioInit_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_27_get() -> &'static i32 {
    &ScenarioInit_27.get_or_init(|| unsafe { __static_init_ScenarioInit_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_27_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_27.get_or_init(|| unsafe { __static_init_ScenarioInit_27() });
    &mut (*(cell as *const ScenarioInit_27_SyncCell<i32> as *mut ScenarioInit_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_28_SyncCell<T> {}
unsafe impl<T> Send for Scenario_28_SyncCell<T> {}

unsafe fn __static_init_Scenario_28() -> Scenario_28_SyncCell<u32> {
    Scenario_28_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static Scenario_28: std::sync::OnceLock<Scenario_28_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_28_get() -> &'static u32 {
    &Scenario_28.get_or_init(|| unsafe { __static_init_Scenario_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_28_get_mut() -> &'static mut u32 {
    let cell = Scenario_28.get_or_init(|| unsafe { __static_init_Scenario_28() });
    &mut (*(cell as *const Scenario_28_SyncCell<u32> as *mut Scenario_28_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_29_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_29_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_29_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_29() -> ScenPlayer_29_SyncCell<ScenarioPlayerEnum> {
    ScenPlayer_29_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_29: std::sync::OnceLock<ScenPlayer_29_SyncCell<ScenarioPlayerEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_29_get() -> &'static ScenarioPlayerEnum {
    &ScenPlayer_29.get_or_init(|| unsafe { __static_init_ScenPlayer_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_29_get_mut() -> &'static mut ScenarioPlayerEnum {
    let cell = ScenPlayer_29.get_or_init(|| unsafe { __static_init_ScenPlayer_29() });
    &mut (*(cell as *const ScenPlayer_29_SyncCell<ScenarioPlayerEnum> as *mut ScenPlayer_29_SyncCell<ScenarioPlayerEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenDir_30_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenDir_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenDir_30_SyncCell<T> {}
unsafe impl<T> Send for ScenDir_30_SyncCell<T> {}

unsafe fn __static_init_ScenDir_30() -> ScenDir_30_SyncCell<ScenarioDirEnum> {
    ScenDir_30_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static ScenDir_30: std::sync::OnceLock<ScenDir_30_SyncCell<ScenarioDirEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_30_get() -> &'static ScenarioDirEnum {
    &ScenDir_30.get_or_init(|| unsafe { __static_init_ScenDir_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_30_get_mut() -> &'static mut ScenarioDirEnum {
    let cell = ScenDir_30.get_or_init(|| unsafe { __static_init_ScenDir_30() });
    &mut (*(cell as *const ScenDir_30_SyncCell<ScenarioDirEnum> as *mut ScenDir_30_SyncCell<ScenarioDirEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenVar_31_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenVar_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenVar_31_SyncCell<T> {}
unsafe impl<T> Send for ScenVar_31_SyncCell<T> {}

unsafe fn __static_init_ScenVar_31() -> ScenVar_31_SyncCell<ScenarioVarEnum> {
    ScenVar_31_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static ScenVar_31: std::sync::OnceLock<ScenVar_31_SyncCell<ScenarioVarEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenVar_31_get() -> &'static ScenarioVarEnum {
    &ScenVar_31.get_or_init(|| unsafe { __static_init_ScenVar_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenVar_31_get_mut() -> &'static mut ScenarioVarEnum {
    let cell = ScenVar_31.get_or_init(|| unsafe { __static_init_ScenVar_31() });
    &mut (*(cell as *const ScenVar_31_SyncCell<ScenarioVarEnum> as *mut ScenVar_31_SyncCell<ScenarioVarEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioName_32_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioName_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioName_32_SyncCell<T> {}
unsafe impl<T> Send for ScenarioName_32_SyncCell<T> {}

unsafe fn __static_init_ScenarioName_32() -> ScenarioName_32_SyncCell<[c_char; 512]> {
    ScenarioName_32_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static ScenarioName_32: std::sync::OnceLock<ScenarioName_32_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_32_get() -> &'static [c_char; 512] {
    &ScenarioName_32.get_or_init(|| unsafe { __static_init_ScenarioName_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_32_get_mut() -> &'static mut [c_char; 512] {
    let cell = ScenarioName_32.get_or_init(|| unsafe { __static_init_ScenarioName_32() });
    &mut (*(cell as *const ScenarioName_32_SyncCell<[c_char; 512]> as *mut ScenarioName_32_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_33_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_33_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_33_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_33() -> BuildLevel_33_SyncCell<u32> {
    BuildLevel_33_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_33: std::sync::OnceLock<BuildLevel_33_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_33_get() -> &'static u32 {
    &BuildLevel_33.get_or_init(|| unsafe { __static_init_BuildLevel_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_33_get_mut() -> &'static mut u32 {
    let cell = BuildLevel_33.get_or_init(|| unsafe { __static_init_BuildLevel_33() });
    &mut (*(cell as *const BuildLevel_33_SyncCell<u32> as *mut BuildLevel_33_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_34_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_34_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_34_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_34() -> GameToPlay_34_SyncCell<GameEnum> {
    GameToPlay_34_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_34: std::sync::OnceLock<GameToPlay_34_SyncCell<GameEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_34_get() -> &'static GameEnum {
    &GameToPlay_34.get_or_init(|| unsafe { __static_init_GameToPlay_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_34_get_mut() -> &'static mut GameEnum {
    let cell = GameToPlay_34.get_or_init(|| unsafe { __static_init_GameToPlay_34() });
    &mut (*(cell as *const GameToPlay_34_SyncCell<GameEnum> as *mut GameToPlay_34_SyncCell<GameEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMax_35_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMax_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMax_35_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMax_35_SyncCell<T> {}

unsafe fn __static_init_MPlayerMax_35() -> MPlayerMax_35_SyncCell<i32> {
    MPlayerMax_35_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerMax_35: std::sync::OnceLock<MPlayerMax_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_35_get() -> &'static i32 {
    &MPlayerMax_35.get_or_init(|| unsafe { __static_init_MPlayerMax_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_35_get_mut() -> &'static mut i32 {
    let cell = MPlayerMax_35.get_or_init(|| unsafe { __static_init_MPlayerMax_35() });
    &mut (*(cell as *const MPlayerMax_35_SyncCell<i32> as *mut MPlayerMax_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerLocalID_36_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerLocalID_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerLocalID_36_SyncCell<T> {}
unsafe impl<T> Send for MPlayerLocalID_36_SyncCell<T> {}

unsafe fn __static_init_MPlayerLocalID_36() -> MPlayerLocalID_36_SyncCell<u8> {
    MPlayerLocalID_36_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static MPlayerLocalID_36: std::sync::OnceLock<MPlayerLocalID_36_SyncCell<u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_36_get() -> &'static u8 {
    &MPlayerLocalID_36.get_or_init(|| unsafe { __static_init_MPlayerLocalID_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_36_get_mut() -> &'static mut u8 {
    let cell = MPlayerLocalID_36.get_or_init(|| unsafe { __static_init_MPlayerLocalID_36() });
    &mut (*(cell as *const MPlayerLocalID_36_SyncCell<u8> as *mut MPlayerLocalID_36_SyncCell<u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCount_37_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCount_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCount_37_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCount_37_SyncCell<T> {}

unsafe fn __static_init_MPlayerCount_37() -> MPlayerCount_37_SyncCell<i32> {
    MPlayerCount_37_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCount_37: std::sync::OnceLock<MPlayerCount_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_37_get() -> &'static i32 {
    &MPlayerCount_37.get_or_init(|| unsafe { __static_init_MPlayerCount_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_37_get_mut() -> &'static mut i32 {
    let cell = MPlayerCount_37.get_or_init(|| unsafe { __static_init_MPlayerCount_37() });
    &mut (*(cell as *const MPlayerCount_37_SyncCell<i32> as *mut MPlayerCount_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerBases_38_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerBases_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerBases_38_SyncCell<T> {}
unsafe impl<T> Send for MPlayerBases_38_SyncCell<T> {}

unsafe fn __static_init_MPlayerBases_38() -> MPlayerBases_38_SyncCell<i32> {
    MPlayerBases_38_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerBases_38: std::sync::OnceLock<MPlayerBases_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_38_get() -> &'static i32 {
    &MPlayerBases_38.get_or_init(|| unsafe { __static_init_MPlayerBases_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_38_get_mut() -> &'static mut i32 {
    let cell = MPlayerBases_38.get_or_init(|| unsafe { __static_init_MPlayerBases_38() });
    &mut (*(cell as *const MPlayerBases_38_SyncCell<i32> as *mut MPlayerBases_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCredits_39_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCredits_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCredits_39_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCredits_39_SyncCell<T> {}

unsafe fn __static_init_MPlayerCredits_39() -> MPlayerCredits_39_SyncCell<i32> {
    MPlayerCredits_39_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCredits_39: std::sync::OnceLock<MPlayerCredits_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_39_get() -> &'static i32 {
    &MPlayerCredits_39.get_or_init(|| unsafe { __static_init_MPlayerCredits_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_39_get_mut() -> &'static mut i32 {
    let cell = MPlayerCredits_39.get_or_init(|| unsafe { __static_init_MPlayerCredits_39() });
    &mut (*(cell as *const MPlayerCredits_39_SyncCell<i32> as *mut MPlayerCredits_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTiberium_40_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTiberium_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTiberium_40_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTiberium_40_SyncCell<T> {}

unsafe fn __static_init_MPlayerTiberium_40() -> MPlayerTiberium_40_SyncCell<i32> {
    MPlayerTiberium_40_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerTiberium_40: std::sync::OnceLock<MPlayerTiberium_40_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_40_get() -> &'static i32 {
    &MPlayerTiberium_40.get_or_init(|| unsafe { __static_init_MPlayerTiberium_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_40_get_mut() -> &'static mut i32 {
    let cell = MPlayerTiberium_40.get_or_init(|| unsafe { __static_init_MPlayerTiberium_40() });
    &mut (*(cell as *const MPlayerTiberium_40_SyncCell<i32> as *mut MPlayerTiberium_40_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGoodies_41_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGoodies_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGoodies_41_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGoodies_41_SyncCell<T> {}

unsafe fn __static_init_MPlayerGoodies_41() -> MPlayerGoodies_41_SyncCell<i32> {
    MPlayerGoodies_41_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGoodies_41: std::sync::OnceLock<MPlayerGoodies_41_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_41_get() -> &'static i32 {
    &MPlayerGoodies_41.get_or_init(|| unsafe { __static_init_MPlayerGoodies_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_41_get_mut() -> &'static mut i32 {
    let cell = MPlayerGoodies_41.get_or_init(|| unsafe { __static_init_MPlayerGoodies_41() });
    &mut (*(cell as *const MPlayerGoodies_41_SyncCell<i32> as *mut MPlayerGoodies_41_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGhosts_42_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGhosts_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGhosts_42_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGhosts_42_SyncCell<T> {}

unsafe fn __static_init_MPlayerGhosts_42() -> MPlayerGhosts_42_SyncCell<i32> {
    MPlayerGhosts_42_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGhosts_42: std::sync::OnceLock<MPlayerGhosts_42_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_42_get() -> &'static i32 {
    &MPlayerGhosts_42.get_or_init(|| unsafe { __static_init_MPlayerGhosts_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_42_get_mut() -> &'static mut i32 {
    let cell = MPlayerGhosts_42.get_or_init(|| unsafe { __static_init_MPlayerGhosts_42() });
    &mut (*(cell as *const MPlayerGhosts_42_SyncCell<i32> as *mut MPlayerGhosts_42_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerSolo_43_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerSolo_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerSolo_43_SyncCell<T> {}
unsafe impl<T> Send for MPlayerSolo_43_SyncCell<T> {}

unsafe fn __static_init_MPlayerSolo_43() -> MPlayerSolo_43_SyncCell<i32> {
    MPlayerSolo_43_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerSolo_43: std::sync::OnceLock<MPlayerSolo_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_43_get() -> &'static i32 {
    &MPlayerSolo_43.get_or_init(|| unsafe { __static_init_MPlayerSolo_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_43_get_mut() -> &'static mut i32 {
    let cell = MPlayerSolo_43.get_or_init(|| unsafe { __static_init_MPlayerSolo_43() });
    &mut (*(cell as *const MPlayerSolo_43_SyncCell<i32> as *mut MPlayerSolo_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerUnitCount_44_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerUnitCount_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerUnitCount_44_SyncCell<T> {}
unsafe impl<T> Send for MPlayerUnitCount_44_SyncCell<T> {}

unsafe fn __static_init_MPlayerUnitCount_44() -> MPlayerUnitCount_44_SyncCell<i32> {
    MPlayerUnitCount_44_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerUnitCount_44: std::sync::OnceLock<MPlayerUnitCount_44_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_44_get() -> &'static i32 {
    &MPlayerUnitCount_44.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_44_get_mut() -> &'static mut i32 {
    let cell = MPlayerUnitCount_44.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_44() });
    &mut (*(cell as *const MPlayerUnitCount_44_SyncCell<i32> as *mut MPlayerUnitCount_44_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerID_45_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerID_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerID_45_SyncCell<T> {}
unsafe impl<T> Send for MPlayerID_45_SyncCell<T> {}

unsafe fn __static_init_MPlayerID_45() -> MPlayerID_45_SyncCell<[u8; 6]> {
    MPlayerID_45_SyncCell(unsafe {  [0_u8; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerID_45: std::sync::OnceLock<MPlayerID_45_SyncCell<[u8; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_45_get() -> &'static [u8; 6] {
    &MPlayerID_45.get_or_init(|| unsafe { __static_init_MPlayerID_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_45_get_mut() -> &'static mut [u8; 6] {
    let cell = MPlayerID_45.get_or_init(|| unsafe { __static_init_MPlayerID_45() });
    &mut (*(cell as *const MPlayerID_45_SyncCell<[u8; 6]> as *mut MPlayerID_45_SyncCell<[u8; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouses_46_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouses_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouses_46_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouses_46_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouses_46() -> MPlayerHouses_46_SyncCell<[i32; 6]> {
    MPlayerHouses_46_SyncCell(unsafe {  [0_i32; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouses_46: std::sync::OnceLock<MPlayerHouses_46_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_46_get() -> &'static [i32; 6] {
    &MPlayerHouses_46.get_or_init(|| unsafe { __static_init_MPlayerHouses_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_46_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerHouses_46.get_or_init(|| unsafe { __static_init_MPlayerHouses_46() });
    &mut (*(cell as *const MPlayerHouses_46_SyncCell<[i32; 6]> as *mut MPlayerHouses_46_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerNames_47_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerNames_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerNames_47_SyncCell<T> {}
unsafe impl<T> Send for MPlayerNames_47_SyncCell<T> {}

unsafe fn __static_init_MPlayerNames_47() -> MPlayerNames_47_SyncCell<[[c_char; 12]; 6]> {
    MPlayerNames_47_SyncCell(unsafe {  [[(0 as c_char); 12]; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerNames_47: std::sync::OnceLock<MPlayerNames_47_SyncCell<[[c_char; 12]; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_47_get() -> &'static [[c_char; 12]; 6] {
    &MPlayerNames_47.get_or_init(|| unsafe { __static_init_MPlayerNames_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_47_get_mut() -> &'static mut [[c_char; 12]; 6] {
    let cell = MPlayerNames_47.get_or_init(|| unsafe { __static_init_MPlayerNames_47() });
    &mut (*(cell as *const MPlayerNames_47_SyncCell<[[c_char; 12]; 6]> as *mut MPlayerNames_47_SyncCell<[[c_char; 12]; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Seed_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Seed_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Seed_48_SyncCell<T> {}
unsafe impl<T> Send for Seed_48_SyncCell<T> {}

unsafe fn __static_init_Seed_48() -> Seed_48_SyncCell<i32> {
    Seed_48_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Seed_48: std::sync::OnceLock<Seed_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Seed_48_get() -> &'static i32 {
    &Seed_48.get_or_init(|| unsafe { __static_init_Seed_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Seed_48_get_mut() -> &'static mut i32 {
    let cell = Seed_48.get_or_init(|| unsafe { __static_init_Seed_48() });
    &mut (*(cell as *const Seed_48_SyncCell<i32> as *mut Seed_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InMainLoop_49_SyncCell<T>(T);
impl<T> std::ops::Deref for InMainLoop_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InMainLoop_49_SyncCell<T> {}
unsafe impl<T> Send for InMainLoop_49_SyncCell<T> {}

unsafe fn __static_init_InMainLoop_49() -> InMainLoop_49_SyncCell<bool> {
    InMainLoop_49_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static InMainLoop_49: std::sync::OnceLock<InMainLoop_49_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_49_get() -> &'static bool {
    &InMainLoop_49.get_or_init(|| unsafe { __static_init_InMainLoop_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_49_get_mut() -> &'static mut bool {
    let cell = InMainLoop_49.get_or_init(|| unsafe { __static_init_InMainLoop_49() });
    &mut (*(cell as *const InMainLoop_49_SyncCell<bool> as *mut InMainLoop_49_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_50_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_50_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_50_SyncCell<T> {}

unsafe fn __static_init_GamePalette_50() -> GamePalette_50_SyncCell<*mut u8> {
    GamePalette_50_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GamePalette_50: std::sync::OnceLock<GamePalette_50_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_50_get() -> &'static *mut u8 {
    &GamePalette_50.get_or_init(|| unsafe { __static_init_GamePalette_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_50_get_mut() -> &'static mut *mut u8 {
    let cell = GamePalette_50.get_or_init(|| unsafe { __static_init_GamePalette_50() });
    &mut (*(cell as *const GamePalette_50_SyncCell<*mut u8> as *mut GamePalette_50_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackPalette_51_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_51_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_51_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_51() -> BlackPalette_51_SyncCell<*mut u8> {
    BlackPalette_51_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_51: std::sync::OnceLock<BlackPalette_51_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_51_get() -> &'static *mut u8 {
    &BlackPalette_51.get_or_init(|| unsafe { __static_init_BlackPalette_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_51_get_mut() -> &'static mut *mut u8 {
    let cell = BlackPalette_51.get_or_init(|| unsafe { __static_init_BlackPalette_51() });
    &mut (*(cell as *const BlackPalette_51_SyncCell<*mut u8> as *mut BlackPalette_51_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhitePalette_52_SyncCell<T>(T);
impl<T> std::ops::Deref for WhitePalette_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhitePalette_52_SyncCell<T> {}
unsafe impl<T> Send for WhitePalette_52_SyncCell<T> {}

unsafe fn __static_init_WhitePalette_52() -> WhitePalette_52_SyncCell<*mut u8> {
    WhitePalette_52_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WhitePalette_52: std::sync::OnceLock<WhitePalette_52_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_52_get() -> &'static *mut u8 {
    &WhitePalette_52.get_or_init(|| unsafe { __static_init_WhitePalette_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_52_get_mut() -> &'static mut *mut u8 {
    let cell = WhitePalette_52.get_or_init(|| unsafe { __static_init_WhitePalette_52() });
    &mut (*(cell as *const WhitePalette_52_SyncCell<*mut u8> as *mut WhitePalette_52_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_53_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_53_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_53_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_53() -> OriginalPalette_53_SyncCell<*mut u8> {
    OriginalPalette_53_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_53: std::sync::OnceLock<OriginalPalette_53_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_53_get() -> &'static *mut u8 {
    &OriginalPalette_53.get_or_init(|| unsafe { __static_init_OriginalPalette_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_53_get_mut() -> &'static mut *mut u8 {
    let cell = OriginalPalette_53.get_or_init(|| unsafe { __static_init_OriginalPalette_53() });
    &mut (*(cell as *const OriginalPalette_53_SyncCell<*mut u8> as *mut OriginalPalette_53_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_54_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_54_SyncCell<T> {}
unsafe impl<T> Send for WindowList_54_SyncCell<T> {}

unsafe fn __static_init_WindowList_54() -> WindowList_54_SyncCell<[[i32; 8]; 16]> {
    WindowList_54_SyncCell(unsafe {  [[0_i32; 8]; 16] 
    })
}

/// The static, initialised exactly once.
pub static WindowList_54: std::sync::OnceLock<WindowList_54_SyncCell<[[i32; 8]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_54_get() -> &'static [[i32; 8]; 16] {
    &WindowList_54.get_or_init(|| unsafe { __static_init_WindowList_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_54_get_mut() -> &'static mut [[i32; 8]; 16] {
    let cell = WindowList_54.get_or_init(|| unsafe { __static_init_WindowList_54() });
    &mut (*(cell as *const WindowList_54_SyncCell<[[i32; 8]; 16]> as *mut WindowList_54_SyncCell<[[i32; 8]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBuffer_55_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBuffer_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBuffer_55_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBuffer_55_SyncCell<T> {}

unsafe fn __static_init__ShapeBuffer_55() -> _ShapeBuffer_55_SyncCell<*mut c_void> {
    _ShapeBuffer_55_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBuffer_55: std::sync::OnceLock<_ShapeBuffer_55_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_55_get() -> &'static *mut c_void {
    &_ShapeBuffer_55.get_or_init(|| unsafe { __static_init__ShapeBuffer_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_55_get_mut() -> &'static mut *mut c_void {
    let cell = _ShapeBuffer_55.get_or_init(|| unsafe { __static_init__ShapeBuffer_55() });
    &mut (*(cell as *const _ShapeBuffer_55_SyncCell<*mut c_void> as *mut _ShapeBuffer_55_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBufferSize_56_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBufferSize_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBufferSize_56_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBufferSize_56_SyncCell<T> {}

unsafe fn __static_init__ShapeBufferSize_56() -> _ShapeBufferSize_56_SyncCell<u32> {
    _ShapeBufferSize_56_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBufferSize_56: std::sync::OnceLock<_ShapeBufferSize_56_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_56_get() -> &'static u32 {
    &_ShapeBufferSize_56.get_or_init(|| unsafe { __static_init__ShapeBufferSize_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_56_get_mut() -> &'static mut u32 {
    let cell = _ShapeBufferSize_56.get_or_init(|| unsafe { __static_init__ShapeBufferSize_56() });
    &mut (*(cell as *const _ShapeBufferSize_56_SyncCell<u32> as *mut _ShapeBufferSize_56_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuffPtr_57_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuffPtr_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuffPtr_57_SyncCell<T> {}
unsafe impl<T> Send for SeenBuffPtr_57_SyncCell<T> {}

unsafe fn __static_init_SeenBuffPtr_57() -> SeenBuffPtr_57_SyncCell<*mut c_void> {
    SeenBuffPtr_57_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuffPtr_57: std::sync::OnceLock<SeenBuffPtr_57_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffPtr_57_get() -> &'static *mut c_void {
    &SeenBuffPtr_57.get_or_init(|| unsafe { __static_init_SeenBuffPtr_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffPtr_57_get_mut() -> &'static mut *mut c_void {
    let cell = SeenBuffPtr_57.get_or_init(|| unsafe { __static_init_SeenBuffPtr_57() });
    &mut (*(cell as *const SeenBuffPtr_57_SyncCell<*mut c_void> as *mut SeenBuffPtr_57_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_58_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_58_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_58() -> Debug_Unshroud_58_SyncCell<bool> {
    Debug_Unshroud_58_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_58: std::sync::OnceLock<Debug_Unshroud_58_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_58_get() -> &'static bool {
    &Debug_Unshroud_58.get_or_init(|| unsafe { __static_init_Debug_Unshroud_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_58_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_58.get_or_init(|| unsafe { __static_init_Debug_Unshroud_58() });
    &mut (*(cell as *const Debug_Unshroud_58_SyncCell<bool> as *mut Debug_Unshroud_58_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Force_Crash_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Force_Crash_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Force_Crash_59_SyncCell<T> {}
unsafe impl<T> Send for Debug_Force_Crash_59_SyncCell<T> {}

unsafe fn __static_init_Debug_Force_Crash_59() -> Debug_Force_Crash_59_SyncCell<bool> {
    Debug_Force_Crash_59_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Force_Crash_59: std::sync::OnceLock<Debug_Force_Crash_59_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_59_get() -> &'static bool {
    &Debug_Force_Crash_59.get_or_init(|| unsafe { __static_init_Debug_Force_Crash_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_59_get_mut() -> &'static mut bool {
    let cell = Debug_Force_Crash_59.get_or_init(|| unsafe { __static_init_Debug_Force_Crash_59() });
    &mut (*(cell as *const Debug_Force_Crash_59_SyncCell<bool> as *mut Debug_Force_Crash_59_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_60_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_60_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_60() -> Debug_Map_60_SyncCell<bool> {
    Debug_Map_60_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_60: std::sync::OnceLock<Debug_Map_60_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_60_get() -> &'static bool {
    &Debug_Map_60.get_or_init(|| unsafe { __static_init_Debug_Map_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_60_get_mut() -> &'static mut bool {
    let cell = Debug_Map_60.get_or_init(|| unsafe { __static_init_Debug_Map_60() });
    &mut (*(cell as *const Debug_Map_60_SyncCell<bool> as *mut Debug_Map_60_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowVoice_61_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowVoice_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowVoice_61_SyncCell<T> {}
unsafe impl<T> Send for AllowVoice_61_SyncCell<T> {}

unsafe fn __static_init_AllowVoice_61() -> AllowVoice_61_SyncCell<bool> {
    AllowVoice_61_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static AllowVoice_61: std::sync::OnceLock<AllowVoice_61_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_61_get() -> &'static bool {
    &AllowVoice_61.get_or_init(|| unsafe { __static_init_AllowVoice_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_61_get_mut() -> &'static mut bool {
    let cell = AllowVoice_61.get_or_init(|| unsafe { __static_init_AllowVoice_61() });
    &mut (*(cell as *const AllowVoice_61_SyncCell<bool> as *mut AllowVoice_61_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AreThingiesEnabled_62_SyncCell<T>(T);
impl<T> std::ops::Deref for AreThingiesEnabled_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AreThingiesEnabled_62_SyncCell<T> {}
unsafe impl<T> Send for AreThingiesEnabled_62_SyncCell<T> {}

unsafe fn __static_init_AreThingiesEnabled_62() -> AreThingiesEnabled_62_SyncCell<i32> {
    AreThingiesEnabled_62_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static AreThingiesEnabled_62: std::sync::OnceLock<AreThingiesEnabled_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AreThingiesEnabled_62_get() -> &'static i32 {
    &AreThingiesEnabled_62.get_or_init(|| unsafe { __static_init_AreThingiesEnabled_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AreThingiesEnabled_62_get_mut() -> &'static mut i32 {
    let cell = AreThingiesEnabled_62.get_or_init(|| unsafe { __static_init_AreThingiesEnabled_62() });
    &mut (*(cell as *const AreThingiesEnabled_62_SyncCell<i32> as *mut AreThingiesEnabled_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_63_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_63_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_63_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_63() -> IsTheaterShape_63_SyncCell<bool> {
    IsTheaterShape_63_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_63: std::sync::OnceLock<IsTheaterShape_63_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_63_get() -> &'static bool {
    &IsTheaterShape_63.get_or_init(|| unsafe { __static_init_IsTheaterShape_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_63_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_63.get_or_init(|| unsafe { __static_init_IsTheaterShape_63() });
    &mut (*(cell as *const IsTheaterShape_63_SyncCell<bool> as *mut IsTheaterShape_63_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TempleIoned_64_SyncCell<T>(T);
impl<T> std::ops::Deref for TempleIoned_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TempleIoned_64_SyncCell<T> {}
unsafe impl<T> Send for TempleIoned_64_SyncCell<T> {}

unsafe fn __static_init_TempleIoned_64() -> TempleIoned_64_SyncCell<bool> {
    TempleIoned_64_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static TempleIoned_64: std::sync::OnceLock<TempleIoned_64_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TempleIoned_64_get() -> &'static bool {
    &TempleIoned_64.get_or_init(|| unsafe { __static_init_TempleIoned_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TempleIoned_64_get_mut() -> &'static mut bool {
    let cell = TempleIoned_64.get_or_init(|| unsafe { __static_init_TempleIoned_64() });
    &mut (*(cell as *const TempleIoned_64_SyncCell<bool> as *mut TempleIoned_64_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IntroMovie_65_SyncCell<T>(T);
impl<T> std::ops::Deref for IntroMovie_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IntroMovie_65_SyncCell<T> {}
unsafe impl<T> Send for IntroMovie_65_SyncCell<T> {}

unsafe fn __static_init_IntroMovie_65() -> IntroMovie_65_SyncCell<[c_char; 512]> {
    IntroMovie_65_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static IntroMovie_65: std::sync::OnceLock<IntroMovie_65_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IntroMovie_65_get() -> &'static [c_char; 512] {
    &IntroMovie_65.get_or_init(|| unsafe { __static_init_IntroMovie_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IntroMovie_65_get_mut() -> &'static mut [c_char; 512] {
    let cell = IntroMovie_65.get_or_init(|| unsafe { __static_init_IntroMovie_65() });
    &mut (*(cell as *const IntroMovie_65_SyncCell<[c_char; 512]> as *mut IntroMovie_65_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BriefMovie_66_SyncCell<T>(T);
impl<T> std::ops::Deref for BriefMovie_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BriefMovie_66_SyncCell<T> {}
unsafe impl<T> Send for BriefMovie_66_SyncCell<T> {}

unsafe fn __static_init_BriefMovie_66() -> BriefMovie_66_SyncCell<[c_char; 512]> {
    BriefMovie_66_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static BriefMovie_66: std::sync::OnceLock<BriefMovie_66_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BriefMovie_66_get() -> &'static [c_char; 512] {
    &BriefMovie_66.get_or_init(|| unsafe { __static_init_BriefMovie_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BriefMovie_66_get_mut() -> &'static mut [c_char; 512] {
    let cell = BriefMovie_66.get_or_init(|| unsafe { __static_init_BriefMovie_66() });
    &mut (*(cell as *const BriefMovie_66_SyncCell<[c_char; 512]> as *mut BriefMovie_66_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActionMovie_67_SyncCell<T>(T);
impl<T> std::ops::Deref for ActionMovie_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActionMovie_67_SyncCell<T> {}
unsafe impl<T> Send for ActionMovie_67_SyncCell<T> {}

unsafe fn __static_init_ActionMovie_67() -> ActionMovie_67_SyncCell<[c_char; 512]> {
    ActionMovie_67_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static ActionMovie_67: std::sync::OnceLock<ActionMovie_67_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActionMovie_67_get() -> &'static [c_char; 512] {
    &ActionMovie_67.get_or_init(|| unsafe { __static_init_ActionMovie_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActionMovie_67_get_mut() -> &'static mut [c_char; 512] {
    let cell = ActionMovie_67.get_or_init(|| unsafe { __static_init_ActionMovie_67() });
    &mut (*(cell as *const ActionMovie_67_SyncCell<[c_char; 512]> as *mut ActionMovie_67_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie_68_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie_68_SyncCell<T> {}
unsafe impl<T> Send for WinMovie_68_SyncCell<T> {}

unsafe fn __static_init_WinMovie_68() -> WinMovie_68_SyncCell<[c_char; 512]> {
    WinMovie_68_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie_68: std::sync::OnceLock<WinMovie_68_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie_68_get() -> &'static [c_char; 512] {
    &WinMovie_68.get_or_init(|| unsafe { __static_init_WinMovie_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie_68_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie_68.get_or_init(|| unsafe { __static_init_WinMovie_68() });
    &mut (*(cell as *const WinMovie_68_SyncCell<[c_char; 512]> as *mut WinMovie_68_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LoseMovie_69_SyncCell<T>(T);
impl<T> std::ops::Deref for LoseMovie_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LoseMovie_69_SyncCell<T> {}
unsafe impl<T> Send for LoseMovie_69_SyncCell<T> {}

unsafe fn __static_init_LoseMovie_69() -> LoseMovie_69_SyncCell<[c_char; 512]> {
    LoseMovie_69_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static LoseMovie_69: std::sync::OnceLock<LoseMovie_69_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LoseMovie_69_get() -> &'static [c_char; 512] {
    &LoseMovie_69.get_or_init(|| unsafe { __static_init_LoseMovie_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LoseMovie_69_get_mut() -> &'static mut [c_char; 512] {
    let cell = LoseMovie_69.get_or_init(|| unsafe { __static_init_LoseMovie_69() });
    &mut (*(cell as *const LoseMovie_69_SyncCell<[c_char; 512]> as *mut LoseMovie_69_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie2_70_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie2_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie2_70_SyncCell<T> {}
unsafe impl<T> Send for WinMovie2_70_SyncCell<T> {}

unsafe fn __static_init_WinMovie2_70() -> WinMovie2_70_SyncCell<[c_char; 512]> {
    WinMovie2_70_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie2_70: std::sync::OnceLock<WinMovie2_70_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie2_70_get() -> &'static [c_char; 512] {
    &WinMovie2_70.get_or_init(|| unsafe { __static_init_WinMovie2_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie2_70_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie2_70.get_or_init(|| unsafe { __static_init_WinMovie2_70() });
    &mut (*(cell as *const WinMovie2_70_SyncCell<[c_char; 512]> as *mut WinMovie2_70_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie3_71_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie3_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie3_71_SyncCell<T> {}
unsafe impl<T> Send for WinMovie3_71_SyncCell<T> {}

unsafe fn __static_init_WinMovie3_71() -> WinMovie3_71_SyncCell<[c_char; 512]> {
    WinMovie3_71_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie3_71: std::sync::OnceLock<WinMovie3_71_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie3_71_get() -> &'static [c_char; 512] {
    &WinMovie3_71.get_or_init(|| unsafe { __static_init_WinMovie3_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie3_71_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie3_71.get_or_init(|| unsafe { __static_init_WinMovie3_71() });
    &mut (*(cell as *const WinMovie3_71_SyncCell<[c_char; 512]> as *mut WinMovie3_71_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie4_72_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie4_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie4_72_SyncCell<T> {}
unsafe impl<T> Send for WinMovie4_72_SyncCell<T> {}

unsafe fn __static_init_WinMovie4_72() -> WinMovie4_72_SyncCell<[c_char; 512]> {
    WinMovie4_72_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie4_72: std::sync::OnceLock<WinMovie4_72_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie4_72_get() -> &'static [c_char; 512] {
    &WinMovie4_72.get_or_init(|| unsafe { __static_init_WinMovie4_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie4_72_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie4_72.get_or_init(|| unsafe { __static_init_WinMovie4_72() });
    &mut (*(cell as *const WinMovie4_72_SyncCell<[c_char; 512]> as *mut WinMovie4_72_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentPalette_73_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentPalette_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentPalette_73_SyncCell<T> {}
unsafe impl<T> Send for CurrentPalette_73_SyncCell<T> {}

unsafe fn __static_init_CurrentPalette_73() -> CurrentPalette_73_SyncCell<*mut u8> {
    CurrentPalette_73_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static CurrentPalette_73: std::sync::OnceLock<CurrentPalette_73_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_73_get() -> &'static *mut u8 {
    &CurrentPalette_73.get_or_init(|| unsafe { __static_init_CurrentPalette_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_73_get_mut() -> &'static mut *mut u8 {
    let cell = CurrentPalette_73.get_or_init(|| unsafe { __static_init_CurrentPalette_73() });
    &mut (*(cell as *const CurrentPalette_73_SyncCell<*mut u8> as *mut CurrentPalette_73_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TransitTheme_81_SyncCell<T>(T);
impl<T> std::ops::Deref for TransitTheme_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TransitTheme_81_SyncCell<T> {}
unsafe impl<T> Send for TransitTheme_81_SyncCell<T> {}

unsafe fn __static_init_TransitTheme_81() -> TransitTheme_81_SyncCell<ThemeType> {
    TransitTheme_81_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static TransitTheme_81: std::sync::OnceLock<TransitTheme_81_SyncCell<ThemeType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TransitTheme_81_get() -> &'static ThemeType {
    &TransitTheme_81.get_or_init(|| unsafe { __static_init_TransitTheme_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TransitTheme_81_get_mut() -> &'static mut ThemeType {
    let cell = TransitTheme_81.get_or_init(|| unsafe { __static_init_TransitTheme_81() });
    &mut (*(cell as *const TransitTheme_81_SyncCell<ThemeType> as *mut TransitTheme_81_SyncCell<ThemeType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Weapons_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Weapons_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Weapons_86_SyncCell<T> {}
unsafe impl<T> Send for Weapons_86_SyncCell<T> {}

unsafe fn __static_init_Weapons_86() -> Weapons_86_SyncCell<[WeaponTypeClass; 64]> {
    Weapons_86_SyncCell(unsafe {  [<WeaponTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Weapons_86: std::sync::OnceLock<Weapons_86_SyncCell<[WeaponTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Weapons_86_get() -> &'static [WeaponTypeClass; 64] {
    &Weapons_86.get_or_init(|| unsafe { __static_init_Weapons_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Weapons_86_get_mut() -> &'static mut [WeaponTypeClass; 64] {
    let cell = Weapons_86.get_or_init(|| unsafe { __static_init_Weapons_86() });
    &mut (*(cell as *const Weapons_86_SyncCell<[WeaponTypeClass; 64]> as *mut Weapons_86_SyncCell<[WeaponTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_88_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_88_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_88_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_88() -> PlayerPtr_88_SyncCell<*mut HouseClass> {
    PlayerPtr_88_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_88: std::sync::OnceLock<PlayerPtr_88_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_88_get() -> &'static *mut HouseClass {
    &PlayerPtr_88.get_or_init(|| unsafe { __static_init_PlayerPtr_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_88_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_88.get_or_init(|| unsafe { __static_init_PlayerPtr_88() });
    &mut (*(cell as *const PlayerPtr_88_SyncCell<*mut HouseClass> as *mut PlayerPtr_88_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_89_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_89_SyncCell<T> {}
unsafe impl<T> Send for Rule_89_SyncCell<T> {}

unsafe fn __static_init_Rule_89() -> Rule_89_SyncCell<RulesClass> {
    Rule_89_SyncCell(unsafe {  <RulesClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Rule_89: std::sync::OnceLock<Rule_89_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_89_get() -> &'static RulesClass {
    &Rule_89.get_or_init(|| unsafe { __static_init_Rule_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_89_get_mut() -> &'static mut RulesClass {
    let cell = Rule_89.get_or_init(|| unsafe { __static_init_Rule_89() });
    &mut (*(cell as *const Rule_89_SyncCell<RulesClass> as *mut Rule_89_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_90_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_90_SyncCell<T> {}
unsafe impl<T> Send for Special_90_SyncCell<T> {}

unsafe fn __static_init_Special_90() -> Special_90_SyncCell<SpecialClass> {
    Special_90_SyncCell(unsafe {  <SpecialClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Special_90: std::sync::OnceLock<Special_90_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_90_get() -> &'static SpecialClass {
    &Special_90.get_or_init(|| unsafe { __static_init_Special_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_90_get_mut() -> &'static mut SpecialClass {
    let cell = Special_90.get_or_init(|| unsafe { __static_init_Special_90() });
    &mut (*(cell as *const Special_90_SyncCell<SpecialClass> as *mut Special_90_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_91_SyncCell<T> {}
unsafe impl<T> Send for Map_91_SyncCell<T> {}

unsafe fn __static_init_Map_91() -> Map_91_SyncCell<MapClass> {
    Map_91_SyncCell(unsafe {  <MapClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Map_91: std::sync::OnceLock<Map_91_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_91_get() -> &'static MapClass {
    &Map_91.get_or_init(|| unsafe { __static_init_Map_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_91_get_mut() -> &'static mut MapClass {
    let cell = Map_91.get_or_init(|| unsafe { __static_init_Map_91() });
    &mut (*(cell as *const Map_91_SyncCell<MapClass> as *mut Map_91_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_94_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_94_SyncCell<T> {}
unsafe impl<T> Send for Logic_94_SyncCell<T> {}

unsafe fn __static_init_Logic_94() -> Logic_94_SyncCell<LogicClass> {
    Logic_94_SyncCell(unsafe {  <LogicClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Logic_94: std::sync::OnceLock<Logic_94_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_94_get() -> &'static LogicClass {
    &Logic_94.get_or_init(|| unsafe { __static_init_Logic_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_94_get_mut() -> &'static mut LogicClass {
    let cell = Logic_94.get_or_init(|| unsafe { __static_init_Logic_94() });
    &mut (*(cell as *const Logic_94_SyncCell<LogicClass> as *mut Logic_94_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_95_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_95_SyncCell<T> {}
unsafe impl<T> Send for Base_95_SyncCell<T> {}

unsafe fn __static_init_Base_95() -> Base_95_SyncCell<BaseClass> {
    Base_95_SyncCell(unsafe { 
    {
        let mut __v: BaseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_95: std::sync::OnceLock<Base_95_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_95_get() -> &'static BaseClass {
    &Base_95.get_or_init(|| unsafe { __static_init_Base_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_95_get_mut() -> &'static mut BaseClass {
    let cell = Base_95.get_or_init(|| unsafe { __static_init_Base_95() });
    &mut (*(cell as *const Base_95_SyncCell<BaseClass> as *mut Base_95_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_97_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_97_SyncCell<T> {}
unsafe impl<T> Send for OutList_97_SyncCell<T> {}

unsafe fn __static_init_OutList_97() -> OutList_97_SyncCell<QueueClass_EventClass__64_> {
    OutList_97_SyncCell(unsafe { 
        {
            let mut __v: QueueClass_EventClass__64_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OutList_97: std::sync::OnceLock<OutList_97_SyncCell<QueueClass_EventClass__64_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_97_get() -> &'static QueueClass_EventClass__64_ {
    &OutList_97.get_or_init(|| unsafe { __static_init_OutList_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_97_get_mut() -> &'static mut QueueClass_EventClass__64_ {
    let cell = OutList_97.get_or_init(|| unsafe { __static_init_OutList_97() });
    &mut (*(cell as *const OutList_97_SyncCell<QueueClass_EventClass__64_> as *mut OutList_97_SyncCell<QueueClass_EventClass__64_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DoList_98_SyncCell<T>(T);
impl<T> std::ops::Deref for DoList_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DoList_98_SyncCell<T> {}
unsafe impl<T> Send for DoList_98_SyncCell<T> {}

unsafe fn __static_init_DoList_98() -> DoList_98_SyncCell<QueueClass_EventClass__512_> {
    DoList_98_SyncCell(unsafe { 
        {
            let mut __v: QueueClass_EventClass__512_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DoList_98: std::sync::OnceLock<DoList_98_SyncCell<QueueClass_EventClass__512_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DoList_98_get() -> &'static QueueClass_EventClass__512_ {
    &DoList_98.get_or_init(|| unsafe { __static_init_DoList_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DoList_98_get_mut() -> &'static mut QueueClass_EventClass__512_ {
    let cell = DoList_98.get_or_init(|| unsafe { __static_init_DoList_98() });
    &mut (*(cell as *const DoList_98_SyncCell<QueueClass_EventClass__512_> as *mut DoList_98_SyncCell<QueueClass_EventClass__512_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_99_SyncCell<T> {}
unsafe impl<T> Send for Units_99_SyncCell<T> {}

unsafe fn __static_init_Units_99() -> Units_99_SyncCell<TFixedIHeapClass_UnitClass_> {
    Units_99_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_UnitClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Units_99: std::sync::OnceLock<Units_99_SyncCell<TFixedIHeapClass_UnitClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_99_get() -> &'static TFixedIHeapClass_UnitClass_ {
    &Units_99.get_or_init(|| unsafe { __static_init_Units_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_99_get_mut() -> &'static mut TFixedIHeapClass_UnitClass_ {
    let cell = Units_99.get_or_init(|| unsafe { __static_init_Units_99() });
    &mut (*(cell as *const Units_99_SyncCell<TFixedIHeapClass_UnitClass_> as *mut Units_99_SyncCell<TFixedIHeapClass_UnitClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_100_SyncCell<T> {}
unsafe impl<T> Send for Factories_100_SyncCell<T> {}

unsafe fn __static_init_Factories_100() -> Factories_100_SyncCell<TFixedIHeapClass_FactoryClass_> {
    Factories_100_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_FactoryClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Factories_100: std::sync::OnceLock<Factories_100_SyncCell<TFixedIHeapClass_FactoryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_100_get() -> &'static TFixedIHeapClass_FactoryClass_ {
    &Factories_100.get_or_init(|| unsafe { __static_init_Factories_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_100_get_mut() -> &'static mut TFixedIHeapClass_FactoryClass_ {
    let cell = Factories_100.get_or_init(|| unsafe { __static_init_Factories_100() });
    &mut (*(cell as *const Factories_100_SyncCell<TFixedIHeapClass_FactoryClass_> as *mut Factories_100_SyncCell<TFixedIHeapClass_FactoryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_101_SyncCell<T> {}
unsafe impl<T> Send for Infantry_101_SyncCell<T> {}

unsafe fn __static_init_Infantry_101() -> Infantry_101_SyncCell<TFixedIHeapClass_InfantryClass_> {
    Infantry_101_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_InfantryClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Infantry_101: std::sync::OnceLock<Infantry_101_SyncCell<TFixedIHeapClass_InfantryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_101_get() -> &'static TFixedIHeapClass_InfantryClass_ {
    &Infantry_101.get_or_init(|| unsafe { __static_init_Infantry_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_101_get_mut() -> &'static mut TFixedIHeapClass_InfantryClass_ {
    let cell = Infantry_101.get_or_init(|| unsafe { __static_init_Infantry_101() });
    &mut (*(cell as *const Infantry_101_SyncCell<TFixedIHeapClass_InfantryClass_> as *mut Infantry_101_SyncCell<TFixedIHeapClass_InfantryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_102_SyncCell<T> {}
unsafe impl<T> Send for Buildings_102_SyncCell<T> {}

unsafe fn __static_init_Buildings_102() -> Buildings_102_SyncCell<TFixedIHeapClass_BuildingClass_> {
    Buildings_102_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BuildingClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_102: std::sync::OnceLock<Buildings_102_SyncCell<TFixedIHeapClass_BuildingClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_102_get() -> &'static TFixedIHeapClass_BuildingClass_ {
    &Buildings_102.get_or_init(|| unsafe { __static_init_Buildings_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_102_get_mut() -> &'static mut TFixedIHeapClass_BuildingClass_ {
    let cell = Buildings_102.get_or_init(|| unsafe { __static_init_Buildings_102() });
    &mut (*(cell as *const Buildings_102_SyncCell<TFixedIHeapClass_BuildingClass_> as *mut Buildings_102_SyncCell<TFixedIHeapClass_BuildingClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_103_SyncCell<T> {}
unsafe impl<T> Send for Anims_103_SyncCell<T> {}

unsafe fn __static_init_Anims_103() -> Anims_103_SyncCell<TFixedIHeapClass_AnimClass_> {
    Anims_103_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AnimClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Anims_103: std::sync::OnceLock<Anims_103_SyncCell<TFixedIHeapClass_AnimClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_103_get() -> &'static TFixedIHeapClass_AnimClass_ {
    &Anims_103.get_or_init(|| unsafe { __static_init_Anims_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_103_get_mut() -> &'static mut TFixedIHeapClass_AnimClass_ {
    let cell = Anims_103.get_or_init(|| unsafe { __static_init_Anims_103() });
    &mut (*(cell as *const Anims_103_SyncCell<TFixedIHeapClass_AnimClass_> as *mut Anims_103_SyncCell<TFixedIHeapClass_AnimClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_104_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_104_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_104_SyncCell<T> {}

unsafe fn __static_init_Aircraft_104() -> Aircraft_104_SyncCell<TFixedIHeapClass_AircraftClass_> {
    Aircraft_104_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AircraftClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Aircraft_104: std::sync::OnceLock<Aircraft_104_SyncCell<TFixedIHeapClass_AircraftClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_104_get() -> &'static TFixedIHeapClass_AircraftClass_ {
    &Aircraft_104.get_or_init(|| unsafe { __static_init_Aircraft_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_104_get_mut() -> &'static mut TFixedIHeapClass_AircraftClass_ {
    let cell = Aircraft_104.get_or_init(|| unsafe { __static_init_Aircraft_104() });
    &mut (*(cell as *const Aircraft_104_SyncCell<TFixedIHeapClass_AircraftClass_> as *mut Aircraft_104_SyncCell<TFixedIHeapClass_AircraftClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_105_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_105_SyncCell<T> {}
unsafe impl<T> Send for Houses_105_SyncCell<T> {}

unsafe fn __static_init_Houses_105() -> Houses_105_SyncCell<TFixedIHeapClass_HouseClass_> {
    Houses_105_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_HouseClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Houses_105: std::sync::OnceLock<Houses_105_SyncCell<TFixedIHeapClass_HouseClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_105_get() -> &'static TFixedIHeapClass_HouseClass_ {
    &Houses_105.get_or_init(|| unsafe { __static_init_Houses_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_105_get_mut() -> &'static mut TFixedIHeapClass_HouseClass_ {
    let cell = Houses_105.get_or_init(|| unsafe { __static_init_Houses_105() });
    &mut (*(cell as *const Houses_105_SyncCell<TFixedIHeapClass_HouseClass_> as *mut Houses_105_SyncCell<TFixedIHeapClass_HouseClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_106_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_106_SyncCell<T> {}
unsafe impl<T> Send for Bullets_106_SyncCell<T> {}

unsafe fn __static_init_Bullets_106() -> Bullets_106_SyncCell<TFixedIHeapClass_BulletClass_> {
    Bullets_106_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BulletClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bullets_106: std::sync::OnceLock<Bullets_106_SyncCell<TFixedIHeapClass_BulletClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_106_get() -> &'static TFixedIHeapClass_BulletClass_ {
    &Bullets_106.get_or_init(|| unsafe { __static_init_Bullets_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_106_get_mut() -> &'static mut TFixedIHeapClass_BulletClass_ {
    let cell = Bullets_106.get_or_init(|| unsafe { __static_init_Bullets_106() });
    &mut (*(cell as *const Bullets_106_SyncCell<TFixedIHeapClass_BulletClass_> as *mut Bullets_106_SyncCell<TFixedIHeapClass_BulletClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Smudges_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Smudges_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Smudges_107_SyncCell<T> {}
unsafe impl<T> Send for Smudges_107_SyncCell<T> {}

unsafe fn __static_init_Smudges_107() -> Smudges_107_SyncCell<TFixedIHeapClass_SmudgeClass_> {
    Smudges_107_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_SmudgeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Smudges_107: std::sync::OnceLock<Smudges_107_SyncCell<TFixedIHeapClass_SmudgeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Smudges_107_get() -> &'static TFixedIHeapClass_SmudgeClass_ {
    &Smudges_107.get_or_init(|| unsafe { __static_init_Smudges_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Smudges_107_get_mut() -> &'static mut TFixedIHeapClass_SmudgeClass_ {
    let cell = Smudges_107.get_or_init(|| unsafe { __static_init_Smudges_107() });
    &mut (*(cell as *const Smudges_107_SyncCell<TFixedIHeapClass_SmudgeClass_> as *mut Smudges_107_SyncCell<TFixedIHeapClass_SmudgeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Terrains_108_SyncCell<T>(T);
impl<T> std::ops::Deref for Terrains_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Terrains_108_SyncCell<T> {}
unsafe impl<T> Send for Terrains_108_SyncCell<T> {}

unsafe fn __static_init_Terrains_108() -> Terrains_108_SyncCell<TFixedIHeapClass_TerrainClass_> {
    Terrains_108_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TerrainClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Terrains_108: std::sync::OnceLock<Terrains_108_SyncCell<TFixedIHeapClass_TerrainClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Terrains_108_get() -> &'static TFixedIHeapClass_TerrainClass_ {
    &Terrains_108.get_or_init(|| unsafe { __static_init_Terrains_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Terrains_108_get_mut() -> &'static mut TFixedIHeapClass_TerrainClass_ {
    let cell = Terrains_108.get_or_init(|| unsafe { __static_init_Terrains_108() });
    &mut (*(cell as *const Terrains_108_SyncCell<TFixedIHeapClass_TerrainClass_> as *mut Terrains_108_SyncCell<TFixedIHeapClass_TerrainClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_109_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_109_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_109_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_109() -> CurrentObject_109_SyncCell<SelectedObjectsType> {
    CurrentObject_109_SyncCell(unsafe {  <SelectedObjectsType>::default() 
    })
}

/// The static, initialised exactly once.
pub static CurrentObject_109: std::sync::OnceLock<CurrentObject_109_SyncCell<SelectedObjectsType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_109_get() -> &'static SelectedObjectsType {
    &CurrentObject_109.get_or_init(|| unsafe { __static_init_CurrentObject_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_109_get_mut() -> &'static mut SelectedObjectsType {
    let cell = CurrentObject_109.get_or_init(|| unsafe { __static_init_CurrentObject_109() });
    &mut (*(cell as *const CurrentObject_109_SyncCell<SelectedObjectsType> as *mut CurrentObject_109_SyncCell<SelectedObjectsType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_110_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_110_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_110_SyncCell<T> {}

unsafe fn __static_init__Kbd_110() -> _Kbd_110_SyncCell<*mut WWKeyboardClass> {
    _Kbd_110_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static _Kbd_110: std::sync::OnceLock<_Kbd_110_SyncCell<*mut WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_110_get() -> &'static *mut WWKeyboardClass {
    &_Kbd_110.get_or_init(|| unsafe { __static_init__Kbd_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_110_get_mut() -> &'static mut *mut WWKeyboardClass {
    let cell = _Kbd_110.get_or_init(|| unsafe { __static_init__Kbd_110() });
    &mut (*(cell as *const _Kbd_110_SyncCell<*mut WWKeyboardClass> as *mut _Kbd_110_SyncCell<*mut WWKeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_111_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_111_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_111_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_111() -> VisiblePage_111_SyncCell<GraphicBufferClass> {
    VisiblePage_111_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_111: std::sync::OnceLock<VisiblePage_111_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_111_get() -> &'static GraphicBufferClass {
    &VisiblePage_111.get_or_init(|| unsafe { __static_init_VisiblePage_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_111_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_111.get_or_init(|| unsafe { __static_init_VisiblePage_111() });
    &mut (*(cell as *const VisiblePage_111_SyncCell<GraphicBufferClass> as *mut VisiblePage_111_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_112_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_112_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_112_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_112() -> HiddenPage_112_SyncCell<GraphicBufferClass> {
    HiddenPage_112_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_112: std::sync::OnceLock<HiddenPage_112_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_112_get() -> &'static GraphicBufferClass {
    &HiddenPage_112.get_or_init(|| unsafe { __static_init_HiddenPage_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_112_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_112.get_or_init(|| unsafe { __static_init_HiddenPage_112() });
    &mut (*(cell as *const HiddenPage_112_SyncCell<GraphicBufferClass> as *mut HiddenPage_112_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_113_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_113_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_113_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_113() -> SeenBuff_113_SyncCell<GraphicViewPortClass> {
    SeenBuff_113_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_113: std::sync::OnceLock<SeenBuff_113_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_113_get() -> &'static GraphicViewPortClass {
    &SeenBuff_113.get_or_init(|| unsafe { __static_init_SeenBuff_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_113_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_113.get_or_init(|| unsafe { __static_init_SeenBuff_113() });
    &mut (*(cell as *const SeenBuff_113_SyncCell<GraphicViewPortClass> as *mut SeenBuff_113_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_114_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_114_SyncCell<T> {}
unsafe impl<T> Send for HidPage_114_SyncCell<T> {}

unsafe fn __static_init_HidPage_114() -> HidPage_114_SyncCell<GraphicViewPortClass> {
    HidPage_114_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_114: std::sync::OnceLock<HidPage_114_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_114_get() -> &'static GraphicViewPortClass {
    &HidPage_114.get_or_init(|| unsafe { __static_init_HidPage_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_114_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = HidPage_114.get_or_init(|| unsafe { __static_init_HidPage_114() });
    &mut (*(cell as *const HidPage_114_SyncCell<GraphicViewPortClass> as *mut HidPage_114_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Houses_161_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Houses_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Houses_161_SyncCell<T> {}
unsafe impl<T> Send for Stub_Houses_161_SyncCell<T> {}

unsafe fn __static_init_Stub_Houses_161() -> Stub_Houses_161_SyncCell<[HouseClass; 10]> {
    Stub_Houses_161_SyncCell(unsafe {  [<HouseClass>::default(); 10] 
    })
}

/// The static, initialised exactly once.
pub static Stub_Houses_161: std::sync::OnceLock<Stub_Houses_161_SyncCell<[HouseClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Houses_161_get() -> &'static [HouseClass; 10] {
    &Stub_Houses_161.get_or_init(|| unsafe { __static_init_Stub_Houses_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Houses_161_get_mut() -> &'static mut [HouseClass; 10] {
    let cell = Stub_Houses_161.get_or_init(|| unsafe { __static_init_Stub_Houses_161() });
    &mut (*(cell as *const Stub_Houses_161_SyncCell<[HouseClass; 10]> as *mut Stub_Houses_161_SyncCell<[HouseClass; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_HouseTypes_162_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_HouseTypes_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_HouseTypes_162_SyncCell<T> {}
unsafe impl<T> Send for Stub_HouseTypes_162_SyncCell<T> {}

unsafe fn __static_init_Stub_HouseTypes_162() -> Stub_HouseTypes_162_SyncCell<[HouseTypeClass; 10]> {
    Stub_HouseTypes_162_SyncCell(unsafe {  [<HouseTypeClass>::default(); 10] 
    })
}

/// The static, initialised exactly once.
pub static Stub_HouseTypes_162: std::sync::OnceLock<Stub_HouseTypes_162_SyncCell<[HouseTypeClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_HouseTypes_162_get() -> &'static [HouseTypeClass; 10] {
    &Stub_HouseTypes_162.get_or_init(|| unsafe { __static_init_Stub_HouseTypes_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_HouseTypes_162_get_mut() -> &'static mut [HouseTypeClass; 10] {
    let cell = Stub_HouseTypes_162.get_or_init(|| unsafe { __static_init_Stub_HouseTypes_162() });
    &mut (*(cell as *const Stub_HouseTypes_162_SyncCell<[HouseTypeClass; 10]> as *mut Stub_HouseTypes_162_SyncCell<[HouseTypeClass; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BuildingTypes_163_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BuildingTypes_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BuildingTypes_163_SyncCell<T> {}
unsafe impl<T> Send for Stub_BuildingTypes_163_SyncCell<T> {}

unsafe fn __static_init_Stub_BuildingTypes_163() -> Stub_BuildingTypes_163_SyncCell<[BuildingTypeClass; 64]> {
    Stub_BuildingTypes_163_SyncCell(unsafe {  [<BuildingTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_BuildingTypes_163: std::sync::OnceLock<Stub_BuildingTypes_163_SyncCell<[BuildingTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BuildingTypes_163_get() -> &'static [BuildingTypeClass; 64] {
    &Stub_BuildingTypes_163.get_or_init(|| unsafe { __static_init_Stub_BuildingTypes_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BuildingTypes_163_get_mut() -> &'static mut [BuildingTypeClass; 64] {
    let cell = Stub_BuildingTypes_163.get_or_init(|| unsafe { __static_init_Stub_BuildingTypes_163() });
    &mut (*(cell as *const Stub_BuildingTypes_163_SyncCell<[BuildingTypeClass; 64]> as *mut Stub_BuildingTypes_163_SyncCell<[BuildingTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_UnitTypes_164_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_UnitTypes_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_UnitTypes_164_SyncCell<T> {}
unsafe impl<T> Send for Stub_UnitTypes_164_SyncCell<T> {}

unsafe fn __static_init_Stub_UnitTypes_164() -> Stub_UnitTypes_164_SyncCell<[UnitTypeClass; 64]> {
    Stub_UnitTypes_164_SyncCell(unsafe {  [<UnitTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_UnitTypes_164: std::sync::OnceLock<Stub_UnitTypes_164_SyncCell<[UnitTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnitTypes_164_get() -> &'static [UnitTypeClass; 64] {
    &Stub_UnitTypes_164.get_or_init(|| unsafe { __static_init_Stub_UnitTypes_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnitTypes_164_get_mut() -> &'static mut [UnitTypeClass; 64] {
    let cell = Stub_UnitTypes_164.get_or_init(|| unsafe { __static_init_Stub_UnitTypes_164() });
    &mut (*(cell as *const Stub_UnitTypes_164_SyncCell<[UnitTypeClass; 64]> as *mut Stub_UnitTypes_164_SyncCell<[UnitTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_InfantryTypes_165_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_InfantryTypes_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_InfantryTypes_165_SyncCell<T> {}
unsafe impl<T> Send for Stub_InfantryTypes_165_SyncCell<T> {}

unsafe fn __static_init_Stub_InfantryTypes_165() -> Stub_InfantryTypes_165_SyncCell<[InfantryTypeClass; 64]> {
    Stub_InfantryTypes_165_SyncCell(unsafe {  [<InfantryTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_InfantryTypes_165: std::sync::OnceLock<Stub_InfantryTypes_165_SyncCell<[InfantryTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_InfantryTypes_165_get() -> &'static [InfantryTypeClass; 64] {
    &Stub_InfantryTypes_165.get_or_init(|| unsafe { __static_init_Stub_InfantryTypes_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_InfantryTypes_165_get_mut() -> &'static mut [InfantryTypeClass; 64] {
    let cell = Stub_InfantryTypes_165.get_or_init(|| unsafe { __static_init_Stub_InfantryTypes_165() });
    &mut (*(cell as *const Stub_InfantryTypes_165_SyncCell<[InfantryTypeClass; 64]> as *mut Stub_InfantryTypes_165_SyncCell<[InfantryTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_AircraftTypes_166_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_AircraftTypes_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_AircraftTypes_166_SyncCell<T> {}
unsafe impl<T> Send for Stub_AircraftTypes_166_SyncCell<T> {}

unsafe fn __static_init_Stub_AircraftTypes_166() -> Stub_AircraftTypes_166_SyncCell<[AircraftTypeClass; 64]> {
    Stub_AircraftTypes_166_SyncCell(unsafe {  [<AircraftTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_AircraftTypes_166: std::sync::OnceLock<Stub_AircraftTypes_166_SyncCell<[AircraftTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_AircraftTypes_166_get() -> &'static [AircraftTypeClass; 64] {
    &Stub_AircraftTypes_166.get_or_init(|| unsafe { __static_init_Stub_AircraftTypes_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_AircraftTypes_166_get_mut() -> &'static mut [AircraftTypeClass; 64] {
    let cell = Stub_AircraftTypes_166.get_or_init(|| unsafe { __static_init_Stub_AircraftTypes_166() });
    &mut (*(cell as *const Stub_AircraftTypes_166_SyncCell<[AircraftTypeClass; 64]> as *mut Stub_AircraftTypes_166_SyncCell<[AircraftTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BulletTypes_167_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BulletTypes_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BulletTypes_167_SyncCell<T> {}
unsafe impl<T> Send for Stub_BulletTypes_167_SyncCell<T> {}

unsafe fn __static_init_Stub_BulletTypes_167() -> Stub_BulletTypes_167_SyncCell<[BulletTypeClass; 64]> {
    Stub_BulletTypes_167_SyncCell(unsafe {  [<BulletTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_BulletTypes_167: std::sync::OnceLock<Stub_BulletTypes_167_SyncCell<[BulletTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BulletTypes_167_get() -> &'static [BulletTypeClass; 64] {
    &Stub_BulletTypes_167.get_or_init(|| unsafe { __static_init_Stub_BulletTypes_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BulletTypes_167_get_mut() -> &'static mut [BulletTypeClass; 64] {
    let cell = Stub_BulletTypes_167.get_or_init(|| unsafe { __static_init_Stub_BulletTypes_167() });
    &mut (*(cell as *const Stub_BulletTypes_167_SyncCell<[BulletTypeClass; 64]> as *mut Stub_BulletTypes_167_SyncCell<[BulletTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_OverlayTypes_168_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_OverlayTypes_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_OverlayTypes_168_SyncCell<T> {}
unsafe impl<T> Send for Stub_OverlayTypes_168_SyncCell<T> {}

unsafe fn __static_init_Stub_OverlayTypes_168() -> Stub_OverlayTypes_168_SyncCell<[OverlayTypeClass; 64]> {
    Stub_OverlayTypes_168_SyncCell(unsafe {  [<OverlayTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_OverlayTypes_168: std::sync::OnceLock<Stub_OverlayTypes_168_SyncCell<[OverlayTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_OverlayTypes_168_get() -> &'static [OverlayTypeClass; 64] {
    &Stub_OverlayTypes_168.get_or_init(|| unsafe { __static_init_Stub_OverlayTypes_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_OverlayTypes_168_get_mut() -> &'static mut [OverlayTypeClass; 64] {
    let cell = Stub_OverlayTypes_168.get_or_init(|| unsafe { __static_init_Stub_OverlayTypes_168() });
    &mut (*(cell as *const Stub_OverlayTypes_168_SyncCell<[OverlayTypeClass; 64]> as *mut Stub_OverlayTypes_168_SyncCell<[OverlayTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Smudges_169_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Smudges_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Smudges_169_SyncCell<T> {}
unsafe impl<T> Send for Stub_Smudges_169_SyncCell<T> {}

unsafe fn __static_init_Stub_Smudges_169() -> Stub_Smudges_169_SyncCell<[SmudgeTypeClass; 64]> {
    Stub_Smudges_169_SyncCell(unsafe {  [<SmudgeTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_Smudges_169: std::sync::OnceLock<Stub_Smudges_169_SyncCell<[SmudgeTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Smudges_169_get() -> &'static [SmudgeTypeClass; 64] {
    &Stub_Smudges_169.get_or_init(|| unsafe { __static_init_Stub_Smudges_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Smudges_169_get_mut() -> &'static mut [SmudgeTypeClass; 64] {
    let cell = Stub_Smudges_169.get_or_init(|| unsafe { __static_init_Stub_Smudges_169() });
    &mut (*(cell as *const Stub_Smudges_169_SyncCell<[SmudgeTypeClass; 64]> as *mut Stub_Smudges_169_SyncCell<[SmudgeTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ObjectType_170_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ObjectType_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ObjectType_170_SyncCell<T> {}
unsafe impl<T> Send for Stub_ObjectType_170_SyncCell<T> {}

unsafe fn __static_init_Stub_ObjectType_170() -> Stub_ObjectType_170_SyncCell<ObjectTypeClass> {
    Stub_ObjectType_170_SyncCell(unsafe { 
        {
            let mut __static = {
                let mut __v: ObjectTypeClass = std::mem::zeroed();
                
                __v
            };
            __static
        }
    
    })
}

/// The static, initialised exactly once.
pub static Stub_ObjectType_170: std::sync::OnceLock<Stub_ObjectType_170_SyncCell<ObjectTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ObjectType_170_get() -> &'static ObjectTypeClass {
    &Stub_ObjectType_170.get_or_init(|| unsafe { __static_init_Stub_ObjectType_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ObjectType_170_get_mut() -> &'static mut ObjectTypeClass {
    let cell = Stub_ObjectType_170.get_or_init(|| unsafe { __static_init_Stub_ObjectType_170() });
    &mut (*(cell as *const Stub_ObjectType_170_SyncCell<ObjectTypeClass> as *mut Stub_ObjectType_170_SyncCell<ObjectTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TechnoType_171_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TechnoType_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TechnoType_171_SyncCell<T> {}
unsafe impl<T> Send for Stub_TechnoType_171_SyncCell<T> {}

unsafe fn __static_init_Stub_TechnoType_171() -> Stub_TechnoType_171_SyncCell<TechnoTypeClass> {
    Stub_TechnoType_171_SyncCell(unsafe {  <TechnoTypeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Stub_TechnoType_171: std::sync::OnceLock<Stub_TechnoType_171_SyncCell<TechnoTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TechnoType_171_get() -> &'static TechnoTypeClass {
    &Stub_TechnoType_171.get_or_init(|| unsafe { __static_init_Stub_TechnoType_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TechnoType_171_get_mut() -> &'static mut TechnoTypeClass {
    let cell = Stub_TechnoType_171.get_or_init(|| unsafe { __static_init_Stub_TechnoType_171() });
    &mut (*(cell as *const Stub_TechnoType_171_SyncCell<TechnoTypeClass> as *mut Stub_TechnoType_171_SyncCell<TechnoTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Cells_172_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Cells_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Cells_172_SyncCell<T> {}
unsafe impl<T> Send for Stub_Cells_172_SyncCell<T> {}

unsafe fn __static_init_Stub_Cells_172() -> Stub_Cells_172_SyncCell<[CellClass; 4096]> {
    Stub_Cells_172_SyncCell(unsafe {  [<CellClass>::default(); 4096] 
    })
}

/// The static, initialised exactly once.
pub static Stub_Cells_172: std::sync::OnceLock<Stub_Cells_172_SyncCell<[CellClass; 4096]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Cells_172_get() -> &'static [CellClass; 4096] {
    &Stub_Cells_172.get_or_init(|| unsafe { __static_init_Stub_Cells_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Cells_172_get_mut() -> &'static mut [CellClass; 4096] {
    let cell = Stub_Cells_172.get_or_init(|| unsafe { __static_init_Stub_Cells_172() });
    &mut (*(cell as *const Stub_Cells_172_SyncCell<[CellClass; 4096]> as *mut Stub_Cells_172_SyncCell<[CellClass; 4096]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Objects_173_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Objects_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Objects_173_SyncCell<T> {}
unsafe impl<T> Send for Stub_Objects_173_SyncCell<T> {}

unsafe fn __static_init_Stub_Objects_173() -> Stub_Objects_173_SyncCell<[ObjectClass; 64]> {
    Stub_Objects_173_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: ObjectClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Stub_Objects_173: std::sync::OnceLock<Stub_Objects_173_SyncCell<[ObjectClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Objects_173_get() -> &'static [ObjectClass; 64] {
    &Stub_Objects_173.get_or_init(|| unsafe { __static_init_Stub_Objects_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Objects_173_get_mut() -> &'static mut [ObjectClass; 64] {
    let cell = Stub_Objects_173.get_or_init(|| unsafe { __static_init_Stub_Objects_173() });
    &mut (*(cell as *const Stub_Objects_173_SyncCell<[ObjectClass; 64]> as *mut Stub_Objects_173_SyncCell<[ObjectClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Technos_174_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Technos_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Technos_174_SyncCell<T> {}
unsafe impl<T> Send for Stub_Technos_174_SyncCell<T> {}

unsafe fn __static_init_Stub_Technos_174() -> Stub_Technos_174_SyncCell<[TechnoClass; 64]> {
    Stub_Technos_174_SyncCell(unsafe {  [<TechnoClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_Technos_174: std::sync::OnceLock<Stub_Technos_174_SyncCell<[TechnoClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Technos_174_get() -> &'static [TechnoClass; 64] {
    &Stub_Technos_174.get_or_init(|| unsafe { __static_init_Stub_Technos_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Technos_174_get_mut() -> &'static mut [TechnoClass; 64] {
    let cell = Stub_Technos_174.get_or_init(|| unsafe { __static_init_Stub_Technos_174() });
    &mut (*(cell as *const Stub_Technos_174_SyncCell<[TechnoClass; 64]> as *mut Stub_Technos_174_SyncCell<[TechnoClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Buildings_175_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Buildings_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Buildings_175_SyncCell<T> {}
unsafe impl<T> Send for Stub_Buildings_175_SyncCell<T> {}

unsafe fn __static_init_Stub_Buildings_175() -> Stub_Buildings_175_SyncCell<[BuildingClass; 64]> {
    Stub_Buildings_175_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: BuildingClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Stub_Buildings_175: std::sync::OnceLock<Stub_Buildings_175_SyncCell<[BuildingClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Buildings_175_get() -> &'static [BuildingClass; 64] {
    &Stub_Buildings_175.get_or_init(|| unsafe { __static_init_Stub_Buildings_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Buildings_175_get_mut() -> &'static mut [BuildingClass; 64] {
    let cell = Stub_Buildings_175.get_or_init(|| unsafe { __static_init_Stub_Buildings_175() });
    &mut (*(cell as *const Stub_Buildings_175_SyncCell<[BuildingClass; 64]> as *mut Stub_Buildings_175_SyncCell<[BuildingClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Weapons_176_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Weapons_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Weapons_176_SyncCell<T> {}
unsafe impl<T> Send for Stub_Weapons_176_SyncCell<T> {}

unsafe fn __static_init_Stub_Weapons_176() -> Stub_Weapons_176_SyncCell<[WeaponTypeClass; 64]> {
    Stub_Weapons_176_SyncCell(unsafe {  [<WeaponTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_Weapons_176: std::sync::OnceLock<Stub_Weapons_176_SyncCell<[WeaponTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Weapons_176_get() -> &'static [WeaponTypeClass; 64] {
    &Stub_Weapons_176.get_or_init(|| unsafe { __static_init_Stub_Weapons_176() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Weapons_176_get_mut() -> &'static mut [WeaponTypeClass; 64] {
    let cell = Stub_Weapons_176.get_or_init(|| unsafe { __static_init_Stub_Weapons_176() });
    &mut (*(cell as *const Stub_Weapons_176_SyncCell<[WeaponTypeClass; 64]> as *mut Stub_Weapons_176_SyncCell<[WeaponTypeClass; 64]>)).0
}
pub unsafe fn SafeArrayCreate_177(
    mut vt: u16,
    mut dims: u32,
    mut bounds: *mut tagSAFEARRAYBOUND,
) -> *mut tagSAFEARRAY {
    let mut arr: *mut tagSAFEARRAY =
        ((crate::cnc_dllinterface_td_malloc(::std::mem::size_of::<tagSAFEARRAY>())) as *mut tagSAFEARRAY);
    let mut elems: u32 = if (((dims) > (0_u32)) && (!(bounds).is_null())) {
        (*bounds.offset((0) as isize)).cElements
    } else {
        0_u32
    };
    let mut es: u32 = (if ((vt as i32) == (3)) {
        ::std::mem::size_of::<i32>()
    } else {
        1_usize
    } as u32);
    (*arr).vt = vt;
    (*arr).dims = dims;
    (*arr).cElements = elems;
    (*arr).data = crate::cnc_dllinterface_td_calloc(
        (if (elems != 0) { elems } else { 1_u32 } as usize),
        (es as usize),
    );
    (*Stub_SafeArrayCreateCount_136_get_mut()).postfix_inc();
    (*Stub_SafeArrayLastVT_137_get_mut()) = (vt as i32);
    (*Stub_SafeArrayLastElements_138_get_mut()) = elems;
    return arr;
}
pub unsafe fn SafeArrayAccessData_178(
    mut psa: *mut tagSAFEARRAY,
    mut ppvData: *mut *mut c_void,
) -> i32 {
    (*Stub_SafeArrayAccessCount_139_get_mut()).postfix_inc();
    if ((*Stub_SafeArrayFailAccess_141_get_mut()) != 0) {
        return -1_i32;
    }
    (*ppvData) = (*psa).data;
    return 0;
}
pub unsafe fn SafeArrayUnaccessData_179(mut psa: *mut tagSAFEARRAY) -> i32 {
    (*Stub_SafeArrayUnaccessCount_140_get_mut()).postfix_inc();
    return 0;
}
pub unsafe fn Coord_Cell_180(mut coord: u32) -> i16 {
    return 0_i16;
}
pub unsafe fn stricmp_181(mut a: *const c_char, mut b: *const c_char) -> i32 {
    let mut r: i32 = 0;
    'loop_: while ((*a.offset((r) as isize)) != 0) && ((*b.offset((r) as isize)) != 0) {
        let mut ca: c_char = (*a.offset((r) as isize));
        let mut cb: c_char = (*b.offset((r) as isize));
        if ((ca as i32) >= (('A' as c_char) as i32))
            && ((ca as i32) <= (('Z' as c_char) as i32))
        {
            ca = ((ca as i32) + 32) as c_char;
        }
        if ((cb as i32) >= (('A' as c_char) as i32))
            && ((cb as i32) <= (('Z' as c_char) as i32))
        {
            cb = ((cb as i32) + 32) as c_char;
        }
        if ((ca as i32) != (cb as i32)) {
            return (((ca as u8) as i32) - ((cb as u8) as i32));
        }
        r.postfix_inc();
    }
    return ((((*a.offset((r) as isize)) as u8) as i32)
        - (((*b.offset((r) as isize)) as u8) as i32));
}
pub unsafe fn itoa_182(
    mut value: i32,
    mut buffer: *mut c_char,
    mut radix: i32,
) -> *mut c_char {
    let mut tmp: [c_char; 32] = [(0 as c_char); 32];
    let mut n: i32 = 0;
    let mut v: u32 = if ((value) < (0)) {
        (-value as u32)
    } else {
        (value as u32)
    };
    if ((v) == (0_u32)) {
        tmp[(n.postfix_inc()) as usize] = ('0' as c_char);
    }
    'loop_: while (v != 0) {
        tmp[(n.postfix_inc()) as usize] = (((('0' as c_char) as u32)
            .wrapping_add(((v).wrapping_rem(10_u32))))
            as c_char);
        v = (v).wrapping_div(10_u32);
    }
    let mut i: i32 = 0;
    if ((value) < (0)) {
        (*buffer.offset((i.postfix_inc()) as isize)) = ('-' as c_char);
    }
    'loop_: while ((n) > (0)) {
        (*buffer.offset((i.postfix_inc()) as isize)) = tmp[((n.prefix_dec_deref())) as usize];
    }
    (*buffer.offset((i) as isize)) = (0 as c_char);
    return buffer;
}
pub unsafe fn timeGetTime_183() -> u32 {
    return (*Stub_TimeGetTimeReturn_160_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dllinterface_td_rand_state_184_SyncCell<T>(T);
impl<T> std::ops::Deref for dllinterface_td_rand_state_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dllinterface_td_rand_state_184_SyncCell<T> {}
unsafe impl<T> Send for dllinterface_td_rand_state_184_SyncCell<T> {}

unsafe fn __static_init_dllinterface_td_rand_state_184() -> dllinterface_td_rand_state_184_SyncCell<u32> {
    dllinterface_td_rand_state_184_SyncCell(unsafe {  1_u32 
    })
}

/// The static, initialised exactly once.
pub static dllinterface_td_rand_state_184: std::sync::OnceLock<dllinterface_td_rand_state_184_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dllinterface_td_rand_state_184_get() -> &'static u32 {
    &dllinterface_td_rand_state_184.get_or_init(|| unsafe { __static_init_dllinterface_td_rand_state_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dllinterface_td_rand_state_184_get_mut() -> &'static mut u32 {
    let cell = dllinterface_td_rand_state_184.get_or_init(|| unsafe { __static_init_dllinterface_td_rand_state_184() });
    &mut (*(cell as *const dllinterface_td_rand_state_184_SyncCell<u32> as *mut dllinterface_td_rand_state_184_SyncCell<u32>)).0
}
pub unsafe fn srand_185(mut seed: u32) {
    (*dllinterface_td_rand_state_184_get_mut()) = seed;
}
pub unsafe fn rand_186() -> i32 {
    (*dllinterface_td_rand_state_184_get_mut()) =
        ((*dllinterface_td_rand_state_184_get_mut())
            .wrapping_mul((1103515245_u32 as u32)))
        .wrapping_add((12345_u32 as u32));
    return ((((*dllinterface_td_rand_state_184_get_mut())
        >> (16))
        & (32767_u32)) as i32);
}
pub unsafe fn _makepath_187(
    mut path: *mut c_char,
    mut drive: *const c_char,
    mut dir: *const c_char,
    mut fname: *const c_char,
    mut ext: *const c_char,
) {
    (*path.offset((0) as isize)) = (0 as c_char);
    if (!(drive).is_null()) && ((*drive.offset((0) as isize)) != 0) {
        (*path.offset((0) as isize)) = (*drive.offset((0) as isize));
        (*path.offset((1) as isize)) = (':' as c_char);
        (*path.offset((2) as isize)) = (0 as c_char);
    }
    if !(dir).is_null() {
        (unsafe { crate::cnc_dllinterface_td_strcat(path, dir) });
    }
    if !(fname).is_null() {
        (unsafe { crate::cnc_dllinterface_td_strcat(path, fname) });
    }
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe { crate::cnc_dllinterface_td_strcat(path, c".".as_ptr()) });
        (unsafe { crate::cnc_dllinterface_td_strcat(path, ext) });
    }
}
pub unsafe fn Handle_Team_189(mut team: i32, mut action: i32) {
    (*Stub_HandleTeamCount_127_get_mut()).postfix_inc();
    (*Stub_HandleTeamLast_128_get_mut()) = team;
}
pub unsafe fn Fetch_Techno_Type_190(mut t: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    return (&raw mut (*Stub_TechnoType_171_get_mut())
        as *mut TechnoTypeClass)
        .cast_const();
}
pub unsafe fn Unselect_All_191() {
    (*Stub_UnselectAllCount_129_get_mut()).postfix_inc();
}
pub unsafe fn Adjacent_Cell_192(mut coord: u32, mut dir: i32) -> u32 {
    return coord;
}
pub unsafe fn Adjacent_Cell_193(mut cell: i16, mut dir: i32) -> i16 {
    return cell;
}
pub unsafe fn Best_Object_Action_194(mut o: *mut ObjectClass) -> ActionType {
    return ((*Stub_BestObjectActionReturn_159_get_mut())
        as ActionType);
}
pub unsafe fn Best_Object_Action_195(
    o: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut ob: *mut ObjectClass,
) -> ActionType {
    return ((*Stub_BestObjectActionReturn_159_get_mut())
        as ActionType);
}
pub unsafe fn Best_Object_Action_196(mut c: i16) -> ActionType {
    return ((*Stub_BestObjectActionReturn_159_get_mut())
        as ActionType);
}
pub unsafe fn Set_Scenario_Name_197(
    mut buf: *mut c_char,
    mut scenario: i32,
    mut p: ScenarioPlayerEnum,
    mut d: ScenarioDirEnum,
    mut v: ScenarioVarEnum,
) {
    if !(buf).is_null() {
        (unsafe { cnc_sprintf(buf, c"scen%d".as_ptr(), Box::new([(scenario).into()])) });
    }
}
pub unsafe fn Read_Scenario_Ini_File_199(
    mut a: *mut c_char,
    mut b: *mut c_char,
    mut c: *const c_char,
    mut d: bool,
) -> bool {
    (*Stub_ReadScenarioIniCount_153_get_mut()).postfix_inc();
    return ((*Stub_ReadScenarioIniReturn_154_get_mut())
        != (0));
}
pub unsafe fn Get_Build_Frame_Width_200(mut d: *const c_void) -> u16 {
    return 0_u16;
}
pub unsafe fn Get_Build_Frame_Height_201(mut d: *const c_void) -> u16 {
    return 0_u16;
}
pub unsafe fn Queue_AI_202() {
    (*Stub_QueueAICount_122_get_mut()).postfix_inc();
}
pub unsafe fn IRandom_203(mut minval: i32, mut maxval: i32) -> i32 {
    (*Stub_IRandomLastMin_133_get_mut()) = minval;
    (*Stub_IRandomLastMax_134_get_mut()) = maxval;
    return (*Stub_IRandomReturn_135_get_mut());
}
pub unsafe fn Load_Game_204(mut id: i32) -> bool {
    (*Stub_LoadGameCount_130_get_mut()).postfix_inc();
    return ((*Stub_LoadGameReturn_155_get_mut()) != (0));
}
pub unsafe fn Load_Game_205(mut f: *const c_char) -> bool {
    (*Stub_LoadGameCount_130_get_mut()).postfix_inc();
    return ((*Stub_LoadGameReturn_155_get_mut()) != (0));
}
pub unsafe fn Save_Game_206(mut id: i32, mut d: *mut c_char) -> bool {
    (*Stub_SaveGameCount_131_get_mut()).postfix_inc();
    return ((*Stub_SaveGameReturn_156_get_mut()) != (0));
}
pub unsafe fn Save_Game_207(mut f: *const c_char, mut d: *const c_char) -> bool {
    (*Stub_SaveGameCount_131_get_mut()).postfix_inc();
    return ((*Stub_SaveGameReturn_156_get_mut()) != (0));
}
pub unsafe fn Start_Scenario_208(mut root: *mut c_char, mut briefing: bool) -> bool {
    (*Stub_StartScenarioCount_132_get_mut()).postfix_inc();
    return ((*Stub_StartScenarioReturn_157_get_mut()) != (0));
}
pub unsafe fn Set_Scenario_Difficulty_209(mut difficulty: i32) {
    (*Stub_SetDifficultyCount_124_get_mut()).postfix_inc();
    (*Stub_SetDifficultyLast_123_get_mut()) = difficulty;
}
pub unsafe fn Clear_Scenario_210() {
    (*Stub_ClearScenarioCount_121_get_mut()).postfix_inc();
}
pub unsafe fn As_Building_211(mut t: u16, mut c: bool) -> *mut BuildingClass {
    return (&mut (*Stub_Buildings_175_get_mut())[(0) as usize]
        as *mut BuildingClass);
}
pub unsafe fn Target_Legal_212(mut target: u16) -> bool {
    return ((*Stub_TargetLegalReturn_158_get_mut()) != (0));
}
pub unsafe fn As_Target_213(mut cell: i16) -> u16 {
    return (unsafe { Build_Target_214(KindType_KIND_CELL, (cell as i32)) });
}
pub unsafe fn Build_Target_214(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | ((value as u32) & (4095_u32))) as u16);
}
pub unsafe fn Set_Palette_215(mut palette: *mut c_void) {
    (*Stub_SetPaletteCount_126_get_mut()).postfix_inc();
}
pub unsafe fn Sidebar_Glyphx_AI_216(mut h: *mut HouseClass, mut i: *mut i32) {
    (*Stub_SidebarAICount_151_get_mut()).postfix_inc();
}
pub unsafe fn Sidebar_Glyphx_Recalc_217(mut h: *mut HouseClass) {
    (*Stub_SidebarRecalcCount_152_get_mut()).postfix_inc();
}
pub unsafe fn Sidebar_Glyphx_Save_218(file: *mut FileClass, mut sidebar: *mut SidebarGlyphxClass) {}
pub unsafe fn Sidebar_Glyphx_Load_219(file: *mut FileClass, mut sidebar: *mut SidebarGlyphxClass) {}
pub unsafe fn Sidebar_Glyphx_Code_Pointers_220(mut sidebar: *mut SidebarGlyphxClass) {}
pub unsafe fn Sidebar_Glyphx_Decode_Pointers_221(mut sidebar: *mut SidebarGlyphxClass) {}
pub unsafe fn Set_Logic_Page_222(page: *mut GraphicViewPortClass) {
    (*Stub_SetLogicPageCount_150_get_mut()).postfix_inc();
}
pub unsafe fn Play_Movie_223(mut name: *mut c_char) {
    (*Stub_PlayMovieCount_125_get_mut()).postfix_inc();
}
pub unsafe fn Play_Movie_224(mut name: *mut c_char, mut theme: ThemeType) {
    (*Stub_PlayMovieCount_125_get_mut()).postfix_inc();
}
pub unsafe fn Build_Frame_225(
    mut s: *const c_void,
    mut n: i32,
    mut b: *mut c_void,
) -> *mut c_char {
    (*Stub_BuildFrameCount_148_get_mut()).postfix_inc();
    return (b as *mut c_char);
}
pub unsafe fn Get_Last_Frame_Length_226() -> i32 {
    return 0;
}
pub unsafe fn Buffer_Frame_To_Page_227(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut s: *mut c_void,
    p: *mut GraphicViewPortClass,
    mut f: i32,
) {
    (*Stub_BufferFrameCount_149_get_mut()).postfix_inc();
}
pub unsafe fn Buffer_Frame_To_Page_228(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut s: *mut c_void,
    p: *mut GraphicViewPortClass,
    mut f: i32,
    mut g: *const c_void,
) {
    (*Stub_BufferFrameCount_149_get_mut()).postfix_inc();
}

impl ObjectTypeClass {
    pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = 0;
        (*height) = 0;
    }
}
impl TechnoTypeClass {
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Time_To_Build(this: *const Self, mut house: i32) -> i32 {
        return 0;
    }
unsafe fn Create_One_Of(&self, _a0: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}

impl BuildingTypeClass {
pub unsafe fn Occupy_List(this: *const Self, mut placement: bool) -> *const i16 {
        return (*empty_list_230_get_mut()).as_ptr();
    }
pub unsafe fn As_Reference(mut index: i32) -> *const BuildingTypeClass {
        return &(*Stub_BuildingTypes_163_get_mut())
            [((index as u32).wrapping_rem(64_u32)) as usize];
    }
pub unsafe fn From_Name(mut name: *const c_char) -> i32 {
        return (anon_1_STRUCT_NONE as i32);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct empty_list_230_SyncCell<T>(T);
impl<T> std::ops::Deref for empty_list_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for empty_list_230_SyncCell<T> {}
unsafe impl<T> Send for empty_list_230_SyncCell<T> {}

unsafe fn __static_init_empty_list_230() -> empty_list_230_SyncCell<[i16; 1]> {
    empty_list_230_SyncCell(unsafe {  [0_i16] 
    })
}

/// The static, initialised exactly once.
pub static empty_list_230: std::sync::OnceLock<empty_list_230_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn empty_list_230_get() -> &'static [i16; 1] {
    &empty_list_230.get_or_init(|| unsafe { __static_init_empty_list_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn empty_list_230_get_mut() -> &'static mut [i16; 1] {
    let cell = empty_list_230.get_or_init(|| unsafe { __static_init_empty_list_230() });
    &mut (*(cell as *const empty_list_230_SyncCell<[i16; 1]> as *mut empty_list_230_SyncCell<[i16; 1]>)).0
}

impl UnitTypeClass {
pub unsafe fn As_Reference(mut index: i32) -> *const UnitTypeClass {
        return &(*Stub_UnitTypes_164_get_mut())
            [((index as u32).wrapping_rem(64_u32)) as usize];
    }
pub unsafe fn From_Name(mut name: *const c_char) -> i32 {
        return (anon_3_UNIT_NONE as i32);
    }
}

impl InfantryTypeClass {
pub unsafe fn As_Reference(mut index: i32) -> *const InfantryTypeClass {
        return &(*Stub_InfantryTypes_165_get_mut())
            [((index as u32).wrapping_rem(64_u32)) as usize];
    }
pub unsafe fn From_Name(mut name: *const c_char) -> i32 {
        return (anon_2_INFANTRY_NONE as i32);
    }
}

impl AircraftTypeClass {
pub unsafe fn As_Reference(mut index: i32) -> *const AircraftTypeClass {
        return &(*Stub_AircraftTypes_166_get_mut())
            [((index as u32).wrapping_rem(64_u32)) as usize];
    }
pub unsafe fn From_Name(mut name: *const c_char) -> i32 {
        return (anon_4_AIRCRAFT_NONE as i32);
    }
}

impl BulletTypeClass {
    pub unsafe fn As_Reference(mut index: BulletType) -> *const BulletTypeClass {
        return &(*Stub_BulletTypes_167_get_mut())
            [((index as u32).wrapping_rem(64_u32)) as usize];
    }
}
impl OverlayTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return std::ptr::null();
    }
pub unsafe fn As_Reference(mut index: OverlayType) -> *const OverlayTypeClass {
        return &(*Stub_OverlayTypes_168_get_mut())
            [((index as u32).wrapping_rem(64_u32)) as usize];
    }
pub unsafe fn From_Name(mut name: *const c_char) -> OverlayType {
        return OverlayType_OVERLAY_NONE;
    }
}

impl SmudgeTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return std::ptr::null();
    }
pub unsafe fn As_Reference(mut index: SmudgeType) -> *const SmudgeTypeClass {
        return &(*Stub_Smudges_169_get_mut())
            [((index as u32).wrapping_rem(64_u32)) as usize];
    }
}

impl TemplateTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *mut c_void {
        return std::ptr::null_mut();
    }
pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*empty_list_231_get_mut()).as_ptr();
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct empty_list_231_SyncCell<T>(T);
impl<T> std::ops::Deref for empty_list_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for empty_list_231_SyncCell<T> {}
unsafe impl<T> Send for empty_list_231_SyncCell<T> {}

unsafe fn __static_init_empty_list_231() -> empty_list_231_SyncCell<[i16; 1]> {
    empty_list_231_SyncCell(unsafe {  [0_i16] 
    })
}

/// The static, initialised exactly once.
pub static empty_list_231: std::sync::OnceLock<empty_list_231_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn empty_list_231_get() -> &'static [i16; 1] {
    &empty_list_231.get_or_init(|| unsafe { __static_init_empty_list_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn empty_list_231_get_mut() -> &'static mut [i16; 1] {
    let cell = empty_list_231.get_or_init(|| unsafe { __static_init_empty_list_231() });
    &mut (*(cell as *const empty_list_231_SyncCell<[i16; 1]> as *mut empty_list_231_SyncCell<[i16; 1]>)).0
}
impl ObjectClass {
unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return 0_u32;
    }
pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        return 0_u32;
    }
pub unsafe fn What_Action(this: *const Self, mut cell: i16) -> ActionType {
        return ((0) as ActionType);
    }
pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (0_u16);
    }
pub unsafe fn Owner(this: *const Self) -> i32 {
        return (anon_0_HOUSE_NONE as i32);
    }
pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return &(*Stub_ObjectType_170_get_mut());
    }
pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Can_Demolish(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Can_Demolish_Unit(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Can_Repair(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Draw_It(this: *mut Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {}
pub unsafe fn Sort_Y(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Select(this: *mut Self) {}
pub unsafe fn Is_Selected_By_Player(this: *const Self, mut player: *mut HouseClass) -> bool {
        return false;
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut facing: DirType) -> bool {
        return false;
    }
pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
    ) -> ResultType {
        return ((0) as ResultType);
    }
}

impl TechnoClass {
pub unsafe fn In_Range(this: *const Self, mut target: u16, mut distance: i32) -> bool {
        return false;
    }
pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Contact_With_Whom(this: *const Self) -> *mut TechnoClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Flashing_Flags(this: *const Self) -> u32 {
        return 0_u32;
    }
pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return (&raw mut (*Stub_TechnoType_171_get_mut())
            as *mut TechnoTypeClass)
            .cast_const();
    }
pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut intheory: bool,
        mut legal: bool,
    ) -> *mut BuildingClass {
        return std::ptr::null_mut();
    }
}

impl SuperClass {
pub unsafe fn Anim_Stage(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Get_Recharge_Time(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Forced_Charge(this: *mut Self, mut player: bool) {}
}

impl UnitTrackerClass {
pub unsafe fn Get_Unit_Count(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Get_Unit_Total(this: *const Self, mut index: i32) -> u32 {
        return 0_u32;
    }
}

impl HouseClass {
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        let mut h: i32 = (house as i32);
        if ((h) < (0)) || ((h) >= (anon_0_HOUSE_COUNT as i32)) {
            h = 0;
        }
        return (&mut (*Stub_Houses_161_get_mut())[(h) as usize]
            as *mut HouseClass);
    }
pub unsafe fn Flag_To_Die(this: *mut Self) {}
pub unsafe fn Available_Money(this: *const Self) -> i32 {
        return (*this).Credits;
    }
pub unsafe fn Sell_Wall(this: *mut Self, mut cell: i16) -> bool {
        return false;
    }
pub unsafe fn Clobber_All(this: *mut Self) {}
pub unsafe fn Init_Data(
        this: *mut Self,
        mut color: PlayerColorType,
        mut house: i32,
        mut credits: i32,
    ) {
    }
pub unsafe fn Make_Ally(this: *mut Self, mut house: i32) {}
pub unsafe fn Is_Ally(this: *const Self, mut house: *const HouseClass) -> bool {
        return ((house) == (this));
    }
pub unsafe fn Get_Allies(this: *const Self) -> u32 {
        return 0_u32;
    }
pub unsafe fn Get_Ally_Flags(this: *mut Self) -> u32 {
        return 0_u32;
    }
pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut object: *mut BuildingClass,
    ) -> bool {
        return false;
    }
pub unsafe fn Place_Object(this: *mut Self, mut type_: RTTIType, mut cell: i16) -> bool {
        return false;
    }
}

impl MapLayerStub {
pub unsafe fn Sort(this: *mut Self) {}
pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}

impl MapClass {
pub unsafe fn operator_index(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*Stub_Cells_172_get_mut())
            [((cell as u32).wrapping_rem(((((1) << (6)) * ((1) << (6))) as u32))) as usize];
    }
pub unsafe fn Cell_Shadow(this: *mut Self, mut cell: i16, mut house: *mut HouseClass) -> i32 {
        return 0;
    }
pub unsafe fn Center_Map(this: *mut Self) -> u32 {
        return (*this).TacticalCoord;
    }
pub unsafe fn Compute_Start_Pos(this: *mut Self, x: *mut i32, y: *mut i32) {}
pub unsafe fn Coord_To_Pixel(
        this: *mut Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*x) = 0;
        (*y) = 0;
        return false;
    }
pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        return false;
    }
pub unsafe fn Pixel_To_Coord(this: *mut Self, mut x: i32, mut y: i32) -> u32 {
        return (unsafe { XY_Coord_9(x, y) });
    }
pub unsafe fn Select_These(
        this: *mut Self,
        mut coord1: u32,
        mut coord2: u32,
        mut additive: bool,
    ) {
    }
pub unsafe fn Set_Cursor_Pos(this: *mut Self, mut pos: i16) -> i16 {
        return pos;
    }
pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut list: *const i16) {}
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: u32) {
        (*Stub_SetTacticalCount_120_get_mut()).postfix_inc();
        (*this).TacticalCoord = coord;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut flag: bool) {
        (*Stub_FlagRedrawCount_118_get_mut()).postfix_inc();
    }
pub unsafe fn Render(this: *mut Self) {
        (*Stub_RenderCount_115_get_mut()).postfix_inc();
    }
pub unsafe fn Input(this: *mut Self, input: *mut i32, mut x: i32, mut y: i32) {
        (*Stub_InputCount_119_get_mut()).postfix_inc();
    }
pub unsafe fn Help_Text(this: *mut Self, mut text: i32) {}
pub unsafe fn Clean(this: *mut Self) {
        (*Stub_CleanCount_116_get_mut()).postfix_inc();
    }
pub unsafe fn Validate(this: *mut Self) -> bool {
        (*Stub_ValidateCount_117_get_mut()).postfix_inc();
        return true;
    }
pub unsafe fn Next_Object(this: *mut Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Prev_Object(this: *mut Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Cell_20(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return (&mut (*Stub_Cells_172_get_mut())
            [((cell as u32).wrapping_rem(((((1) << (6)) * ((1) << (6))) as u32))) as usize]
            as *mut CellClass);
    }
pub unsafe fn Get_Cell_21(this: *mut Self, mut x: i32, mut y: i32) -> *mut CellClass {
        return (&mut (*Stub_Cells_172_get_mut())[(((unsafe {
            XY_Cell_8(x, y)
        })
            as u32)
            .wrapping_rem(((((1) << (6)) * ((1) << (6))) as u32)))
            as usize] as *mut CellClass);
    }
}

impl CellClass {
pub unsafe fn Get_Template_Info(
        this: *mut Self,
        mut template_name: *mut c_char,
        icon: *mut i32,
        image_data: *mut *mut c_void,
    ) -> bool {
        return false;
    }
pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        return 0_i16;
    }
pub unsafe fn Cell_Object(this: *const Self, mut x: i32, mut y: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Cell_Find_Object(this: *const Self, mut rtti: RTTIType) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Adjacent_Cell(this: *mut Self, mut face: i32) -> *mut CellClass {
        return this;
    }
pub unsafe fn Is_Visible(this: *const Self, mut house: *mut HouseClass) -> bool {
        return false;
    }
pub unsafe fn Is_Mapped(this: *const Self, mut house: *mut HouseClass) -> bool {
        return false;
    }
pub unsafe fn Is_Generally_Clear(this: *const Self, mut ignore_cloaked: bool) -> bool {
        return false;
    }
pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return ((0) as LandType);
    }
pub unsafe fn Recalc_Attributes(this: *mut Self) {}
pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {}
pub unsafe fn Reduce_Tiberium(this: *mut Self, mut levels: i32) -> i32 {
        return 0;
    }
pub unsafe fn Reduce_Wall(this: *mut Self, mut damage: i32) {}
}

impl TacticalClass {
pub unsafe fn Clicked_On(
        this: *mut Self,
        key: *mut i32,
        mut flags: u32,
        mut x: i32,
        mut y: i32,
    ) -> i32 {
        return 0;
    }
pub unsafe fn Selection_At_Mouse(this: *mut Self, mut flags: u32, key: *mut i32) -> i32 {
        return 0;
    }
pub unsafe fn Command_Object(this: *mut Self, mut flags: u32, key: *mut i32) -> i32 {
        return 0;
    }
}

impl DisplayClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut flag: bool) {}
}
impl LogicClass {
pub unsafe fn Clear_Recently_Created_Bits(this: *mut Self) {}
pub unsafe fn AI(this: *mut Self) {}
pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}

impl BaseClass {
    pub unsafe fn Get_Node(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
        return std::ptr::null_mut();
    }
}
impl FactoryClass {
pub unsafe fn Production_Type(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Completion(this: *mut Self) -> i32 {
        return 0;
    }
pub unsafe fn Has_Completed(this: *mut Self) -> bool {
        return false;
    }
pub unsafe fn Is_Building(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Get_Object(this: *const Self) -> *mut TechnoClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Special_Item(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Get_House(this: *mut Self) -> *mut HouseClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Force_Complete(this: *mut Self) {}
}

impl SidebarGlyphxClass {
    pub unsafe fn Init_Clear(this: *mut Self, mut house: *mut HouseClass) {}
}

impl SelectedObjectsType {
pub unsafe fn Raw(this: *mut Self, mut house: i32) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*vec_232_get_mut());
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Set_Active_Context(this: *mut Self, mut house: i32) {}
pub unsafe fn Clear_All(this: *mut Self) {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct vec_232_SyncCell<T>(T);
impl<T> std::ops::Deref for vec_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for vec_232_SyncCell<T> {}
unsafe impl<T> Send for vec_232_SyncCell<T> {}

unsafe fn __static_init_vec_232() -> vec_232_SyncCell<DynamicVectorClass_ObjectClass_ptr_> {
    vec_232_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static vec_232: std::sync::OnceLock<vec_232_SyncCell<DynamicVectorClass_ObjectClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn vec_232_get() -> &'static DynamicVectorClass_ObjectClass_ptr_ {
    &vec_232.get_or_init(|| unsafe { __static_init_vec_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn vec_232_get_mut() -> &'static mut DynamicVectorClass_ObjectClass_ptr_ {
    let cell = vec_232.get_or_init(|| unsafe { __static_init_vec_232() });
    &mut (*(cell as *const vec_232_SyncCell<DynamicVectorClass_ObjectClass_ptr_> as *mut vec_232_SyncCell<DynamicVectorClass_ObjectClass_ptr_>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DLLStartupCount_233_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DLLStartupCount_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DLLStartupCount_233_SyncCell<T> {}
unsafe impl<T> Send for Stub_DLLStartupCount_233_SyncCell<T> {}

unsafe fn __static_init_Stub_DLLStartupCount_233() -> Stub_DLLStartupCount_233_SyncCell<i32> {
    Stub_DLLStartupCount_233_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DLLStartupCount_233: std::sync::OnceLock<Stub_DLLStartupCount_233_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupCount_233_get() -> &'static i32 {
    &Stub_DLLStartupCount_233.get_or_init(|| unsafe { __static_init_Stub_DLLStartupCount_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupCount_233_get_mut() -> &'static mut i32 {
    let cell = Stub_DLLStartupCount_233.get_or_init(|| unsafe { __static_init_Stub_DLLStartupCount_233() });
    &mut (*(cell as *const Stub_DLLStartupCount_233_SyncCell<i32> as *mut Stub_DLLStartupCount_233_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReallocateShapeCount_234_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReallocateShapeCount_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReallocateShapeCount_234_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReallocateShapeCount_234_SyncCell<T> {}

unsafe fn __static_init_Stub_ReallocateShapeCount_234() -> Stub_ReallocateShapeCount_234_SyncCell<i32> {
    Stub_ReallocateShapeCount_234_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ReallocateShapeCount_234: std::sync::OnceLock<Stub_ReallocateShapeCount_234_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReallocateShapeCount_234_get() -> &'static i32 {
    &Stub_ReallocateShapeCount_234.get_or_init(|| unsafe { __static_init_Stub_ReallocateShapeCount_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReallocateShapeCount_234_get_mut() -> &'static mut i32 {
    let cell = Stub_ReallocateShapeCount_234.get_or_init(|| unsafe { __static_init_Stub_ReallocateShapeCount_234() });
    &mut (*(cell as *const Stub_ReallocateShapeCount_234_SyncCell<i32> as *mut Stub_ReallocateShapeCount_234_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ColorCycleCount_235_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ColorCycleCount_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ColorCycleCount_235_SyncCell<T> {}
unsafe impl<T> Send for Stub_ColorCycleCount_235_SyncCell<T> {}

unsafe fn __static_init_Stub_ColorCycleCount_235() -> Stub_ColorCycleCount_235_SyncCell<i32> {
    Stub_ColorCycleCount_235_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ColorCycleCount_235: std::sync::OnceLock<Stub_ColorCycleCount_235_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ColorCycleCount_235_get() -> &'static i32 {
    &Stub_ColorCycleCount_235.get_or_init(|| unsafe { __static_init_Stub_ColorCycleCount_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ColorCycleCount_235_get_mut() -> &'static mut i32 {
    let cell = Stub_ColorCycleCount_235.get_or_init(|| unsafe { __static_init_Stub_ColorCycleCount_235() });
    &mut (*(cell as *const Stub_ColorCycleCount_235_SyncCell<i32> as *mut Stub_ColorCycleCount_235_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_WritePCXCount_236_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_WritePCXCount_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_WritePCXCount_236_SyncCell<T> {}
unsafe impl<T> Send for Stub_WritePCXCount_236_SyncCell<T> {}

unsafe fn __static_init_Stub_WritePCXCount_236() -> Stub_WritePCXCount_236_SyncCell<i32> {
    Stub_WritePCXCount_236_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_WritePCXCount_236: std::sync::OnceLock<Stub_WritePCXCount_236_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_WritePCXCount_236_get() -> &'static i32 {
    &Stub_WritePCXCount_236.get_or_init(|| unsafe { __static_init_Stub_WritePCXCount_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_WritePCXCount_236_get_mut() -> &'static mut i32 {
    let cell = Stub_WritePCXCount_236.get_or_init(|| unsafe { __static_init_Stub_WritePCXCount_236() });
    &mut (*(cell as *const Stub_WritePCXCount_236_SyncCell<i32> as *mut Stub_WritePCXCount_236_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SoundEffectNameStruct {
    pub Name: *const c_char,
    pub Priority: i32,
    pub Where: ContextType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundEffectName_237_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundEffectName_237_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundEffectName_237_SyncCell<T> {}
unsafe impl<T> Send for SoundEffectName_237_SyncCell<T> {}

unsafe fn __static_init_SoundEffectName_237() -> SoundEffectName_237_SyncCell<[SoundEffectNameStruct; 109]> {
    SoundEffectName_237_SyncCell(unsafe {  [<SoundEffectNameStruct>::default(); 109] 
    })
}

/// The static, initialised exactly once.
pub static SoundEffectName_237: std::sync::OnceLock<SoundEffectName_237_SyncCell<[SoundEffectNameStruct; 109]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundEffectName_237_get() -> &'static [SoundEffectNameStruct; 109] {
    &SoundEffectName_237.get_or_init(|| unsafe { __static_init_SoundEffectName_237() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundEffectName_237_get_mut() -> &'static mut [SoundEffectNameStruct; 109] {
    let cell = SoundEffectName_237.get_or_init(|| unsafe { __static_init_SoundEffectName_237() });
    &mut (*(cell as *const SoundEffectName_237_SyncCell<[SoundEffectNameStruct; 109]> as *mut SoundEffectName_237_SyncCell<[SoundEffectNameStruct; 109]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Speech_238_SyncCell<T>(T);
impl<T> std::ops::Deref for Speech_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Speech_238_SyncCell<T> {}
unsafe impl<T> Send for Speech_238_SyncCell<T> {}

unsafe fn __static_init_Speech_238() -> Speech_238_SyncCell<[*const c_char; 46]> {
    Speech_238_SyncCell(unsafe {  [std::ptr::null(); 46] 
    })
}

/// The static, initialised exactly once.
pub static Speech_238: std::sync::OnceLock<Speech_238_SyncCell<[*const c_char; 46]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Speech_238_get() -> &'static [*const c_char; 46] {
    &Speech_238.get_or_init(|| unsafe { __static_init_Speech_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Speech_238_get_mut() -> &'static mut [*const c_char; 46] {
    let cell = Speech_238.get_or_init(|| unsafe { __static_init_Speech_238() });
    &mut (*(cell as *const Speech_238_SyncCell<[*const c_char; 46]> as *mut Speech_238_SyncCell<[*const c_char; 46]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Views_239_SyncCell<T>(T);
impl<T> std::ops::Deref for Views_239_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Views_239_SyncCell<T> {}
unsafe impl<T> Send for Views_239_SyncCell<T> {}

unsafe fn __static_init_Views_239() -> Views_239_SyncCell<[i16; 4]> {
    Views_239_SyncCell(unsafe {  [0_i16; 4] 
    })
}

/// The static, initialised exactly once.
pub static Views_239: std::sync::OnceLock<Views_239_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Views_239_get() -> &'static [i16; 4] {
    &Views_239.get_or_init(|| unsafe { __static_init_Views_239() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Views_239_get_mut() -> &'static mut [i16; 4] {
    let cell = Views_239.get_or_init(|| unsafe { __static_init_Views_239() });
    &mut (*(cell as *const Views_239_SyncCell<[i16; 4]> as *mut Views_239_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProgEndCalled_240_SyncCell<T>(T);
impl<T> std::ops::Deref for ProgEndCalled_240_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProgEndCalled_240_SyncCell<T> {}
unsafe impl<T> Send for ProgEndCalled_240_SyncCell<T> {}

unsafe fn __static_init_ProgEndCalled_240() -> ProgEndCalled_240_SyncCell<bool> {
    ProgEndCalled_240_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ProgEndCalled_240: std::sync::OnceLock<ProgEndCalled_240_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProgEndCalled_240_get() -> &'static bool {
    &ProgEndCalled_240.get_or_init(|| unsafe { __static_init_ProgEndCalled_240() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProgEndCalled_240_get_mut() -> &'static mut bool {
    let cell = ProgEndCalled_240.get_or_init(|| unsafe { __static_init_ProgEndCalled_240() });
    &mut (*(cell as *const ProgEndCalled_240_SyncCell<bool> as *mut ProgEndCalled_240_SyncCell<bool>)).0
}
pub unsafe fn DLL_Startup_241(mut command_line: *const c_char) -> i32 {
    (*Stub_DLLStartupCount_233_get_mut()).postfix_inc();
    return 0;
}
pub unsafe fn Reallocate_Big_Shape_Buffer_242() {
    (*Stub_ReallocateShapeCount_234_get_mut()).postfix_inc();
}
pub unsafe fn Color_Cycle_243() -> bool {
    (*Stub_ColorCycleCount_235_get_mut()).postfix_inc();
    return false;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IgnoreViewConstraints_92_SyncCell<T>(T);
impl<T> std::ops::Deref for IgnoreViewConstraints_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IgnoreViewConstraints_92_SyncCell<T> {}
unsafe impl<T> Send for IgnoreViewConstraints_92_SyncCell<T> {}

unsafe fn __static_init_IgnoreViewConstraints_92() -> IgnoreViewConstraints_92_SyncCell<bool> {
    IgnoreViewConstraints_92_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IgnoreViewConstraints_92: std::sync::OnceLock<IgnoreViewConstraints_92_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IgnoreViewConstraints_92_get() -> &'static bool {
    &IgnoreViewConstraints_92.get_or_init(|| unsafe { __static_init_IgnoreViewConstraints_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IgnoreViewConstraints_92_get_mut() -> &'static mut bool {
    let cell = IgnoreViewConstraints_92.get_or_init(|| unsafe { __static_init_IgnoreViewConstraints_92() });
    &mut (*(cell as *const IgnoreViewConstraints_92_SyncCell<bool> as *mut IgnoreViewConstraints_92_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TacButton_93_SyncCell<T>(T);
impl<T> std::ops::Deref for TacButton_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TacButton_93_SyncCell<T> {}
unsafe impl<T> Send for TacButton_93_SyncCell<T> {}

unsafe fn __static_init_TacButton_93() -> TacButton_93_SyncCell<TacticalClass> {
    TacButton_93_SyncCell(unsafe {  <TacticalClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static TacButton_93: std::sync::OnceLock<TacButton_93_SyncCell<TacticalClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TacButton_93_get() -> &'static TacticalClass {
    &TacButton_93.get_or_init(|| unsafe { __static_init_TacButton_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TacButton_93_get_mut() -> &'static mut TacticalClass {
    let cell = TacButton_93.get_or_init(|| unsafe { __static_init_TacButton_93() });
    &mut (*(cell as *const TacButton_93_SyncCell<TacticalClass> as *mut TacButton_93_SyncCell<TacticalClass>)).0
}
impl HouseClass_ScreenShakeStub {
    pub unsafe fn to_i32_1(this: *const Self) -> i32 {
        return 0;
    }
}
pub unsafe fn Write_PCX_File_244(
    mut name: *mut c_char,
    pic: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) -> bool {
    (*Stub_WritePCXCount_236_get_mut()).postfix_inc();
    return false;
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn operator_index_2(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            index = 0;
        }
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
}
impl DynamicVectorClass_BaseNodeClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return;
        }
        {
            let mut i: i32 = index;
            'loop_: while (((i) + (1)) < ((*this).Count_)) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).Count_.postfix_dec();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_char_ptr_ {
    pub Items: [*mut c_char; 64],
    pub Count_: i32,
}
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn operator_index_2(this: *mut Self, mut index: i32) -> *mut *mut c_char {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            index = 0;
        }
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Add(this: *mut Self, mut item: *mut c_char) {
        if (((*this).Count_) < (64)) {
            (*this).Items[({ let mut __packed_v = (*this).Count_; let __packed_old = __packed_v.postfix_inc(); (*this).Count_ = __packed_v; __packed_old }) as usize] = item;
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Count_ = 0;
    }
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn dll_min_245(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn dll_min_246(mut a: u8, mut b: u32) -> u32 {
    return if ((a as u32) < (b)) { (a as u32) } else { b };
}
pub unsafe fn dll_max_247(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn Random_Picky_248(
    mut a: i32,
    mut b: i32,
    mut sfile: *mut c_char,
    mut line: i32,
) -> i32 {
    return ((unsafe { IRandom_203((a as i32), (b as i32)) }) as i32);
}
pub unsafe fn Random_Picky_249(
    mut a: OverlayType,
    mut b: OverlayType,
    mut sfile: *mut c_char,
    mut line: i32,
) -> OverlayType {
    return ((unsafe { IRandom_203((a as i32), (b as i32)) }) as OverlayType);
}
impl QueueClass_EventClass__64_ {
    pub unsafe fn Add(this: *mut Self, mut item: EventClass) -> bool {
        if (((*this).Count) >= (64)) {
            return false;
        }
        (*this).Items[((*this).Tail) as usize] = item;
        (*this).Tail = ((((*this).Tail) + (1)) % (64));
        { let mut __packed_v = (*this).Count; let __packed_old = __packed_v.postfix_inc(); (*this).Count = __packed_v; __packed_old };
        return true;
    }
    pub unsafe fn First(this: *mut Self) -> *mut EventClass {
        return &mut (*this).Items[((*this).Head) as usize];
    }
    pub unsafe fn Next(this: *mut Self) {
        if (((*this).Count) > (0)) {
            (*this).Head = ((((*this).Head) + (1)) % (64));
            (*this).Count.postfix_dec();
        }
    }
}
impl QueueClass_EventClass__512_ {
    pub unsafe fn Add(this: *mut Self, mut item: EventClass) -> bool {
        if (((*this).Count) >= (512)) {
            return false;
        }
        (*this).Items[((*this).Tail) as usize] = item;
        (*this).Tail = ((((*this).Tail) + (1)) % (512));
        { let mut __packed_v = (*this).Count; let __packed_old = __packed_v.postfix_inc(); (*this).Count = __packed_v; __packed_old };
        return true;
    }
    pub unsafe fn First(this: *mut Self) -> *mut EventClass {
        return &mut (*this).Items[((*this).Head) as usize];
    }
    pub unsafe fn Next(this: *mut Self) {
        if (((*this).Count) > (0)) {
            (*this).Head = ((((*this).Head) + (1)) % (512));
            (*this).Count.postfix_dec();
        }
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut EventClass {
        return &mut (*this).Items[((((*this).Head) + (index)) % (512)) as usize];
    }
}
impl TFixedIHeapClass_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return ((64) - ((*this).Count_));
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn ID(this: *mut Self, mut item: *mut UnitClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl TFixedIHeapClass_FactoryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut FactoryClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut FactoryClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}
impl TFixedIHeapClass_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return ((64) - ((*this).Count_));
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn ID(this: *mut Self, mut item: *mut InfantryClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl TFixedIHeapClass_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return ((64) - ((*this).Count_));
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn ID(this: *mut Self, mut item: *mut BuildingClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl TFixedIHeapClass_AnimClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AnimClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn ID(this: *mut Self, mut item: *mut AnimClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl TFixedIHeapClass_AircraftClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return ((64) - ((*this).Count_));
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn ID(this: *mut Self, mut item: *mut AircraftClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl TFixedIHeapClass_HouseClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut HouseClass {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}
impl TFixedIHeapClass_BulletClass_ {
    pub unsafe fn ID(this: *mut Self, mut item: *mut BulletClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl TFixedIHeapClass_SmudgeClass_ {
    pub unsafe fn ID(this: *mut Self, mut item: *mut SmudgeClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl TFixedIHeapClass_TerrainClass_ {
    pub unsafe fn ID(this: *mut Self, mut item: *mut TerrainClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
pub type anon_250 = u32;
pub const anon_250_IN_NOVAR: anon_250 = 0;
pub const anon_250_IN_JUV: anon_250 = 1;
pub const anon_250_IN_VAR: anon_250 = 2;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DLLExportClass {}
impl DLLExportClass {
pub unsafe fn Set_Event_Callback(
        mut event_callback: Option<unsafe fn(*const EventCallbackStruct)>,
    ) {
        (*EventCallback_257_get_mut()) = event_callback;
    }
pub unsafe fn Get_Shadow_Shapes() -> *const c_void {
        return (*Map_91_get_mut()).ShadowShapes;
    }
pub unsafe fn Get_Shadow_Trans() -> *const u8 {
        return (&mut (*Map_91_get_mut()).ShadowTrans
            [(0) as usize] as *mut u8)
            .cast_const();
    }
pub unsafe fn Get_Game_Over() -> bool {
        return (*GameOver_259_get_mut());
    }
pub unsafe fn Init() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    (*GlyphxPlayerIDs_251_get_mut())
                        [(i) as usize] = 4294967295_u64;
                }
                i.postfix_inc();
            }
        }
        (*CurrentLocalPlayerIndex_258_get_mut()) = 0;
    }
pub unsafe fn Shutdown() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_char_ptr_::Count(
                        &raw const (*ModSearchPaths_265_get_mut()),
                    )
                }))
            {
                'for_body: {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_char_ptr_::operator_index_2(
                                &raw mut (*ModSearchPaths_265_get_mut()),
                                i,
                            )
                        }));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<c_char>(),
                            )))
                        }
                    };
                }
                i.postfix_inc();
            }
        }
        (unsafe {
            DynamicVectorClass_char_ptr_::Clear(
                &raw mut (*ModSearchPaths_265_get_mut()),
            )
        });
    }
pub unsafe fn Add_Mod_Path(mut mod_path: *const c_char) {
        let mut copy_path: *mut c_char = cnc_strdup(mod_path);
        (unsafe {
            DynamicVectorClass_char_ptr_::Add(
                &raw mut (*ModSearchPaths_265_get_mut()),
                copy_path,
            )
        });
    }
pub unsafe fn Set_Content_Directory(mut content_directory: *const c_char) {
        (unsafe { CCFileClass::Clear_Search_Drives() });
        (unsafe { CCFileClass::Reset_Raw_Path() });
        if (((content_directory).is_null()) || ((cnc_strlen(content_directory)) == (0_usize)))
            && ((unsafe {
                DynamicVectorClass_char_ptr_::Count(
                    &raw const (*ModSearchPaths_265_get_mut()),
                )
            }) == (0))
        {
            return;
        }
        let mut all_paths: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((260) * (100)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*all_paths) = (0 as c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_char_ptr_::Count(
                        &raw const (*ModSearchPaths_265_get_mut()),
                    )
                }))
            {
                'for_body: {
                    if ((i) != (0)) {
                        (unsafe { crate::cnc_dllinterface_td_strcat(all_paths, c";".as_ptr()) });
                    }
                    (unsafe {
                        crate::cnc_dllinterface_td_strcat(
                            all_paths,
                            (*(unsafe {
                                DynamicVectorClass_char_ptr_::operator_index_2(
                                    &raw mut (*ModSearchPaths_265_get_mut()),
                                    i,
                                )
                            }))
                            .cast_const(),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        if (((unsafe {
            DynamicVectorClass_char_ptr_::Count(
                &raw const (*ModSearchPaths_265_get_mut()),
            )
        }) != 0)
            && (!(content_directory).is_null()))
            && (cnc_strlen(content_directory) != 0)
        {
            (unsafe { crate::cnc_dllinterface_td_strcat(all_paths, c";".as_ptr()) });
        }
        if !(content_directory).is_null() {
            (unsafe { crate::cnc_dllinterface_td_strcat(all_paths, content_directory) });
        }
        (unsafe { CCFileClass::Set_Search_Drives(all_paths) });
        {
            let mut __p = all_paths;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<c_char>(),
                )))
            }
        };
    }
pub unsafe fn Config(rules: *const CNCRulesDataStruct) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (3)) {
                'for_body: {
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .FirepowerBias = ((*rules).Difficulties[(i) as usize].FirepowerBias as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .GroundspeedBias =
                        ((*rules).Difficulties[(i) as usize].GroundspeedBias as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .AirspeedBias = ((*rules).Difficulties[(i) as usize].AirspeedBias as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .ArmorBias = ((*rules).Difficulties[(i) as usize].ArmorBias as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .ROFBias = ((*rules).Difficulties[(i) as usize].ROFBias as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .CostBias = ((*rules).Difficulties[(i) as usize].CostBias as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .BuildSpeedBias =
                        ((*rules).Difficulties[(i) as usize].BuildSpeedBias as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .RepairDelay = ((*rules).Difficulties[(i) as usize].RepairDelay as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .BuildDelay = ((*rules).Difficulties[(i) as usize].BuildDelay as i32);
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .IsBuildSlowdown = if (*rules).Difficulties[(i) as usize].IsBuildSlowdown {
                        1
                    } else {
                        0
                    };
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .IsWallDestroyer = if (*rules).Difficulties[(i) as usize].IsWallDestroyer {
                        1
                    } else {
                        0
                    };
                    (*Rule_89_get_mut()).Diff[(i) as usize]
                        .IsContentScan = if (*rules).Difficulties[(i) as usize].IsContentScan {
                        1
                    } else {
                        0
                    };
                }
                i.prefix_inc();
            }
        }
    }
pub unsafe fn Set_Home_Cell(mut x: i32, mut y: i32, mut player_id: u64) {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (*MultiplayerStartPositions_261_get_mut())
                [(0) as usize] = {
                (*Views_239_get_mut())[(0) as usize] =
                    (unsafe { XY_Cell_8(x, y) });
                (*Views_239_get_mut())[(0) as usize]
            };
        } else {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*MPlayerCount_37_get_mut()))
                    && ((i) < (4))
                {
                    'for_body: {
                        if (((*GlyphxPlayerIDs_251_get_mut())
                            [(i) as usize])
                            == (player_id))
                        {
                            (*Views_239_get_mut())
                                [(i) as usize] = {
                                (*MultiplayerStartPositions_261_get_mut())[(i) as usize] = (unsafe { XY_Cell_8(x, y) });
                                (*MultiplayerStartPositions_261_get_mut())[(i) as usize]
                            };
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
    }
pub unsafe fn On_Play_Movie(
        mut movie_name: *const c_char,
        mut theme: ThemeType,
        mut immediate: bool,
    ) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        (*InMainLoop_49_get_mut()) = false;
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_MOVIE;
        new_event.anon_7.Movie.MovieName = movie_name;
        new_event.anon_7.Movie.Theme = (theme as i32);
        new_event.anon_7.Movie.Immediate = immediate;
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn On_Display_Briefing_Text() {}
pub unsafe fn On_Sound_Effect(
        mut player_ptr: *const HouseClass,
        mut sound_effect_index: i32,
        mut extension: *const c_char,
        mut variation: i32,
        mut coord: u32,
    ) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_SOUND_EFFECT;
        new_event.anon_7.SoundEffect.SFXIndex = sound_effect_index;
        new_event.anon_7.SoundEffect.Variation = variation;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        if ((coord) == (0_u32)) {
            new_event.anon_7.SoundEffect.PixelX = -1_i32;
            new_event.anon_7.SoundEffect.PixelY = -1_i32;
        } else {
            new_event.anon_7.SoundEffect.PixelX =
                (unsafe { Lepton_To_Pixel_75((unsafe { Coord_X_10(coord) })) });
            new_event.anon_7.SoundEffect.PixelY =
                (unsafe { Lepton_To_Pixel_75((unsafe { Coord_Y_11(coord) })) });
        }
        if ((sound_effect_index) >= (VocType_VOC_FIRST as i32))
            && ((sound_effect_index) < (VocType_VOC_COUNT as i32))
        {
            (unsafe {
                cnc_strncpy(
                    new_event.anon_7.SoundEffect.SoundEffectName.as_mut_ptr(),
                    (*SoundEffectName_237_get_mut())
                        [(sound_effect_index) as usize]
                        .Name,
                    16_usize,
                )
            });
            new_event.anon_7.SoundEffect.SoundEffectName[((16) - (1)) as usize] =
                (0 as c_char);
            if !((extension).is_null()) {
                (unsafe {
                    cnc_strncat(
                        new_event.anon_7.SoundEffect.SoundEffectName.as_mut_ptr(),
                        extension,
                        16_usize,
                    )
                });
                new_event.anon_7.SoundEffect.SoundEffectName[((16) - (1)) as usize] =
                    (0 as c_char);
            }
            new_event.anon_7.SoundEffect.SoundEffectPriority =
                (*SoundEffectName_237_get_mut())
                    [(sound_effect_index) as usize]
                    .Priority;
            new_event.anon_7.SoundEffect.SoundEffectContext =
                ((*SoundEffectName_237_get_mut())
                    [(sound_effect_index) as usize]
                    .Where as i32);
        } else {
            (unsafe {
                cnc_strncpy(
                    new_event.anon_7.SoundEffect.SoundEffectName.as_mut_ptr(),
                    c"BADINDEX".as_ptr(),
                    16_usize,
                )
            });
            new_event.anon_7.SoundEffect.SoundEffectPriority = -1_i32;
            new_event.anon_7.SoundEffect.SoundEffectContext = -1_i32;
        }
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn On_Speech(mut player_ptr: *const HouseClass, mut speech_index: i32) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_SPEECH;
        new_event.anon_7.Speech.SpeechIndex = speech_index;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        if ((speech_index) >= (VoxType_VOX_FIRST as i32))
            && ((speech_index) < (VoxType_VOX_COUNT as i32))
        {
            (unsafe {
                cnc_strncpy(
                    new_event.anon_7.Speech.SpeechName.as_mut_ptr(),
                    (*Speech_238_get_mut())
                        [(speech_index) as usize],
                    16_usize,
                )
            });
            new_event.anon_7.Speech.SpeechName[((16) - (1)) as usize] = (0 as c_char);
        } else {
            (unsafe {
                cnc_strncpy(
                    new_event.anon_7.Speech.SpeechName.as_mut_ptr(),
                    c"BAD_SPEECH_INDEX".as_ptr(),
                    16_usize,
                )
            });
        }
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
unsafe fn TD_Calculate_Efficiency(
        mut harvested_credits: u32,
        mut initial_credits: u32,
        mut available_credits: u32,
    ) -> u32 {
        let mut efficiency: u32 = (unsafe {
            Cardinal_To_Fixed_76(
                (harvested_credits).wrapping_add(((initial_credits).wrapping_add(1_u32))),
                ((available_credits).wrapping_add(1_u32)),
            )
        });
        if ((efficiency) == (0_u32)) {
            efficiency.postfix_inc();
        }
        efficiency = (unsafe { Fixed_To_Cardinal_77(100_u32, efficiency) });
        if ((efficiency) > (100_u32)) {
            efficiency = 100_u32;
        }
        return efficiency;
    }
unsafe fn TD_Calculate_Leadership(
        mut house: i32,
        mut units_lost: u32,
        mut buildings_lost: u32,
    ) -> u32 {
        let mut leadership: u32 = 0_u32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LogicClass::Count(
                        &raw const (*Logic_94_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (unsafe {
                        LogicClass::operator_index(
                            &raw const (*Logic_94_get_mut()),
                            index,
                        )
                    });
                    if ((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) })
                        == (house))
                    {
                        leadership.postfix_inc();
                    }
                }
                index.postfix_inc();
            }
        }
        if ((leadership) == (0_u32)) {
            leadership = 1_u32;
        }
        leadership = (unsafe {
            let _base: u32 = ((units_lost).wrapping_add(buildings_lost)).wrapping_add(leadership);
            let _cardinal: u32 = leadership;
            Cardinal_To_Fixed_76(_base, _cardinal)
        });
        leadership = (unsafe { Fixed_To_Cardinal_77(100_u32, leadership) });
        if ((leadership) > (100_u32)) {
            leadership = 100_u32;
        }
        return leadership;
    }
unsafe fn TD_Calculate_Score(
        mut leadership: u32,
        mut efficiency: u32,
        mut build_level: u32,
    ) -> u32 {
        let mut total: i64 = ((((((leadership).wrapping_mul(40_u32))
            .wrapping_add(((4600) as u32)))
        .wrapping_add(((efficiency).wrapping_mul(14_u32))))
        .wrapping_div(100_u32)) as i64);
        if !(total != 0) {
            total.postfix_inc();
        }
        total *= (((build_level).wrapping_add(1_u32)) as i64);
        return (total as u32);
    }
unsafe fn Calculate_Single_Player_Score(event: *mut EventCallbackStruct) {
        let mut house: i32 =
            (*(*(*PlayerPtr_88_get_mut())).Class).House;
        let mut houses: [*mut HouseClass; 3] = [std::ptr::null_mut(); 3];
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (3)) {
                'for_body: {
                    houses[(index) as usize] = (unsafe {
                        HouseClass::As_Pointer((((anon_0_HOUSE_GOOD as i32) + (index)) as i32))
                    });
                }
                index.postfix_inc();
            }
        }
        let mut gdi_units_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_GOOD as i32)) })).UnitsLost as i32);
        let mut nod_units_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_BAD as i32)) })).UnitsLost as i32);
        let mut civilians_killed: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_NEUTRAL as i32)) })).UnitsLost
                as i32);
        let mut gdi_buildings_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_GOOD as i32)) })).BuildingsLost
                as i32);
        let mut nod_buildings_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_BAD as i32)) })).BuildingsLost
                as i32);
        let mut civilian_buildings_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_NEUTRAL as i32)) })).BuildingsLost
                as i32);
        let mut gdi_harvested: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_GOOD as i32)) })).HarvestedCredits
                as i32);
        let mut nod_harvested: i32 =
            ((*(unsafe { HouseClass::As_Pointer((anon_0_HOUSE_BAD as i32)) })).HarvestedCredits
                as i32);
        let mut leadership: u32 = (unsafe {
            let _house: i32 = house;
            let _units_lost: u32 = ((if ((house) == (anon_0_HOUSE_GOOD as i32)) {
                gdi_units_lost
            } else {
                nod_units_lost
            }) as u32);
            let _buildings_lost: u32 = ((if ((house) == (anon_0_HOUSE_GOOD as i32)) {
                gdi_buildings_lost
            } else {
                nod_buildings_lost
            }) as u32);
            DLLExportClass::TD_Calculate_Leadership(_house, _units_lost, _buildings_lost)
        });
        let mut efficiency: u32 = (unsafe {
            let _initial_credits: u32 =
                ((*(*PlayerPtr_88_get_mut())).InitialCredits
                    as u32);
            let _available_credits: u32 = ((unsafe {
                HouseClass::Available_Money(
                    &raw const (*(*PlayerPtr_88_get_mut())
                        .cast_const()),
                )
            }) as u32);
            DLLExportClass::TD_Calculate_Efficiency(
                ((if ((house) == (anon_0_HOUSE_GOOD as i32)) {
                    gdi_harvested
                } else {
                    nod_harvested
                }) as u32),
                _initial_credits,
                _available_credits,
            )
        });
        let mut total_score: u32 = (unsafe {
            DLLExportClass::TD_Calculate_Score(
                leadership,
                efficiency,
                (*BuildLevel_33_get_mut()),
            )
        });
        (*event).anon_7.GameOver.Leadership = (leadership as i32);
        (*event).anon_7.GameOver.Efficiency = (efficiency as i32);
        (*event).anon_7.GameOver.Score = (total_score as i32);
        (*event).anon_7.GameOver.CategoryTotal = 0;
        (*event).anon_7.GameOver.NODKilled = nod_units_lost;
        (*event).anon_7.GameOver.GDIKilled = gdi_units_lost;
        (*event).anon_7.GameOver.CiviliansKilled = civilians_killed;
        (*event).anon_7.GameOver.NODBuildingsDestroyed = nod_buildings_lost;
        (*event).anon_7.GameOver.GDIBuildingsDestroyed = gdi_buildings_lost;
        (*event).anon_7.GameOver.CiviliansBuildingsDestroyed = civilian_buildings_lost;
        (*event).anon_7.GameOver.RemainingCredits = (unsafe {
            HouseClass::Available_Money(
                &raw const (*(*PlayerPtr_88_get_mut())
                    .cast_const()),
            )
        });
    }
unsafe fn Convert_Action_Type(
        mut type_: ActionType,
        mut object: *mut ObjectClass,
        mut target: u16,
        dll_type: *mut DllActionTypeEnum,
    ) {
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (ActionType_ACTION_MOVE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_MOVE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_NOMOVE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_ENTER as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_ENTER;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SELF as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_SELF;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_ATTACK as i32) => {
                    if (((unsafe { Target_Legal_212(target) }) && (!((object).is_null())))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }))
                        && (unsafe {
                            TechnoClass::In_Range(
                                &raw const (*(object as *mut TechnoClass).cast_const()),
                                target,
                                0,
                            )
                        })
                    {
                        (*dll_type) = DllActionTypeEnum_DAT_ATTACK;
                    } else {
                        (*dll_type) = DllActionTypeEnum_DAT_ATTACK_OUT_OF_RANGE;
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_GUARD;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_HARVEST as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_ATTACK;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SELECT as i32)
                    || __v == (ActionType_ACTION_TOGGLE_SELECT as i32) =>
                {
                    (*dll_type) = DllActionTypeEnum_DAT_SELECT;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_CAPTURE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_CAPTURE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SABOTAGE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_SABOTAGE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_TOGGLE_PRIMARY as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_TOGGLE_PRIMARY;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_NO_DEPLOY as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_CANT_DEPLOY;
                    break 'switch;
                }
                _ => {
                    (*dll_type) = DllActionTypeEnum_DAT_NONE;
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn On_Game_Over(mut glyphx_Player_id: u64, mut player_wins: bool) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        (*GameOver_259_get_mut()) = true;
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_GAME_OVER;
        new_event.GlyphXPlayerID = (glyphx_Player_id as i64);
        new_event.anon_7.GameOver.PlayerWins = player_wins;
        new_event.anon_7.GameOver.MovieName = ((*if player_wins {
            (&raw mut (*WinMovie_68_get_mut())
                as *mut [c_char; 512])
        } else {
            (&raw mut (*LoseMovie_69_get_mut())
                as *mut [c_char; 512])
        })
        .as_mut_ptr())
        .cast_const();
        new_event.anon_7.GameOver.AfterScoreMovieName = c"".as_ptr();
        new_event.anon_7.GameOver.Multiplayer = false;
        new_event.anon_7.GameOver.MultiPlayerTotalPlayers = 0;
        (unsafe { DLLExportClass::Calculate_Single_Player_Score(&mut new_event) });
        if player_wins {
            if (((*(*(*PlayerPtr_88_get_mut())).Class).House)
                == (anon_0_HOUSE_BAD as i32))
                && ((*Scenario_28_get_mut()) == (13_u32))
            {
                new_event.anon_7.GameOver.MovieName = c"".as_ptr();
                new_event.anon_7.GameOver.AfterScoreMovieName = c"NODFINAL".as_ptr();
            } else if (((*(*(*PlayerPtr_88_get_mut())).Class)
                .House)
                == (anon_0_HOUSE_GOOD as i32))
                && ((*Scenario_28_get_mut()) == (15_u32))
            {
                if (*TempleIoned_64_get_mut()) {
                    new_event.anon_7.GameOver.MovieName = c"GDIFINB".as_ptr();
                    new_event.anon_7.GameOver.AfterScoreMovieName = c"GDIEND2".as_ptr();
                } else {
                    new_event.anon_7.GameOver.MovieName = c"GDIFINA".as_ptr();
                    new_event.anon_7.GameOver.AfterScoreMovieName = c"GDIEND1".as_ptr();
                }
            }
        }
        if ((cnc_strcmp(new_event.anon_7.GameOver.MovieName, c"x".as_ptr())) == (0))
            || ((cnc_strcmp(new_event.anon_7.GameOver.MovieName, c"X".as_ptr())) == (0))
        {
            new_event.anon_7.GameOver.MovieName = c"".as_ptr();
        }
        new_event.anon_7.GameOver.MovieName2 =
            ((*WinMovie2_70_get_mut()).as_mut_ptr())
                .cast_const();
        if ((cnc_strcmp(new_event.anon_7.GameOver.MovieName2, c"x".as_ptr())) == (0))
            || ((cnc_strcmp(new_event.anon_7.GameOver.MovieName2, c"X".as_ptr())) == (0))
        {
            new_event.anon_7.GameOver.MovieName2 = c"".as_ptr();
        }
        new_event.anon_7.GameOver.MovieName3 =
            ((*WinMovie3_71_get_mut()).as_mut_ptr())
                .cast_const();
        if ((cnc_strcmp(new_event.anon_7.GameOver.MovieName3, c"x".as_ptr())) == (0))
            || ((cnc_strcmp(new_event.anon_7.GameOver.MovieName3, c"X".as_ptr())) == (0))
        {
            new_event.anon_7.GameOver.MovieName3 = c"".as_ptr();
        }
        new_event.anon_7.GameOver.MovieName4 =
            ((*WinMovie4_72_get_mut()).as_mut_ptr())
                .cast_const();
        if ((cnc_strcmp(new_event.anon_7.GameOver.MovieName4, c"x".as_ptr())) == (0))
            || ((cnc_strcmp(new_event.anon_7.GameOver.MovieName4, c"X".as_ptr())) == (0))
        {
            new_event.anon_7.GameOver.MovieName4 = c"".as_ptr();
        }
        new_event.anon_7.GameOver.SabotagedStructureType =
            (*SabotagedType_21_get_mut());
        new_event.anon_7.GameOver.TimerRemaining = -1_i32;
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn On_Multiplayer_Game_Over() {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        (*GameOver_259_get_mut()) = true;
        let mut event: EventCallbackStruct = std::mem::zeroed();
        event.EventType = EventCallbackType_CALLBACK_EVENT_GAME_OVER;
        event.anon_7.GameOver.Multiplayer = true;
        event.anon_7.GameOver.MultiPlayerTotalPlayers =
            (*MPlayerCount_37_get_mut());
        {
            let mut player_index: i32 = 0;
            'loop_: while ((player_index)
                < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*MPlayerHouses_46_get_mut())
                                [(player_index) as usize],
                        )
                    });
                    if !((player_ptr).is_null()) {
                        let mut house: i32 = (*(*player_ptr).Class).House;
                        let mut leadership: u32 = (unsafe {
                            let _units_lost: u32 = (*player_ptr).UnitsLost;
                            let _buildings_lost: u32 = (*player_ptr).BuildingsLost;
                            DLLExportClass::TD_Calculate_Leadership(
                                house,
                                _units_lost,
                                _buildings_lost,
                            )
                        });
                        let mut efficiency: u32 = (unsafe {
                            let _harvested_credits: u32 = (*player_ptr).HarvestedCredits;
                            let _initial_credits: u32 = ((*player_ptr).InitialCredits as u32);
                            let _available_credits: u32 = ((unsafe {
                                HouseClass::Available_Money(&raw const (*(player_ptr).cast_const()))
                            }) as u32);
                            DLLExportClass::TD_Calculate_Efficiency(
                                _harvested_credits,
                                _initial_credits,
                                _available_credits,
                            )
                        });
                        let mut total_score: u32 = (unsafe {
                            DLLExportClass::TD_Calculate_Score(
                                leadership,
                                efficiency,
                                (*BuildLevel_33_get_mut()),
                            )
                        });
                        let mut units_killed: i32 = 0;
                        let mut structures_killed: i32 = 0;
                        {
                            let mut house_index: u32 = 0_u32;
                            'loop__2: while ((house_index) < (anon_0_HOUSE_COUNT as u32)) {
                                'for_body_2: {
                                    units_killed = ((units_killed as u32).wrapping_add(
                                        (*player_ptr).UnitsKilled[(house_index) as usize],
                                    )) as i32;
                                    structures_killed = ((structures_killed as u32).wrapping_add(
                                        (*player_ptr).BuildingsKilled[(house_index) as usize],
                                    ))
                                        as i32;
                                }
                                house_index.postfix_inc();
                            }
                        }
                        let mut multi_player_data: GameOverMultiPlayerStatsStruct = std::mem::zeroed();
                        multi_player_data.GlyphXPlayerID = (unsafe {
                            DLLExportClass::Get_GlyphX_Player_ID((player_ptr).cast_const())
                        });
                        multi_player_data.IsHuman =
                            (((*player_ptr).IsHuman) || ((*player_ptr).WasHuman));
                        multi_player_data.WasHuman = (*player_ptr).WasHuman;
                        multi_player_data.IsWinner = !((*player_ptr).IsDefeated);
                        multi_player_data.Efficiency = (efficiency as i32);
                        multi_player_data.Score = (total_score as i32);
                        multi_player_data.ResourcesGathered =
                            ((*player_ptr).HarvestedCredits as i32);
                        multi_player_data.TotalUnitsKilled = units_killed;
                        multi_player_data.TotalStructuresKilled = structures_killed;
                        if ((player_index) < (8)) {
                            event.anon_7.GameOver.MultiPlayerPlayersData[(player_index) as usize] =
                                multi_player_data;
                        }
                    }
                }
                player_index.postfix_inc();
            }
        }
        {
            let mut player_index: i32 =
                (*MPlayerCount_37_get_mut());
            'loop_: while ((player_index) < (8)) {
                'for_body: {
                    {
                        let mut __tmp_8 = {
                            ((&mut event.anon_7.GameOver.MultiPlayerPlayersData
                                [(player_index) as usize]
                                as *mut GameOverMultiPlayerStatsStruct)
                                as *mut c_void)
                        };
                        let mut byte_0 = __tmp_8 as *mut u8;
                        for offset in 0..::std::mem::size_of::<GameOverMultiPlayerStatsStruct>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_8
                    };
                }
                player_index.postfix_inc();
            }
        }
        event.anon_7.GameOver.MovieName = c"".as_ptr();
        event.anon_7.GameOver.MovieName2 = c"".as_ptr();
        event.anon_7.GameOver.MovieName3 = c"".as_ptr();
        event.anon_7.GameOver.MovieName4 = c"".as_ptr();
        event.anon_7.GameOver.AfterScoreMovieName = c"".as_ptr();
        event.anon_7.GameOver.Leadership = 0;
        event.anon_7.GameOver.Efficiency = 0;
        event.anon_7.GameOver.Score = 0;
        event.anon_7.GameOver.NODKilled = 0;
        event.anon_7.GameOver.GDIKilled = 0;
        event.anon_7.GameOver.CiviliansKilled = 0;
        event.anon_7.GameOver.NODBuildingsDestroyed = 0;
        event.anon_7.GameOver.GDIBuildingsDestroyed = 0;
        event.anon_7.GameOver.CiviliansBuildingsDestroyed = 0;
        event.anon_7.GameOver.RemainingCredits = 0;
        event.anon_7.GameOver.SabotagedStructureType = 0;
        event.anon_7.GameOver.TimerRemaining = -1_i32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*MPlayerHouses_46_get_mut())
                                [(i) as usize],
                        )
                    });
                    if (!((player_ptr).is_null())) && (!((*player_ptr).IsDefeated)) {
                        event.GlyphXPlayerID = (unsafe {
                            DLLExportClass::Get_GlyphX_Player_ID((player_ptr).cast_const())
                        });
                        event.anon_7.GameOver.IsHuman = (*player_ptr).IsHuman;
                        event.anon_7.GameOver.PlayerWins = true;
                        event.anon_7.GameOver.RemainingCredits = (unsafe {
                            HouseClass::Available_Money(&raw const (*(player_ptr).cast_const()))
                        });
                        (unsafe {
                            (*EventCallback_257_get_mut())
                                .unwrap()(&event)
                        });
                    }
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*MPlayerHouses_46_get_mut())
                                [(i) as usize],
                        )
                    });
                    if ((!((player_ptr).is_null())) && ((*player_ptr).IsHuman))
                        && ((*player_ptr).IsDefeated)
                    {
                        event.GlyphXPlayerID = (unsafe {
                            DLLExportClass::Get_GlyphX_Player_ID((player_ptr).cast_const())
                        });
                        event.anon_7.GameOver.IsHuman = true;
                        event.anon_7.GameOver.PlayerWins = false;
                        event.anon_7.GameOver.RemainingCredits = (unsafe {
                            HouseClass::Available_Money(&raw const (*(player_ptr).cast_const()))
                        });
                        (unsafe {
                            (*EventCallback_257_get_mut())
                                .unwrap()(&event)
                        });
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn On_Message(
        mut player_ptr: *const HouseClass,
        mut message: *const c_char,
        mut timeout_seconds: f32,
        mut message_type: EventCallbackMessageEnum,
        mut message_id: i64,
    ) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        let mut p_msg: *const c_char = message;
        if ((message_id) != (-1_i32 as i64)) {
            if ((message_id) == (755_i64)) {
                p_msg = c"TEXT_LOW_POWER_MESSAGE_001".as_ptr();
            } else if ((message_id) == (756_i64)) {
                p_msg = c"TEXT_INSUFFICIENT_FUNDS_MESSAGE".as_ptr();
            }
        }
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_MESSAGE;
        new_event.anon_7.Message.Message = p_msg;
        new_event.anon_7.Message.TimeoutSeconds = timeout_seconds;
        new_event.anon_7.Message.MessageType = message_type;
        new_event.anon_7.Message.MessageParam1 = message_id;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn On_Achievement(
        mut player_ptr: *const HouseClass,
        mut achievement_type: *const c_char,
        mut achievement_reason: *const c_char,
    ) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_ACHIEVEMENT;
        new_event.anon_7.Achievement.AchievementType = achievement_type;
        new_event.anon_7.Achievement.AchievementReason = achievement_reason;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn On_Center_Camera(
        mut player_ptr: *const HouseClass,
        mut coord_x: i32,
        mut coord_y: i32,
    ) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_CENTER_CAMERA;
        new_event.anon_7.CenterCamera.CoordX = coord_x;
        new_event.anon_7.CenterCamera.CoordY = coord_y;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn On_Ping(mut player_ptr: *const HouseClass, mut coord: u32) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_PING;
        new_event.anon_7.Ping.CoordX = (unsafe { Coord_X_10(coord) });
        new_event.anon_7.Ping.CoordY = (unsafe { Coord_Y_11(coord) });
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn On_Debug_Output(mut debug_text: *const c_char) {
        if (*EventCallback_257_get_mut()).is_none() {
            return;
        }
        let mut new_event: EventCallbackStruct = std::mem::zeroed();
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_DEBUG_PRINT;
        new_event.anon_7.DebugPrint.PrintString = debug_text;
        (unsafe {
            (*EventCallback_257_get_mut()).unwrap()(&new_event)
        });
    }
pub unsafe fn Force_Human_Team_Wins(mut quitting_player_id: u64) {
        if ((*PlayerWins_18_get_mut())
            || (*PlayerLoses_19_get_mut()))
            || (*GameOver_259_get_mut())
        {
            return;
        }
        let mut winning_team: i32 = -1_i32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    if (((*GlyphxPlayerIDs_251_get_mut())
                        [(i) as usize])
                        != (quitting_player_id))
                    {
                        let mut house_type: i32 =
                            (*MPlayerHouses_46_get_mut())
                                [(i) as usize];
                        let mut house_class: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer(house_type) });
                        if ((!(house_class).is_null()) && ((*house_class).IsHuman))
                            && (!((*house_class).IsDefeated))
                        {
                            winning_team = (*MPlayerTeamIDs_270_get_mut())[(i) as usize];
                            break 'loop_;
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    let mut house_type: i32 =
                        (*MPlayerHouses_46_get_mut())
                            [(i) as usize];
                    let mut house_class: *mut HouseClass =
                        (unsafe { HouseClass::As_Pointer(house_type) });
                    if !(house_class).is_null() {
                        (*house_class).IsDefeated = (((*MPlayerTeamIDs_270_get_mut())[(i) as usize])
                            != (winning_team));
                    }
                }
                i.postfix_inc();
            }
        }
        (*PlayerWins_18_get_mut()) = true;
    }
pub unsafe fn DLL_Draw_Intercept(
        mut shape_number: i32,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut flags: i32,
        mut object: *mut ObjectClass,
        mut shape_file_name: *const c_char,
        mut override_owner: c_char,
        mut scale: i32,
    ) {
        let new_object: *mut CNCObjectStruct =
            &mut (*(*(*ObjectList_256_get_mut()))
                .Objects
                .as_mut_ptr()
                .add(
                    ((*TotalObjectCount_253_get_mut())
                        + (*CurrentDrawCount_252_get_mut()))
                        as usize,
                ));
        {
            let mut __tmp_10 = { ((new_object) as *mut c_void) };
            let mut byte_0 = __tmp_10 as *mut u8;
            for offset in 0..::std::mem::size_of::<CNCObjectStruct>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_10
        };
        (unsafe { DLLExportClass::Convert_Type((object).cast_const(), new_object) });
        if (((*new_object).Type as i32) == (DllObjectTypeEnum_UNKNOWN as i32)) {
            return;
        }
        let mut base_object: *mut CNCObjectStruct = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*CurrentDrawCount_252_get_mut()))
            {
                'for_body: {
                    let draw_object: *mut CNCObjectStruct =
                        &mut (*(*(*ObjectList_256_get_mut()))
                            .Objects
                            .as_mut_ptr()
                            .add(
                                ((*TotalObjectCount_253_get_mut()) + (i)) as usize,
                            ));
                    if (((*draw_object).CNCInternalObjectPointer)
                        == (object as *mut c_void))
                    {
                        base_object = (draw_object);
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        (*new_object).CNCInternalObjectPointer = (object as *mut c_void);
        (*new_object).OccupyListLength = 0;
        if ((*CurrentDrawCount_252_get_mut()) == (0)) {
            (*new_object).SortOrder =
                (((*ExportLayer_255_get_mut()) << (29))
                    + ((unsafe { ObjectClass::Sort_Y(&raw const (*(object).cast_const())) })
                        >> (3)));
        } else {
            (*new_object).SortOrder =
                (((*(*(*ObjectList_256_get_mut()))
                    .Objects
                    .as_mut_ptr()
                    .add(
                        (*TotalObjectCount_253_get_mut())
                            as usize,
                    ))
                .SortOrder)
                    + (*CurrentDrawCount_252_get_mut()));
        }
        (unsafe {
            cnc_strncpy(
                (*new_object).TypeName.as_mut_ptr(),
                (*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) })).IniName,
                16_usize,
            )
        });
        if !((shape_file_name).is_null()) {
            (unsafe {
                cnc_strncpy(
                    (*new_object).AssetName.as_mut_ptr(),
                    shape_file_name,
                    16_usize,
                )
            });
        } else {
            (unsafe {
                cnc_strncpy(
                    (*new_object).AssetName.as_mut_ptr(),
                    (*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) }))
                        .IniName,
                    16_usize,
                )
            });
        }
        (*new_object).TypeName[((16) - (1)) as usize] = (0 as c_char);
        (*new_object).AssetName[((16) - (1)) as usize] = (0 as c_char);
        (*new_object).Owner = if ((!((base_object).is_null()))
            && ((override_owner as i32) != (anon_0_HOUSE_NONE as i32)))
        {
            override_owner
        } else {
            ((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) }) as c_char)
        };
        let mut owner_house: *mut HouseClass = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    TFixedIHeapClass_HouseClass_::Count(
                        &raw const (*Houses_105_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe {
                        TFixedIHeapClass_HouseClass_::Ptr(
                            &raw mut (*Houses_105_get_mut()),
                            i,
                        )
                    });
                    if (!((hptr).is_null()))
                        && (((*(*hptr).Class).House) == ((*new_object).Owner as i32))
                    {
                        owner_house = hptr;
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        (*new_object).RemapColor = (if (!((owner_house).is_null())) {
            ((*owner_house).RemapColor as i32)
        } else {
            -1_i32
        } as c_char);
        if (base_object).is_null() {
            let root_object: *mut CNCObjectStruct =
                &mut (*(*(*ObjectList_256_get_mut()))
                    .Objects
                    .as_mut_ptr()
                    .add(
                        (*TotalObjectCount_253_get_mut())
                            as usize,
                    ));
            if (((*new_object).Type as i32) == (DllObjectTypeEnum_BUILDING as i32)) {
                let mut building: *mut BuildingClass = (object as *mut BuildingClass);
                if (((*building).BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)) {
                    (unsafe {
                        cnc_strncat(
                            (*new_object).AssetName.as_mut_ptr(),
                            c"MAKE".as_ptr(),
                            16_usize,
                        )
                    });
                    (*new_object).AssetName[((16) - (1)) as usize] = (0 as c_char);
                }
                let mut building_type: *const BuildingTypeClass = ((*building).Class).cast_const();
                let mut occupy_list: *const i16 =
                    (unsafe { BuildingTypeClass::Occupy_List(&raw const (*(building_type as *const BuildingTypeClass)), false) });
                if !(occupy_list).is_null() {
                    'loop_: while (((*occupy_list) as i32) != (32767))
                        && (((*new_object).OccupyListLength) < (36))
                    {
                        (*new_object).OccupyList[((*new_object).OccupyListLength) as usize] =
                            (*occupy_list);
                        { let mut __packed_v = (*new_object).OccupyListLength; let __packed_old = __packed_v.postfix_inc(); (*new_object).OccupyListLength = __packed_v; __packed_old };
                        occupy_list.postfix_inc();
                    }
                }
            }
            let mut coord: u32 =
                (unsafe { ObjectClass::Render_Coord(&raw const (*(object).cast_const())) });
            let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
            let mut dimx: i32 = 0_i32;
            let mut dimy: i32 = 0_i32;
            (unsafe {
                ObjectTypeClass::Dimensions(
                    &raw const (*(unsafe {
                        ObjectClass::Class_Of(&raw const (*(object).cast_const()))
                    })),
                    &mut dimx,
                    &mut dimy,
                )
            });
            let mut sim_lepton_x: i16 = 0_i16;
            let mut sim_lepton_y: i16 = 0_i16;
            if (((*new_object).Type as i32) == (DllObjectTypeEnum_UNIT as i32)) {
                sim_lepton_x = ((*(object as *mut DriveClass)).SimLeptonX as i16);
                sim_lepton_y = ((*(object as *mut DriveClass)).SimLeptonY as i16);
            }
            (*new_object).PositionX = x;
            (*new_object).PositionY = y;
            (*new_object).Width = width;
            (*new_object).Height = height;
            (*new_object).Altitude = 0;
            (*new_object).DrawFlags = flags;
            (*new_object).SubObject = (0 as c_char);
            (*new_object).ShapeIndex = (shape_number as u16);
            (*new_object).IsTheaterSpecific =
                (*IsTheaterShape_63_get_mut());
            (*new_object).Scale = scale;
            (*new_object).Rotation = 0_u8;
            (*new_object).FlashingFlags = 0_u32;
            (*new_object).Cloak = (if ((*CurrentDrawCount_252_get_mut()) > (0))
            {
                ((*root_object).Cloak as i32)
            } else {
                (CloakType_UNCLOAKED as i32)
            } as u8);
            (*new_object).VisibleFlags =
                (*VISIBLE_FLAGS_ALL_6_get_mut());
            (*new_object).SpiedByFlags = 0_u32;
            (*new_object).SortOrder =
                (*SortOrder_254_get_mut()).postfix_inc();
            (*new_object).IsSelectable =
                (*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) }))
                    .IsSelectable;
            (*new_object).IsSelectedMask = ((*object).IsSelectedMask as u32);
            (*new_object).MaxStrength =
                ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) }))
                    .MaxStrength as i16);
            (*new_object).Strength = (*object).Strength;
            (*new_object).CellX = (if ((*CurrentDrawCount_252_get_mut()) > (0))
            {
                ((*root_object).CellX as i32)
            } else {
                (unsafe { Cell_X_12(cell) })
            } as u16);
            (*new_object).CellY = (if ((*CurrentDrawCount_252_get_mut()) > (0))
            {
                ((*root_object).CellY as i32)
            } else {
                (unsafe { Cell_Y_13(cell) })
            } as u16);
            (*new_object).CenterCoordX = ((unsafe {
                Coord_X_10(
                    (unsafe { ObjectClass::Center_Coord(&raw const (*(object).cast_const())) }),
                )
            }) as u16);
            (*new_object).CenterCoordY = ((unsafe {
                Coord_Y_11(
                    (unsafe { ObjectClass::Center_Coord(&raw const (*(object).cast_const())) }),
                )
            }) as u16);
            (*new_object).DimensionX = (dimx as u8);
            (*new_object).DimensionY = (dimy as u8);
            (*new_object).SimLeptonX =
                if ((*CurrentDrawCount_252_get_mut()) > (0)) {
                    (*root_object).SimLeptonX
                } else {
                    sim_lepton_x
                };
            (*new_object).SimLeptonY =
                if ((*CurrentDrawCount_252_get_mut()) > (0)) {
                    (*root_object).SimLeptonY
                } else {
                    sim_lepton_y
                };
            (*new_object).BaseObjectID =
                if (((*CurrentDrawCount_252_get_mut()) > (0))
                    && (((*root_object).Type as i32) != (DllObjectTypeEnum_BUILDING as i32)))
                {
                    (*root_object).ID
                } else {
                    0
                };
            (*new_object).BaseObjectType =
                if (((*CurrentDrawCount_252_get_mut()) > (0))
                    && (((*root_object).Type as i32) != (DllObjectTypeEnum_BUILDING as i32)))
                {
                    (*root_object).Type
                } else {
                    DllObjectTypeEnum_UNKNOWN
                };
            (*new_object).NumLines = 0;
            (*new_object).RecentlyCreated = (*object).IsRecentlyCreated;
            (*new_object).NumPips = 0;
            (*new_object).MaxPips = 0;
            (*new_object).CanDemolish =
                (unsafe { ObjectClass::Can_Demolish(&raw const (*(object).cast_const())) });
            (*new_object).CanDemolishUnit =
                (unsafe { ObjectClass::Can_Demolish_Unit(&raw const (*(object).cast_const())) });
            (*new_object).CanRepair =
                (unsafe { ObjectClass::Can_Repair(&raw const (*(object).cast_const())) });
            {
                let mut __tmp_11 = { ((*new_object).CanMove.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_11 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_11
            };
            {
                let mut __tmp_12 = { ((*new_object).CanFire.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_12 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_12
            };
            {
                let mut __tmp_13 =
                    { ((*new_object).ActionWithSelected.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_13 as *mut u8;
                for offset in 0..::std::mem::size_of::<[DllActionTypeEnum; 32]>() {
                    *byte_0.offset(offset as isize) = (DllActionTypeEnum_DAT_NONE as i32) as u8;
                }
                __tmp_13
            };
            let mut old_player_ptr: *mut HouseClass =
                (*PlayerPtr_88_get_mut());
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TFixedIHeapClass_HouseClass_::Count(
                            &raw const (*Houses_105_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe {
                            TFixedIHeapClass_HouseClass_::Ptr(
                                &raw mut (*Houses_105_get_mut()),
                                i,
                            )
                        });
                        if ((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman) {
                            let mut house: i32 = (*(*hptr).Class).House;
                            let selected_objects: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                                SelectedObjectsType::Raw(
                                    &raw mut (*CurrentObject_109_get_mut()),
                                    house,
                                )
                            });
                            if ((unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::Count(
                                    &raw const (*(selected_objects as *const DynamicVectorClass_ObjectClass_ptr_)),
                                )
                            }) > (0))
                            {
                                (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(hptr) });
                                (unsafe {
                                    let _type_: ActionType = (unsafe {
                                        Best_Object_Action_195(selected_objects, object)
                                    });
                                    let _object: *mut ObjectClass = if ((unsafe {
                                        DynamicVectorClass_ObjectClass_ptr_::Count(
                                            &raw const (*(selected_objects as *const DynamicVectorClass_ObjectClass_ptr_)),
                                        )
                                    }) == (1))
                                    {
                                        (*(unsafe {
                                            DynamicVectorClass_ObjectClass_ptr_::operator_index_2(
                                                &raw mut (*(selected_objects as *mut DynamicVectorClass_ObjectClass_ptr_)),
                                                0,
                                            )
                                        }))
                                    } else {
                                        std::ptr::null_mut()
                                    };
                                    let _target: u16 = (unsafe {
                                        ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                    });
                                    DLLExportClass::Convert_Action_Type(
                                        _type_,
                                        _object,
                                        _target,
                                        &mut (*new_object).ActionWithSelected[(house) as usize],
                                    )
                                });
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(old_player_ptr) });
            let mut what_is_object: RTTIType = (unsafe { (*(object).cast_const()).What_Am_I() });
            (*new_object).IsRepairing = false;
            (*new_object).IsDumping = false;
            (*new_object).IsALoaner = false;
            (*new_object).IsFactory = false;
            (*new_object).IsPrimaryFactory = false;
            (*new_object).IsAntiGround = false;
            (*new_object).IsAntiAircraft = false;
            (*new_object).IsSubSurface = false;
            (*new_object).IsNominal = false;
            (*new_object).IsDog = false;
            (*new_object).IsIronCurtain = false;
            (*new_object).IsInFormation = false;
            (*new_object).IsFake = false;
            (*new_object).ProductionAssetName[(0) as usize] = ('\0' as c_char);
            (*new_object).OverrideDisplayName =
                (&[(0 as c_char), (0 as c_char)]).as_ptr();
            let mut is_building: bool =
                ((what_is_object as i32) == (RTTIType_RTTI_BUILDING as i32));
            if is_building {
                let mut building: *mut BuildingClass = (object as *mut BuildingClass);
                (*new_object).IsRepairing = (*building).IsRepairing;
                (*new_object).IsFactory = (*(*building).Class).IsFactory;
                (*new_object).IsPrimaryFactory = (*building).IsLeader;
            }
            if (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }) {
                let mut techno_object: *mut TechnoClass = (object as *mut TechnoClass);
                let mut ttype: *const TechnoTypeClass = (unsafe {
                    TechnoClass::Techno_Type_Class(&raw const (*(techno_object).cast_const()))
                });
                (*new_object).MaxSpeed = ((*ttype).MaxSpeed as u8);
                (*new_object).IsALoaner = (*techno_object).IsALoaner;
                (*new_object).IsNominal = (*ttype).IsNominal;
                (*new_object).MaxPips = (unsafe { TechnoTypeClass::Max_Pips(&raw const (*(ttype as *const TechnoTypeClass))) });
                (*new_object).IsAntiGround =
                    (((*ttype).Primary as i32) != (WeaponType_WEAPON_NONE as i32));
                (*new_object).IsAntiAircraft = ((((*ttype).Primary as i32)
                    != (WeaponType_WEAPON_NONE as i32))
                    && (((*Weapons_86_get_mut())
                        [((*ttype).Primary) as usize]
                        .Fires as i32)
                        != (BulletType_BULLET_NONE as i32)))
                    && ((*(unsafe {
                        BulletTypeClass::As_Reference(
                            (*Weapons_86_get_mut())
                                [((*ttype).Primary) as usize]
                                .Fires,
                        )
                    }))
                    .IsAntiAircraft);
                let mut old_player_ptr: *mut HouseClass =
                    (*PlayerPtr_88_get_mut());
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            TFixedIHeapClass_HouseClass_::Count(
                                &raw const (*Houses_105_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut hptr: *mut HouseClass = (unsafe {
                                TFixedIHeapClass_HouseClass_::Ptr(
                                    &raw mut (*Houses_105_get_mut()),
                                    i,
                                )
                            });
                            if ((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman) {
                                (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(hptr) });
                                let mut house: i32 = (*(*hptr).Class).House;
                                (*new_object).CanMove[(house) as usize] = (unsafe {
                                    ObjectClass::Can_Player_Move(&raw const (*(techno_object as *const ObjectClass)))
                                });
                                (*new_object).CanFire[(house) as usize] = (unsafe {
                                    ObjectClass::Can_Player_Fire(&raw const (*(techno_object as *const ObjectClass)))
                                });
                            }
                        }
                        i.prefix_inc();
                    }
                }
                (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(old_player_ptr) });
            }
            (*new_object).ControlGroup = ((-1_i32) as u8);
            (*new_object).CanPlaceBombs = false;
            let mut is_infantry: bool =
                ((what_is_object as i32) == (RTTIType_RTTI_INFANTRY as i32));
            if is_infantry {
                let mut infantry: *mut InfantryClass = (object as *mut InfantryClass);
                (*new_object).ControlGroup = ((*infantry).Group as u8);
                (*new_object).CanPlaceBombs =
                    (((*(*infantry).Class).Type) == (anon_2_INFANTRY_RAMBO as i32));
            }
            (*new_object).CanHarvest = false;
            let mut is_unit: bool = ((what_is_object as i32) == (RTTIType_RTTI_UNIT as i32));
            if is_unit {
                let mut unit: *mut UnitClass = (object as *mut UnitClass);
                if (((*(*unit).Class).Type) == (anon_3_UNIT_HARVESTER as i32)) {
                    (*new_object).CanHarvest = true;
                }
                (*new_object).ControlGroup = ((*unit).Group as u8);
            }
            (*new_object).IsFixedWingedAircraft = false;
            let mut is_aircraft: bool =
                ((what_is_object as i32) == (RTTIType_RTTI_AIRCRAFT as i32));
            if is_aircraft {
                let mut aircraft: *mut AircraftClass = (object as *mut AircraftClass);
                (*new_object).Altitude = (unsafe { Pixel_To_Lepton_74((*aircraft).Altitude) });
                (*new_object).IsFixedWingedAircraft = (*(*aircraft).Class).IsFixedWing;
                (*new_object).ControlGroup = ((*aircraft).Group as u8);
            }
            'switch: {
                match { (what_is_object as i32) } {
                    __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                        || __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                        || __v == (RTTIType_RTTI_UNIT as i32)
                        || __v == (RTTIType_RTTI_UNITTYPE as i32)
                        || __v == (RTTIType_RTTI_AIRCRAFT as i32)
                        || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                        || __v == (RTTIType_RTTI_BUILDING as i32)
                        || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                    {
                        {
                            let mut techno_object: *mut TechnoClass = (object as *mut TechnoClass);
                            (*new_object).FlashingFlags = (unsafe {
                                TechnoClass::Get_Flashing_Flags(
                                    &raw const (*(techno_object).cast_const()),
                                )
                            });
                            (*new_object).Cloak = ((*techno_object).Cloak as u8);
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                        {
                            let mut anim_object: *mut AnimClass = (object as *mut AnimClass);
                            (*new_object).VisibleFlags = (unsafe {
                                AnimClass::Get_Visible_Flags(
                                    &raw const (*(anim_object).cast_const()),
                                )
                            });
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            (*new_object).MaxStrength = 0_i16;
            (*new_object).MaxSpeed = 0_u8;
            (*new_object).Strength = 0_i16;
            (*new_object).CellX = (*base_object).CellX;
            (*new_object).CellY = (*base_object).CellY;
            (*new_object).CenterCoordX = (*base_object).CenterCoordX;
            (*new_object).CenterCoordY = (*base_object).CenterCoordY;
            (*new_object).DimensionX = (*base_object).DimensionX;
            (*new_object).DimensionY = (*base_object).DimensionY;
            (*new_object).IsSelectable = false;
            (*new_object).IsSelectedMask = 0_u32;
            (*new_object).SimLeptonX = (*base_object).SimLeptonX;
            (*new_object).SimLeptonY = (*base_object).SimLeptonY;
            (*new_object).PositionX = x;
            (*new_object).PositionY = y;
            (*new_object).Width = width;
            (*new_object).Height = height;
            (*new_object).Altitude = (*base_object).Altitude;
            (*new_object).DrawFlags = flags;
            (*new_object).ShapeIndex = (shape_number as u16);
            (*new_object).IsTheaterSpecific =
                (*IsTheaterShape_63_get_mut());
            (*new_object).Scale = scale;
            (*new_object).Rotation = 0_u8;
            (*new_object).SubObject =
                ((*CurrentDrawCount_252_get_mut())
                    as c_char);
            (*new_object).BaseObjectID = (*base_object).ID;
            (*new_object).BaseObjectType = (*base_object).Type;
            (*new_object).FlashingFlags = (*base_object).FlashingFlags;
            (*new_object).Cloak = (*base_object).Cloak;
            (*new_object).OccupyListLength = 0;
            (*new_object).NumPips = 0;
            (*new_object).MaxPips = 0;
            (*new_object).IsRepairing = false;
            (*new_object).IsDumping = false;
            (*new_object).IsALoaner = (*base_object).IsALoaner;
            (*new_object).NumLines = 0;
            (*new_object).CanDemolish = (*base_object).CanDemolish;
            (*new_object).CanDemolishUnit = (*base_object).CanDemolishUnit;
            (*new_object).CanRepair = (*base_object).CanRepair;
            (*new_object).RecentlyCreated = (*base_object).RecentlyCreated;
            (*new_object).IsFactory = (*base_object).IsFactory;
            (*new_object).IsPrimaryFactory = (*base_object).IsPrimaryFactory;
            (*new_object).IsAntiGround = (*base_object).IsAntiGround;
            (*new_object).IsAntiAircraft = (*base_object).IsAntiAircraft;
            (*new_object).IsSubSurface = (*base_object).IsSubSurface;
            (*new_object).IsNominal = (*base_object).IsNominal;
            (*new_object).IsDog = (*base_object).IsDog;
            (*new_object).IsIronCurtain = (*base_object).IsIronCurtain;
            (*new_object).IsInFormation = false;
            (*new_object).CanHarvest = (*base_object).CanHarvest;
            (*new_object).CanPlaceBombs = (*base_object).CanPlaceBombs;
            (*new_object).ControlGroup = (*base_object).ControlGroup;
            (*new_object).VisibleFlags = (*base_object).VisibleFlags;
            (*new_object).SpiedByFlags = (*base_object).SpiedByFlags;
            (*new_object).IsFixedWingedAircraft = (*base_object).IsFixedWingedAircraft;
            (*new_object).IsFake = (*base_object).IsFake;
            (*new_object).ProductionAssetName[(0) as usize] = ('\0' as c_char);
            (*new_object).OverrideDisplayName =
                (&[(0 as c_char), (0 as c_char)]).as_ptr();
            {
                let mut __tmp_14 = { ((*new_object).CanMove.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_14 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_14
            };
            {
                let mut __tmp_15 = { ((*new_object).CanFire.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_15 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_15
            };
            {
                let mut __tmp_16 =
                    { ((*new_object).ActionWithSelected.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_16 as *mut u8;
                for offset in 0..::std::mem::size_of::<[DllActionTypeEnum; 32]>() {
                    *byte_0.offset(offset as isize) = (DllActionTypeEnum_DAT_NONE as i32) as u8;
                }
                __tmp_16
            };
        }
        (*CurrentDrawCount_252_get_mut()).postfix_inc();
    }
pub unsafe fn DLL_Draw_Pip_Intercept(mut object: *const ObjectClass, mut pip: i32) {
        let mut base_object: *mut CNCObjectStruct = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*CurrentDrawCount_252_get_mut()))
            {
                'for_body: {
                    let draw_object: *mut CNCObjectStruct =
                        &mut (*(*(*ObjectList_256_get_mut()))
                            .Objects
                            .as_mut_ptr()
                            .add(
                                ((*TotalObjectCount_253_get_mut()) + (i)) as usize,
                            ));
                    if ((((*draw_object).CNCInternalObjectPointer).cast_const())
                        == (object as *const c_void))
                    {
                        base_object = (draw_object);
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        if (!((base_object).is_null())) && (((*base_object).NumPips) < (18)) {
            (*base_object).Pips[((*base_object).NumPips) as usize] = pip;
            { let mut __packed_v = (*base_object).NumPips; let __packed_old = __packed_v.postfix_inc(); (*base_object).NumPips = __packed_v; __packed_old };
            (*base_object).MaxPips = (unsafe {
                let _a: i32 = (*base_object).MaxPips;
                let _b: i32 = (*base_object).NumPips;
                dll_max_247(_a, _b)
            });
        }
    }
pub unsafe fn DLL_Draw_Line_Intercept(
        mut x: i32,
        mut y: i32,
        mut x1: i32,
        mut y1: i32,
        mut color: u8,
        mut frame: i32,
    ) {
        let root_object: *mut CNCObjectStruct =
            &mut (*(*(*ObjectList_256_get_mut()))
                .Objects
                .as_mut_ptr()
                .add(
                    (*TotalObjectCount_253_get_mut()) as usize,
                ));
        if (((*root_object).NumLines) < (3)) {
            (*root_object).Lines[((*root_object).NumLines) as usize].X = x;
            (*root_object).Lines[((*root_object).NumLines) as usize].Y = y;
            (*root_object).Lines[((*root_object).NumLines) as usize].X1 = x1;
            (*root_object).Lines[((*root_object).NumLines) as usize].Y1 = y1;
            (*root_object).Lines[((*root_object).NumLines) as usize].Frame = frame;
            (*root_object).Lines[((*root_object).NumLines) as usize].Color = color;
            (*SortOrder_254_get_mut()).postfix_inc();
            { let mut __packed_v = (*root_object).NumLines; let __packed_old = __packed_v.postfix_inc(); (*root_object).NumLines = __packed_v; __packed_old };
        }
    }
pub unsafe fn Get_Layer_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        player_id;
        let mut got_state: bool = false;
        (*ObjectList_256_get_mut()) =
            (buffer_in as *mut CNCObjectListStruct);
        (*TotalObjectCount_253_get_mut()) = 0;
        let mut map_cell_x: i32 = (*Map_91_get_mut()).MapCellX;
        let mut map_cell_y: i32 = (*Map_91_get_mut()).MapCellY;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
        }
        (*SortOrder_254_get_mut()) = 0;
        {
            let mut layer: i32 = 0;
            'loop_: while ((layer) < (3)) {
                'for_body: {
                    (*ExportLayer_255_get_mut()) = layer;
                    {
                        let mut index: i32 = 0;
                        'loop__3: while ((index)
                            < (unsafe {
                                MapLayerStub::Count(
                                    &raw const (*Map_91_get_mut())
                                    .Layer[(layer) as usize],
                                )
                            }))
                        {
                            'for_body_3: {
                                let mut object: *mut ObjectClass = (unsafe {
                                    MapLayerStub::operator_index(
                                        &raw const (*Map_91_get_mut())
                                        .Layer[(layer) as usize],
                                        index,
                                    )
                                });
                                if (*object).IsActive {
                                    let mut memory_needed: u32 =
                                        (::std::mem::size_of::<CNCObjectListStruct>() as u32);
                                    memory_needed = ((memory_needed as usize).wrapping_add(
                                        (((*TotalObjectCount_253_get_mut()) + (10))
                                            as usize)
                                            .wrapping_mul(
                                                (::std::mem::size_of::<CNCObjectStruct>() as usize),
                                            ),
                                    )) as u32;
                                    if ((memory_needed) >= (buffer_size)) {
                                        return false;
                                    }
                                    if (unsafe {
                                        ObjectClass::Is_Techno(&raw const (*(object).cast_const()))
                                    }) {
                                        let mut techno_object: *mut TechnoClass =
                                            (object as *mut TechnoClass);
                                        let mut contact_object: *mut TechnoClass = if (unsafe {
                                            TechnoClass::In_Radio_Contact(
                                                &raw const (*(techno_object).cast_const()),
                                            )
                                        }) {
                                            (unsafe {
                                                TechnoClass::Contact_With_Whom(
                                                    &raw const (*(techno_object).cast_const()),
                                                )
                                            })
                                        } else {
                                            std::ptr::null_mut()
                                        };
                                        if (((!((contact_object).is_null()))
                                            && (((unsafe { (*contact_object).What_Am_I() })
                                                as i32)
                                                == (RTTIType_RTTI_BUILDING as i32)))
                                            && ((*contact_object).IsTethered))
                                            && (unsafe {
                                                BuildingClass::operator_eq(
                                                    &raw const (*(contact_object
                                                        as *mut BuildingClass)),
                                                    (anon_1_STRUCT_WEAP as i32),
                                                )
                                            })
                                        {
                                            break 'for_body_3;
                                        }
                                    }
                                    if ((*Debug_Map_60_get_mut()) || (*Debug_Unshroud_58_get_mut())) || (((*object).IsDown) && (!((*object).IsInLimbo)))
                                    {
                                        let mut x: i32 = 0_i32;
                                        let mut y: i32 = 0_i32;
                                        (unsafe {
                                            MapClass::Coord_To_Pixel(
                                                &raw mut (*Map_91_get_mut()),
                                                (unsafe {
                                                    ObjectClass::Render_Coord(
                                                        &raw const (*(object).cast_const()),
                                                    )
                                                }),
                                                &mut x,
                                                &mut y,
                                            )
                                        });
                                        (*CurrentDrawCount_252_get_mut()) = 0;
                                        (unsafe {
                                            ObjectClass::Draw_It(
                                                &raw mut (*(object as *mut ObjectClass)),
                                                x,
                                                y,
                                                WindowNumberType_WINDOW_VIRTUAL,
                                            )
                                        });
                                        {
                                            let mut i: i32 = 1;
                                            'loop__4: while ((i)
                                                < (*CurrentDrawCount_252_get_mut()))
                                            {
                                                'for_body_4: {
                                                    let sub_object : *mut CNCObjectStruct = & mut ( * ( * (*ObjectList_256_get_mut()) ) . Objects .as_mut_ptr() .add ( ( ( ( (*TotalObjectCount_253_get_mut()) ) + ( i ) ) ) as usize ) ) ;
                                                    if !((*sub_object).SubObject != 0) {
                                                        break 'for_body_4;
                                                    };
                                                    if ((((*sub_object).DrawFlags)
                                                        & (*shadow_flags_319_get_mut()))
                                                        == (*shadow_flags_319_get_mut()))
                                                        || ((cnc_strncmp(
                                                            ((*sub_object).AssetName.as_mut_ptr())
                                                                .cast_const(),
                                                            c"WAKE".as_ptr(),
                                                            16_usize,
                                                        )) == (0))
                                                    {
                                                        if ((cnc_strncmp(
                                                            ((*sub_object).AssetName.as_mut_ptr())
                                                                .cast_const(),
                                                            c"RROTOR".as_ptr(),
                                                            16_usize,
                                                        )) != (0))
                                                            && ((cnc_strncmp(
                                                                ((*sub_object)
                                                                    .AssetName
                                                                    .as_mut_ptr())
                                                                .cast_const(),
                                                                c"LROTOR".as_ptr(),
                                                                16_usize,
                                                            )) != (0))
                                                        {
                                                            {
                                                                let mut j: i32 = ((i) - (1));
                                                                'loop__5: while ((j) >= (0)) {
                                                                    'for_body_5: {
                                                                        let mut base_object : *mut CNCObjectStruct = & mut ( * ( * (*ObjectList_256_get_mut()) ) . Objects .as_mut_ptr() .add ( ( ( ( (*TotalObjectCount_253_get_mut()) ) + ( j ) ) ) as usize ) ) ;
                                                                        if ( ! ( ( ( * base_object ) . SubObject != 0 ) ) ) && ( ( ( ( ( * base_object ) . CNCInternalObjectPointer ) == ( ( * sub_object ) . CNCInternalObjectPointer ) ) ) ) { let mut sort_order : i32 = ( * base_object ) . SortOrder ;
;
;
( * base_object ) . SortOrder = ( * sub_object ) . SortOrder ;
( * sub_object ) . SortOrder = sort_order ;
break 'loop__5 ;
}
                                                                    }
                                                                    j.prefix_dec();
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        (*TotalObjectCount_253_get_mut()) += (*CurrentDrawCount_252_get_mut());
                                    }
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                layer.postfix_inc();
            }
        }
        (*(*ObjectList_256_get_mut())).Count =
            (*TotalObjectCount_253_get_mut());
        if ((*(*ObjectList_256_get_mut())).Count != 0) {
            (*_export_count_318_get_mut()).postfix_inc();
            return true;
        }
        return false;
    }
pub unsafe fn Convert_Type(mut object: *const ObjectClass, object_out: *mut CNCObjectStruct) {
        (*object_out).Type = DllObjectTypeEnum_UNKNOWN;
        (*object_out).ID = -1_i32;
        if (object).is_null() {
            return;
        }
        let mut type_: RTTIType = (unsafe { (*object).What_Am_I() });
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_INFANTRY;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_InfantryClass_::ID(
                            &raw mut (*Infantry_101_get_mut()),
                            (object as *mut InfantryClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_UNIT;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_UnitClass_::ID(
                            &raw mut (*Units_99_get_mut()),
                            (object as *mut UnitClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_AIRCRAFT;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_AircraftClass_::ID(
                            &raw mut (*Aircraft_104_get_mut()),
                            (object as *mut AircraftClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_BUILDING;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_BuildingClass_::ID(
                            &raw mut (*Buildings_102_get_mut()),
                            (object as *mut BuildingClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_BULLET;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_BulletClass_::ID(
                            &raw mut (*Bullets_106_get_mut()),
                            (object as *mut BulletClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_ANIM;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_AnimClass_::ID(
                            &raw mut (*Anims_103_get_mut()),
                            (object as *mut AnimClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_SMUDGE as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_SMUDGE;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_SmudgeClass_::ID(
                            &raw mut (*Smudges_107_get_mut()),
                            (object as *mut SmudgeClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_TERRAIN;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_TerrainClass_::ID(
                            &raw mut (*Terrains_108_get_mut()),
                            (object as *mut TerrainClass),
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Get_Sidebar_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut sidebar: *mut CNCSidebarStruct = (buffer_in as *mut CNCSidebarStruct);
        let mut memory_needed: u32 = (::std::mem::size_of::<CNCSidebarStruct>() as u32);
        let mut entry_index: i32 = 0;
        (*sidebar).Credits = 0;
        (*sidebar).CreditsCounter = 0;
        (*sidebar).Tiberium = 0;
        (*sidebar).MaxTiberium = 0;
        (*sidebar).PowerProduced = 0;
        (*sidebar).PowerDrained = 0;
        (*sidebar).RepairBtnEnabled = false;
        (*sidebar).SellBtnEnabled = false;
        (*sidebar).RadarMapActive = false;
        (*sidebar).MissionTimer = -1_i32;
        (*sidebar).UnitsKilled = 0_u32;
        (*sidebar).BuildingsKilled = 0_u32;
        (*sidebar).UnitsLost = 0_u32;
        (*sidebar).BuildingsLost = 0_u32;
        (*sidebar).TotalHarvestedCredits = 0_u32;
        if !(*PlayerPtr_88_get_mut()).is_null() {
            (*sidebar).Credits =
                (*(*PlayerPtr_88_get_mut())).Credits;
            (*sidebar).CreditsCounter =
                (*(*PlayerPtr_88_get_mut()))
                    .VisibleCredits
                    .Current;
            (*sidebar).Tiberium =
                (*(*PlayerPtr_88_get_mut())).Tiberium;
            (*sidebar).MaxTiberium =
                (*(*PlayerPtr_88_get_mut())).Capacity;
            (*sidebar).PowerProduced =
                (*(*PlayerPtr_88_get_mut())).Power;
            (*sidebar).PowerDrained =
                (*(*PlayerPtr_88_get_mut())).Drain;
            (*sidebar).RepairBtnEnabled =
                (((*(*PlayerPtr_88_get_mut())).BScan) > (0));
            (*sidebar).SellBtnEnabled =
                (((*(*PlayerPtr_88_get_mut())).BScan) > (0));
            (*sidebar).RadarMapActive =
                (((*(*PlayerPtr_88_get_mut())).Radar)
                    == (RadarEnum_RADAR_ON as i32));
            if !((*(*PlayerPtr_88_get_mut()))
                .DestroyedBuildings)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            UnitTrackerClass::Get_Unit_Count(
                                &raw const (*((*(*PlayerPtr_88_get_mut()))
                                .DestroyedBuildings)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = (unsafe {
                                UnitTrackerClass::Get_Unit_Total(
                                    &raw const (*((*(*PlayerPtr_88_get_mut()))
                                    .DestroyedBuildings)
                                        .cast_const()),
                                    index,
                                )
                            });
                            (*sidebar).BuildingsKilled =
                                ((*sidebar).BuildingsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if !((*(*PlayerPtr_88_get_mut()))
                .DestroyedInfantry)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            UnitTrackerClass::Get_Unit_Count(
                                &raw const (*((*(*PlayerPtr_88_get_mut()))
                                .DestroyedInfantry)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = (unsafe {
                                UnitTrackerClass::Get_Unit_Total(
                                    &raw const (*((*(*PlayerPtr_88_get_mut()))
                                    .DestroyedInfantry)
                                        .cast_const()),
                                    index,
                                )
                            });
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if !((*(*PlayerPtr_88_get_mut())).DestroyedUnits)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            UnitTrackerClass::Get_Unit_Count(
                                &raw const (*((*(*PlayerPtr_88_get_mut()))
                                .DestroyedUnits)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = (unsafe {
                                UnitTrackerClass::Get_Unit_Total(
                                    &raw const (*((*(*PlayerPtr_88_get_mut()))
                                    .DestroyedUnits)
                                        .cast_const()),
                                    index,
                                )
                            });
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if !((*(*PlayerPtr_88_get_mut()))
                .DestroyedAircraft)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            UnitTrackerClass::Get_Unit_Count(
                                &raw const (*((*(*PlayerPtr_88_get_mut()))
                                .DestroyedAircraft)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = (unsafe {
                                UnitTrackerClass::Get_Unit_Total(
                                    &raw const (*((*(*PlayerPtr_88_get_mut()))
                                    .DestroyedAircraft)
                                        .cast_const()),
                                    index,
                                )
                            });
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if (((*sidebar).BuildingsKilled) == (0_u32)) {
                {
                    let mut house_index: u32 = 0_u32;
                    'loop_: while ((house_index) < (anon_0_HOUSE_COUNT as u32)) {
                        'for_body: {
                            (*sidebar).BuildingsKilled = ((*sidebar).BuildingsKilled).wrapping_add(
                                (*(*PlayerPtr_88_get_mut()))
                                    .BuildingsKilled[(house_index) as usize],
                            );
                        }
                        house_index.postfix_inc();
                    }
                }
            }
            if (((*sidebar).UnitsKilled) == (0_u32)) {
                {
                    let mut house_index: u32 = 0_u32;
                    'loop_: while ((house_index) < (anon_0_HOUSE_COUNT as u32)) {
                        'for_body: {
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(
                                (*(*PlayerPtr_88_get_mut()))
                                    .UnitsKilled[(house_index) as usize],
                            );
                        }
                        house_index.postfix_inc();
                    }
                }
            }
            (*sidebar).UnitsLost =
                (*(*PlayerPtr_88_get_mut())).UnitsLost;
            (*sidebar).BuildingsLost =
                (*(*PlayerPtr_88_get_mut())).BuildingsLost;
            (*sidebar).TotalHarvestedCredits =
                (*(*PlayerPtr_88_get_mut())).HarvestedCredits;
        }
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            {
                let mut c: i32 = 0;
                'loop_: while ((c) < (2)) {
                    'for_body: {
                        (*sidebar).EntryCount[(c) as usize] =
                            (*Map_91_get_mut()).Column
                                [(c) as usize]
                                .BuildableCount;
                        {
                            let mut b: i32 = 0;
                            'loop__6: while ((b)
                                < ((*Map_91_get_mut()).Column
                                    [(c) as usize]
                                    .BuildableCount))
                            {
                                'for_body_6: {
                                    let sidebar_entry: *mut CNCSidebarEntryStruct =
                                        &mut (*(*sidebar)
                                            .Entries
                                            .as_mut_ptr()
                                            .add((entry_index.postfix_inc()) as usize));
                                    if ((((((entry_index) + (1)) as usize).wrapping_mul(
                                        (::std::mem::size_of::<CNCSidebarEntryStruct>() as usize),
                                    ))
                                    .wrapping_add((memory_needed as usize)))
                                        > (buffer_size as usize))
                                    {
                                        return false;
                                    }
                                    {
                                        let mut __tmp_17 =
                                            { ((sidebar_entry) as *mut c_void) };
                                        let mut byte_0 = __tmp_17 as *mut u8;
                                        for offset in
                                            0..::std::mem::size_of::<CNCSidebarEntryStruct>()
                                        {
                                            *byte_0.offset(offset as isize) = 0 as u8;
                                        }
                                        __tmp_17
                                    };
                                    (*sidebar_entry).AssetName[(0) as usize] = (0 as c_char);
                                    (*sidebar_entry).Type = DllObjectTypeEnum_UNKNOWN;
                                    (*sidebar_entry).BuildableID =
                                        (*Map_91_get_mut())
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableID;
                                    (*sidebar_entry).BuildableType =
                                        ((*Map_91_get_mut())
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType
                                            as i32);
                                    (*sidebar_entry).BuildableViaCapture =
                                        (*Map_91_get_mut())
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableViaCapture;
                                    (*sidebar_entry).Fake = false;
                                    let mut tech: *const TechnoTypeClass = (unsafe {
                                        let _type_: RTTIType = (*Map_91_get_mut())
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType;
                                        let _id: i32 = (*Map_91_get_mut())
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableID;
                                        Fetch_Techno_Type_190(_type_, _id)
                                    });
                                    (*sidebar_entry).SuperWeaponType =
                                        DllSuperweaponTypeEnum_SW_NONE;
                                    if !(tech).is_null() {
                                        (*sidebar_entry).Cost = ((((*tech).Cost as f32)
                                            * ((*(*PlayerPtr_88_get_mut()))
                                            .CostBias))
                                            as i32);
                                        (*sidebar_entry).PowerProvided = 0;
                                        (*sidebar_entry).BuildTime = (unsafe {
                                            TechnoTypeClass::Time_To_Build(
                                                &raw const (*(tech as *const TechnoTypeClass)),
                                                (*(*(*PlayerPtr_88_get_mut()))
                                                .Class)
                                                    .House,
                                            )
                                        });
                                        (unsafe {
                                            cnc_strncpy(
                                                (*sidebar_entry).AssetName.as_mut_ptr(),
                                                (*tech).IniName,
                                                16_usize,
                                            )
                                        });
                                        (*sidebar_entry).AssetName[((16) - (1)) as usize] =
                                            (0 as c_char);
                                    } else {
                                        (*sidebar_entry).Cost = 0;
                                        (*sidebar_entry).AssetName[(0) as usize] =
                                            (0 as c_char);
                                    }
                                    let mut super_weapon: *mut SuperClass = std::ptr::null_mut();
                                    let mut isbusy: bool = false;
                                    'switch: {
                                        match {
                                            ((*Map_91_get_mut())
                                            .Column[(c) as usize]
                                                .Buildables
                                                [(b) as usize]
                                                .BuildableType
                                                as i32)
                                        } {
                                            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                                                (*sidebar_entry).Type =
                                                    DllObjectTypeEnum_INFANTRY_TYPE;
                                                isbusy = (((*(*PlayerPtr_88_get_mut()))
                                                .InfantryFactory)
                                                    != (-1_i32));
                                                isbusy = ((isbusy as i32)
                                                    | (((unsafe {
                                                        TFixedIHeapClass_InfantryClass_ :: Avail ( &raw const (*Infantry_101_get_mut()) , )
                                                    }) <= (0))
                                                        as i32))
                                                    != 0;
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                isbusy = (((*(*PlayerPtr_88_get_mut()))
                                                .UnitFactory)
                                                    != (-1_i32));
                                                (*sidebar_entry).Type = DllObjectTypeEnum_UNIT_TYPE;
                                                isbusy = ((isbusy as i32)
                                                    | (((unsafe {
                                                        TFixedIHeapClass_UnitClass_ :: Avail ( &raw const (*Units_99_get_mut()) , )
                                                    }) <= (0))
                                                        as i32))
                                                    != 0;
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                                                isbusy = (((*(*PlayerPtr_88_get_mut()))
                                                .AircraftFactory)
                                                    != (-1_i32));
                                                (*sidebar_entry).Type =
                                                    DllObjectTypeEnum_AIRCRAFT_TYPE;
                                                isbusy = ((isbusy as i32)
                                                    | (((unsafe {
                                                        TFixedIHeapClass_AircraftClass_ :: Avail ( &raw const (*Aircraft_104_get_mut()) , )
                                                    }) <= (0))
                                                        as i32))
                                                    != 0;
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                                                {
                                                    isbusy = (((*(*PlayerPtr_88_get_mut()))
                                                    .BuildingFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_BuildingClass_ :: Avail ( &raw const (*Buildings_102_get_mut()) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_BUILDING_TYPE;
                                                    let mut build_type: *const BuildingTypeClass =
                                                        (tech as *const BuildingTypeClass);
                                                    (*sidebar_entry).PowerProvided =
                                                        (((*build_type).Power)
                                                            - ((*build_type).Drain));
                                                }
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                                                'switch_2: {
                                                    match {
                                                        (*Map_91_get_mut())
                                                        .Column
                                                            [(c) as usize]
                                                            .Buildables
                                                            [(b) as usize]
                                                            .BuildableID
                                                    } {
                                                        __v if __v
                                                            == (SpecialWeaponType_SPC_ION_CANNON
                                                                as i32) =>
                                                        {
                                                            ( * sidebar_entry ) . SuperWeaponType = DllSuperweaponTypeEnum_SW_ION_CANNON ;
                                                            (*sidebar_entry).Type =
                                                                DllObjectTypeEnum_SPECIAL;
                                                            (unsafe {
                                                                cnc_strncpy(
                                                                    (*sidebar_entry)
                                                                        .AssetName
                                                                        .as_mut_ptr(),
                                                                    c"SW_Ion".as_ptr(),
                                                                    16_usize,
                                                                )
                                                            });
                                                            (*sidebar_entry).AssetName
                                                                [((16) - (1)) as usize] =
                                                                (0 as c_char);
                                                            super_weapon = ( & mut ( * (*PlayerPtr_88_get_mut()) ) . IonCannon as *mut SuperClass ) ;
                                                            break 'switch_2;
                                                        }
                                                        __v if __v
                                                            == (SpecialWeaponType_SPC_NUCLEAR_BOMB
                                                                as i32) =>
                                                        {
                                                            (*sidebar_entry).SuperWeaponType =
                                                                DllSuperweaponTypeEnum_SW_NUKE;
                                                            (*sidebar_entry).Type =
                                                                DllObjectTypeEnum_SPECIAL;
                                                            (unsafe {
                                                                cnc_strncpy(
                                                                    (*sidebar_entry)
                                                                        .AssetName
                                                                        .as_mut_ptr(),
                                                                    c"SW_Nuke".as_ptr(),
                                                                    16_usize,
                                                                )
                                                            });
                                                            (*sidebar_entry).AssetName
                                                                [((16) - (1)) as usize] =
                                                                (0 as c_char);
                                                            super_weapon = ( & mut ( * (*PlayerPtr_88_get_mut()) ) . NukeStrike as *mut SuperClass ) ;
                                                            break 'switch_2;
                                                        }
                                                        __v if __v
                                                            == (SpecialWeaponType_SPC_AIR_STRIKE
                                                                as i32) =>
                                                        {
                                                            ( * sidebar_entry ) . SuperWeaponType = DllSuperweaponTypeEnum_SW_AIR_STRIKE ;
                                                            (*sidebar_entry).Type =
                                                                DllObjectTypeEnum_SPECIAL;
                                                            (unsafe {
                                                                cnc_strncpy(
                                                                    (*sidebar_entry)
                                                                        .AssetName
                                                                        .as_mut_ptr(),
                                                                    c"SW_AirStrike".as_ptr(),
                                                                    16_usize,
                                                                )
                                                            });
                                                            (*sidebar_entry).AssetName
                                                                [((16) - (1)) as usize] =
                                                                (0 as c_char);
                                                            super_weapon = ( & mut ( * (*PlayerPtr_88_get_mut()) ) . AirStrike as *mut SuperClass ) ;
                                                            break 'switch_2;
                                                        }
                                                        _ => {
                                                            (*sidebar_entry).SuperWeaponType =
                                                                DllSuperweaponTypeEnum_SW_UNKNOWN;
                                                            (*sidebar_entry).Type =
                                                                DllObjectTypeEnum_SPECIAL;
                                                            break 'switch_2;
                                                        }
                                                    }
                                                };
                                                break 'switch;
                                            }
                                            _ => {
                                                (*sidebar_entry).Type = DllObjectTypeEnum_UNKNOWN;
                                                break 'switch;
                                            }
                                        }
                                    };
                                    let mut fnumber: i32 =
                                        (*Map_91_get_mut())
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .Factory;
                                    let mut factory: *mut FactoryClass = std::ptr::null_mut();
                                    if (!(tech).is_null()) && ((fnumber) != (-1_i32)) {
                                        factory = (unsafe {
                                            TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                &raw mut (*Factories_100_get_mut()),
                                                fnumber,
                                            )
                                        });
                                    }
                                    if !((super_weapon).is_null()) {
                                        (*sidebar_entry).Progress = (((unsafe {
                                            SuperClass::Anim_Stage(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        })
                                            as f32)
                                            / (anon_87_ANIMATION_STAGES as f32));
                                        (*sidebar_entry).Completed = (unsafe {
                                            SuperClass::Is_Ready(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        });
                                        (*sidebar_entry).Constructing = ((unsafe {
                                            SuperClass::Anim_Stage(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        })
                                            != (anon_87_ANIMATION_STAGES as i32));
                                        (*sidebar_entry).ConstructionOnHold = false;
                                        (*sidebar_entry).PlacementListLength = 0;
                                        (*sidebar_entry).PowerProvided = 0;
                                        (*sidebar_entry).BuildTime = (unsafe {
                                            SuperClass::Get_Recharge_Time(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        });
                                    } else {
                                        (*sidebar_entry).Completed = false;
                                        (*sidebar_entry).Constructing = false;
                                        (*sidebar_entry).ConstructionOnHold = false;
                                        (*sidebar_entry).Progress = 0_f32;
                                        (*sidebar_entry).Busy = isbusy;
                                        (*sidebar_entry).PlacementListLength = 0;
                                        if !(factory).is_null() {
                                            if (unsafe {
                                                FactoryClass::Is_Building(
                                                    &raw const (*(factory).cast_const()),
                                                )
                                            }) {
                                                (*sidebar_entry).Constructing = true;
                                                (*sidebar_entry).Progress = (((unsafe {
                                                    FactoryClass::Completion(&raw mut (*(factory as *mut FactoryClass)))
                                                })
                                                    as f32)
                                                    / (anon_96_STEP_COUNT as f32));
                                                (*sidebar_entry).Completed = (unsafe {
                                                    FactoryClass::Has_Completed(&raw mut (*(factory as *mut FactoryClass)))
                                                });
                                            } else {
                                                (*sidebar_entry).Completed = (unsafe {
                                                    FactoryClass::Has_Completed(&raw mut (*(factory as *mut FactoryClass)))
                                                });
                                                if !((*sidebar_entry).Completed) {
                                                    (*sidebar_entry).ConstructionOnHold = true;
                                                    (*sidebar_entry).Progress = (((unsafe {
                                                        FactoryClass::Completion(
                                                            &raw mut (*(factory as *mut FactoryClass)),
                                                        )
                                                    })
                                                        as f32)
                                                        / (anon_96_STEP_COUNT as f32));
                                                }
                                                if ((*sidebar_entry).Completed)
                                                    && (((*sidebar_entry).Type as i32)
                                                        == (DllObjectTypeEnum_BUILDING_TYPE as i32))
                                                {
                                                    if !(tech).is_null() {
                                                        let mut building_type : *mut BuildingTypeClass = ( tech as *mut BuildingTypeClass ) ;
                                                        let mut occupy_list: *const i16 = (unsafe {
                                                            BuildingTypeClass::Occupy_List(
                                                                &raw const (*(building_type)
                                                                    .cast_const()),
                                                                true,
                                                            )
                                                        });
                                                        if !(occupy_list).is_null() {
                                                            'loop__7: while (((*occupy_list) as i32)
                                                                != (32767))
                                                                && (((*sidebar_entry)
                                                                    .PlacementListLength)
                                                                    < (36))
                                                            {
                                                                (*sidebar_entry).PlacementList
                                                                    [((*sidebar_entry)
                                                                        .PlacementListLength)
                                                                        as usize] = (*occupy_list);
                                                                { let mut __packed_v = (*sidebar_entry).PlacementListLength; let __packed_old = __packed_v.postfix_inc(); (*sidebar_entry).PlacementListLength = __packed_v; __packed_old };
                                                                occupy_list.postfix_inc();
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                b.postfix_inc();
                            }
                        }
                    }
                    c.postfix_inc();
                }
            }
        } else {
            if (((*GameToPlay_34_get_mut()) as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                let mut context_sidebar: *mut SidebarGlyphxClass =
                    (unsafe { DLLExportClass::Get_Current_Context_Sidebar(std::ptr::null_mut()) });
                {
                    let mut c: i32 = 0;
                    'loop_: while ((c) < (2)) {
                        'for_body: {
                            (*sidebar).EntryCount[(c) as usize] =
                                (*context_sidebar).Column[(c) as usize].BuildableCount;
                            {
                                let mut b: i32 = 0;
                                'loop__8: while ((b)
                                    < ((*context_sidebar).Column[(c) as usize].BuildableCount))
                                {
                                    'for_body_7: {
                                        let sidebar_entry: *mut CNCSidebarEntryStruct =
                                            &mut (*(*sidebar)
                                                .Entries
                                                .as_mut_ptr()
                                                .add((entry_index.postfix_inc()) as usize));
                                        if ((((((entry_index) + (1)) as usize).wrapping_mul(
                                            (::std::mem::size_of::<CNCSidebarEntryStruct>()
                                                as usize),
                                        ))
                                        .wrapping_add((memory_needed as usize)))
                                            > (buffer_size as usize))
                                        {
                                            return false;
                                        }
                                        {
                                            let mut __tmp_18 =
                                                { ((sidebar_entry) as *mut c_void) };
                                            let mut byte_0 = __tmp_18 as *mut u8;
                                            for offset in
                                                0..::std::mem::size_of::<CNCSidebarEntryStruct>()
                                            {
                                                *byte_0.offset(offset as isize) = 0 as u8;
                                            }
                                            __tmp_18
                                        };
                                        (*sidebar_entry).AssetName[(0) as usize] =
                                            (0 as c_char);
                                        (*sidebar_entry).Type = DllObjectTypeEnum_UNKNOWN;
                                        (*sidebar_entry).BuildableID = (*context_sidebar).Column
                                            [(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableID;
                                        (*sidebar_entry).BuildableType = ((*context_sidebar).Column
                                            [(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType
                                            as i32);
                                        (*sidebar_entry).BuildableViaCapture = (*context_sidebar)
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableViaCapture;
                                        (*sidebar_entry).Fake = false;
                                        let mut tech: *const TechnoTypeClass = (unsafe {
                                            let _type_: RTTIType =
                                                (*context_sidebar).Column[(c) as usize].Buildables
                                                    [(b) as usize]
                                                    .BuildableType;
                                            let _id: i32 = (*context_sidebar).Column[(c) as usize]
                                                .Buildables
                                                [(b) as usize]
                                                .BuildableID;
                                            Fetch_Techno_Type_190(_type_, _id)
                                        });
                                        (*sidebar_entry).SuperWeaponType =
                                            DllSuperweaponTypeEnum_SW_NONE;
                                        if !(tech).is_null() {
                                            (*sidebar_entry).Cost = ((((*tech).Cost as f32)
                                                * ((*(*PlayerPtr_88_get_mut()))
                                                .CostBias))
                                                as i32);
                                            (*sidebar_entry).PowerProvided = 0;
                                            (*sidebar_entry).BuildTime = (unsafe {
                                                TechnoTypeClass::Time_To_Build(
                                                    &raw const (*(tech as *const TechnoTypeClass)),
                                                    (*(*(*PlayerPtr_88_get_mut()))
                                                    .Class)
                                                        .House,
                                                )
                                            });
                                            (unsafe {
                                                cnc_strncpy(
                                                    (*sidebar_entry).AssetName.as_mut_ptr(),
                                                    (*tech).IniName,
                                                    16_usize,
                                                )
                                            });
                                            (*sidebar_entry).AssetName[((16) - (1)) as usize] =
                                                (0 as c_char);
                                        } else {
                                            (*sidebar_entry).Cost = 0;
                                            (*sidebar_entry).AssetName[(0) as usize] =
                                                (0 as c_char);
                                        }
                                        let mut super_weapon: *mut SuperClass =
                                            std::ptr::null_mut();
                                        let mut isbusy: bool = false;
                                        'switch: {
                                            match {
                                                ((*context_sidebar).Column[(c) as usize].Buildables
                                                    [(b) as usize]
                                                    .BuildableType
                                                    as i32)
                                            } {
                                                __v if __v
                                                    == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                                                {
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_INFANTRY_TYPE;
                                                    isbusy = (((*(*PlayerPtr_88_get_mut()))
                                                    .InfantryFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_InfantryClass_ :: Avail ( &raw const (*Infantry_101_get_mut()) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                    isbusy = (((*(*PlayerPtr_88_get_mut()))
                                                    .UnitFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_UnitClass_ :: Avail ( &raw const (*Units_99_get_mut()) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_UNIT_TYPE;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                                                {
                                                    isbusy = (((*(*PlayerPtr_88_get_mut()))
                                                    .AircraftFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_AircraftClass_ :: Avail ( &raw const (*Aircraft_104_get_mut()) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_AIRCRAFT_TYPE;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                                                {
                                                    {
                                                        isbusy =
                                                            (((*(*PlayerPtr_88_get_mut()))
                                                            .BuildingFactory)
                                                                != (-1_i32));
                                                        isbusy = ((isbusy as i32)
                                                            | (((unsafe {
                                                                TFixedIHeapClass_BuildingClass_ :: Avail ( &raw const (*Buildings_102_get_mut()) , )
                                                            }) <= (0))
                                                                as i32))
                                                            != 0;
                                                        (*sidebar_entry).Type =
                                                            DllObjectTypeEnum_BUILDING_TYPE;
                                                        let mut build_type : *const BuildingTypeClass = ( tech as *const BuildingTypeClass ) ;
                                                        (*sidebar_entry).PowerProvided =
                                                            (((*build_type).Power)
                                                                - ((*build_type).Drain));
                                                    }
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                                                    'switch_3: {
                                                        match { ( * context_sidebar ) . Column [ ( c ) as usize ] . Buildables [ ( b ) as usize ] . BuildableID  } { __v if __v == ( SpecialWeaponType_SPC_ION_CANNON as i32 )  => { ( * sidebar_entry ) . SuperWeaponType = DllSuperweaponTypeEnum_SW_ION_CANNON ;
( * sidebar_entry ) . Type = DllObjectTypeEnum_SPECIAL ;
( unsafe { cnc_strncpy( ( * sidebar_entry ) . AssetName .as_mut_ptr() , c"SW_Ion" .as_ptr() , 16_usize , ) } ) ;
( * sidebar_entry ) . AssetName [ ( ( ( 16 ) - ( 1 ) ) ) as usize ] = (0 as c_char) ;
super_weapon = ( & mut ( * (*PlayerPtr_88_get_mut()) ) . IonCannon as *mut SuperClass ) ;
break 'switch_3 ;
}, __v if __v == ( SpecialWeaponType_SPC_NUCLEAR_BOMB as i32 )  => { ( * sidebar_entry ) . SuperWeaponType = DllSuperweaponTypeEnum_SW_NUKE ;
( * sidebar_entry ) . Type = DllObjectTypeEnum_SPECIAL ;
( unsafe { cnc_strncpy( ( * sidebar_entry ) . AssetName .as_mut_ptr() , c"SW_Nuke" .as_ptr() , 16_usize , ) } ) ;
( * sidebar_entry ) . AssetName [ ( ( ( 16 ) - ( 1 ) ) ) as usize ] = (0 as c_char) ;
super_weapon = ( & mut ( * (*PlayerPtr_88_get_mut()) ) . NukeStrike as *mut SuperClass ) ;
break 'switch_3 ;
}, __v if __v == ( SpecialWeaponType_SPC_AIR_STRIKE as i32 )  => { ( * sidebar_entry ) . SuperWeaponType = DllSuperweaponTypeEnum_SW_AIR_STRIKE ;
( * sidebar_entry ) . Type = DllObjectTypeEnum_SPECIAL ;
( unsafe { cnc_strncpy( ( * sidebar_entry ) . AssetName .as_mut_ptr() , c"SW_AirStrike" .as_ptr() , 16_usize , ) } ) ;
( * sidebar_entry ) . AssetName [ ( ( ( 16 ) - ( 1 ) ) ) as usize ] = (0 as c_char) ;
super_weapon = ( & mut ( * (*PlayerPtr_88_get_mut()) ) . AirStrike as *mut SuperClass ) ;
break 'switch_3 ;
}, _ => { ( * sidebar_entry ) . SuperWeaponType = DllSuperweaponTypeEnum_SW_UNKNOWN ;
( * sidebar_entry ) . Type = DllObjectTypeEnum_SPECIAL ;
break 'switch_3 ;
}, }
                                                    };
                                                    break 'switch;
                                                }
                                                _ => {
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_UNKNOWN;
                                                    break 'switch;
                                                }
                                            }
                                        };
                                        if !((super_weapon).is_null()) {
                                            (*sidebar_entry).Progress = (((unsafe {
                                                SuperClass::Anim_Stage(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            })
                                                as f32)
                                                / (anon_87_ANIMATION_STAGES as f32));
                                            (*sidebar_entry).Completed = (unsafe {
                                                SuperClass::Is_Ready(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            });
                                            (*sidebar_entry).Constructing = ((unsafe {
                                                SuperClass::Anim_Stage(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            })
                                                != (anon_87_ANIMATION_STAGES as i32));
                                            (*sidebar_entry).ConstructionOnHold = false;
                                            (*sidebar_entry).PlacementListLength = 0;
                                            (*sidebar_entry).PowerProvided = 0;
                                            (*sidebar_entry).BuildTime = (unsafe {
                                                SuperClass::Get_Recharge_Time(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            });
                                        } else {
                                            let mut fnumber: i32 =
                                                (*context_sidebar).Column[(c) as usize].Buildables
                                                    [(b) as usize]
                                                    .Factory;
                                            let mut factory: *mut FactoryClass =
                                                std::ptr::null_mut();
                                            if (!(tech).is_null()) && ((fnumber) != (-1_i32)) {
                                                factory = (unsafe {
                                                    TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                        &raw mut (*Factories_100_get_mut()),
                                                        fnumber,
                                                    )
                                                });
                                            }
                                            (*sidebar_entry).Completed = false;
                                            (*sidebar_entry).Constructing = false;
                                            (*sidebar_entry).ConstructionOnHold = false;
                                            (*sidebar_entry).Progress = 0_f32;
                                            (*sidebar_entry).Busy = isbusy;
                                            (*sidebar_entry).PlacementListLength = 0;
                                            if !(factory).is_null() {
                                                if (unsafe {
                                                    FactoryClass::Is_Building(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (*sidebar_entry).Constructing = true;
                                                    (*sidebar_entry).Progress = (((unsafe {
                                                        FactoryClass::Completion(
                                                            &raw mut (*(factory as *mut FactoryClass)),
                                                        )
                                                    })
                                                        as f32)
                                                        / (anon_96_STEP_COUNT as f32));
                                                    (*sidebar_entry).Completed = (unsafe {
                                                        FactoryClass::Has_Completed(
                                                            &raw mut (*(factory as *mut FactoryClass)),
                                                        )
                                                    });
                                                } else {
                                                    (*sidebar_entry).Completed = (unsafe {
                                                        FactoryClass::Has_Completed(
                                                            &raw mut (*(factory as *mut FactoryClass)),
                                                        )
                                                    });
                                                    if !((*sidebar_entry).Completed) {
                                                        (*sidebar_entry).ConstructionOnHold = true;
                                                        (*sidebar_entry).Progress = (((unsafe {
                                                            FactoryClass::Completion(
                                                                &raw mut (*(factory as *mut FactoryClass)),
                                                            )
                                                        })
                                                            as f32)
                                                            / (anon_96_STEP_COUNT as f32));
                                                    }
                                                    if ((*sidebar_entry).Completed)
                                                        && (((*sidebar_entry).Type as i32)
                                                            == (DllObjectTypeEnum_BUILDING_TYPE
                                                                as i32))
                                                    {
                                                        if !(tech).is_null() {
                                                            let mut building_type : *mut BuildingTypeClass = ( tech as *mut BuildingTypeClass ) ;
                                                            let mut occupy_list: *const i16 = (unsafe {
                                                                BuildingTypeClass::Occupy_List(
                                                                    &raw const (*(building_type)
                                                                        .cast_const()),
                                                                    true,
                                                                )
                                                            });
                                                            if !(occupy_list).is_null() {
                                                                'loop__9: while (((*occupy_list)
                                                                    as i32)
                                                                    != (32767))
                                                                    && (((*sidebar_entry)
                                                                        .PlacementListLength)
                                                                        < (36))
                                                                {
                                                                    (*sidebar_entry)
                                                                        .PlacementList
                                                                        [((*sidebar_entry)
                                                                            .PlacementListLength)
                                                                            as usize] =
                                                                        (*occupy_list);
                                                                    { let mut __packed_v = (*sidebar_entry).PlacementListLength; let __packed_old = __packed_v.postfix_inc(); (*sidebar_entry).PlacementListLength = __packed_v; __packed_old };
                                                                    occupy_list.postfix_inc();
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    b.postfix_inc();
                                }
                            }
                        }
                        c.postfix_inc();
                    }
                }
            }
        }
        return true;
    }
unsafe fn Calculate_Placement_Distances(
        mut placement_type: *mut BuildingTypeClass,
        mut placement_distance: *mut u8,
    ) {
        let mut map_cell_x: i32 = (*Map_91_get_mut()).MapCellX;
        let mut map_cell_y: i32 = (*Map_91_get_mut()).MapCellY;
        let mut map_cell_width: i32 =
            (*Map_91_get_mut()).MapCellWidth;
        let mut map_cell_height: i32 =
            (*Map_91_get_mut()).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        {
            let mut __tmp_19 = { (placement_distance as *mut c_void) };
            let mut byte_0 = __tmp_19 as *mut u8;
            for offset in 0..((((1) << (6)) * ((1) << (6))) as usize) {
                *byte_0.offset(offset as isize) = 255_i32 as u8;
            }
            __tmp_19
        };
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__10: while ((x) < (map_cell_width)) {
                            'for_body_8: {
                                let mut cell: i16 = (((((map_cell_x as i16) as i32) + (x))
                                    + (((map_cell_y) + (y))
                                        << (*_map_width_shift_bits_326_get_mut())))
                                    as i16);
                                let mut base: *mut BuildingClass = ((unsafe {
                                    CellClass::Cell_Find_Object(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index(
                                                &raw mut (*Map_91_get_mut()),
                                                cell,
                                            )
                                        })),
                                        RTTIType_RTTI_BUILDING,
                                    )
                                })
                                    as *mut BuildingClass);
                                if ((!(base).is_null())
                                    && (((*(*(*base).House).Class).House)
                                        == ((*(*(*PlayerPtr_88_get_mut()))
                                        .Class)
                                            .House)))
                                    || (((*(unsafe {
                                        MapClass::operator_index(
                                            &raw mut (*Map_91_get_mut()),
                                            cell,
                                        )
                                    }))
                                    .Owner)
                                        == ((*(*(*PlayerPtr_88_get_mut()))
                                        .Class)
                                            .House))
                                {
                                    (*placement_distance.offset((cell) as isize)) = 0_u8;
                                    {
                                        let mut facing: i32 = (anon_5_FACING_N as i32);
                                        'loop__11: while ((facing) < (anon_5_FACING_COUNT as i32)) {
                                            'for_body_9: {
                                                let mut adjcell: i16 =
                                                    (unsafe { Adjacent_Cell_193(cell, facing) });
                                                if (unsafe {
                                                    MapClass :: In_Radar ( &raw const (*Map_91_get_mut()) , adjcell , )
                                                }) {
                                                    (*placement_distance
                                                        .offset((adjcell) as isize)) = ((unsafe {
                                                        dll_min_246(
                                                            (*placement_distance
                                                                .offset((adjcell) as isize)),
                                                            1_u32,
                                                        )
                                                    })
                                                        as u8);
                                                }
                                            }
                                            facing.postfix_inc();
                                        }
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
    }
pub unsafe fn Recalculate_Placement_Distances() {
        if !(((*PlacementType_262_get_mut())
            [(*CurrentLocalPlayerIndex_258_get_mut())
                as usize])
            .is_null())
        {
            (unsafe {
                let _placement_type: *mut BuildingTypeClass =
                    (*PlacementType_262_get_mut())
                        [(*CurrentLocalPlayerIndex_258_get_mut()) as usize];
                let _placement_distance: *mut u8 =
                    (*PlacementDistance_263_get_mut())
                        [(*CurrentLocalPlayerIndex_258_get_mut()) as usize]
                        .as_mut_ptr();
                DLLExportClass::Calculate_Placement_Distances(_placement_type, _placement_distance)
            });
        }
    }
pub unsafe fn Get_Placement_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        if ((*PlacementType_262_get_mut())
            [(*CurrentLocalPlayerIndex_258_get_mut())
                as usize])
            .is_null()
        {
            return false;
        }
        let mut placement_info: *mut CNCPlacementInfoStruct =
            (buffer_in as *mut CNCPlacementInfoStruct);
        let mut memory_needed: u32 = (::std::mem::size_of::<CNCPlacementInfoStruct>() as u32);
        let mut map_cell_x: i32 = (*Map_91_get_mut()).MapCellX;
        let mut map_cell_y: i32 = (*Map_91_get_mut()).MapCellY;
        let mut map_cell_width: i32 =
            (*Map_91_get_mut()).MapCellWidth;
        let mut map_cell_height: i32 =
            (*Map_91_get_mut()).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        memory_needed = ((memory_needed as usize).wrapping_add(
            (((map_cell_width) * (map_cell_height)) as usize)
                .wrapping_mul((::std::mem::size_of::<CNCPlacementCellInfoStruct>() as usize)),
        )) as u32;
        if (((memory_needed).wrapping_add(128_u32)) >= (buffer_size)) {
            return false;
        }
        (*placement_info).Count = ((map_cell_width) * (map_cell_height));
        let mut index: i32 = 0;
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__12: while ((x) < (map_cell_width)) {
                            'for_body_10: {
                                let mut cell: i16 = (((((map_cell_x as i16) as i32) + (x))
                                    + (((map_cell_y) + (y))
                                        << (*_map_width_shift_bits_326_get_mut())))
                                    as i16);
                                let mut pass: bool = (unsafe {
                                    let _placement_type: *mut BuildingTypeClass =
                                        (*PlacementType_262_get_mut())
                                            [(*CurrentLocalPlayerIndex_258_get_mut())
                                                as usize];
                                    let _placement_distance: *mut u8 =
                                        (*PlacementDistance_263_get_mut())
                                            [(*CurrentLocalPlayerIndex_258_get_mut())
                                                as usize]
                                            .as_mut_ptr();
                                    DLLExportClass::Passes_Proximity_Check(
                                        cell,
                                        _placement_type,
                                        _placement_distance,
                                    )
                                });
                                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                    MapClass::operator_index(
                                        &raw mut (*Map_91_get_mut()),
                                        cell,
                                    )
                                }))
                                    as *mut CellClass);
                                let mut clear: bool = (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(cellptr).cast_const()),
                                        false,
                                    )
                                });
                                let placement_cell_info: *mut CNCPlacementCellInfoStruct =
                                    &mut (*(*placement_info)
                                        .CellInfo
                                        .as_mut_ptr()
                                        .add((index.postfix_inc()) as usize));
                                (*placement_cell_info).PassesProximityCheck = pass;
                                (*placement_cell_info).GenerallyClear = clear;
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        (*Map_91_get_mut()).ZoneOffset = 0_i16;
        return true;
    }
pub unsafe fn Passes_Proximity_Check(
        mut cell_in: i16,
        mut placement_type: *mut BuildingTypeClass,
        mut placement_distance: *mut u8,
    ) -> bool {
        let mut occupy_list: *const i16 = (unsafe {
            BuildingTypeClass::Occupy_List(&raw const (*(placement_type).cast_const()), true)
        });
        'loop_: while (((*occupy_list) as i32) != (32767)) {
            let mut center_cell: i16 =
                (((cell_in as i32) + ((*occupy_list.postfix_inc()) as i32)) as i16);
            if !(unsafe {
                MapClass::In_Radar(
                    &raw const (*Map_91_get_mut()),
                    center_cell,
                )
            }) {
                return false;
            }
            if (((*placement_distance.offset((center_cell) as isize)) as u32) <= (1_u32)) {
                return true;
            }
        }
        return false;
    }
pub unsafe fn Start_Construction(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            return (unsafe {
                DLLExportClass::Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            });
        }
        return (unsafe {
            DLLExportClass::MP_Construction_Action(
                SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION,
                player_id,
                buildable_type,
                buildable_id,
            )
        });
    }
pub unsafe fn Hold_Construction(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            return (unsafe {
                DLLExportClass::Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            });
        }
        return (unsafe {
            DLLExportClass::MP_Construction_Action(
                SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION,
                player_id,
                buildable_type,
                buildable_id,
            )
        });
    }
pub unsafe fn Cancel_Construction(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        return (unsafe {
            DLLExportClass::Cancel_Placement(player_id, buildable_type, buildable_id)
        }) && (if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (unsafe {
                DLLExportClass::Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            })
        } else {
            (unsafe {
                DLLExportClass::MP_Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            })
        });
    }
pub unsafe fn Construction_Action(
        mut construction_action: SidebarRequestEnum,
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        {
            let mut c: i32 = 0;
            'loop_: while ((c) < (2)) {
                'for_body: {
                    {
                        let mut b: i32 = 0;
                        'loop__13: while ((b)
                            < ((*Map_91_get_mut()).Column
                                [(c) as usize]
                                .BuildableCount))
                        {
                            'for_body_11: {
                                if (((*Map_91_get_mut())
                                    .Column[(c) as usize]
                                    .Buildables[(b) as usize]
                                    .BuildableID)
                                    == (buildable_id))
                                {
                                    if (((*Map_91_get_mut())
                                        .Column[(c) as usize]
                                        .Buildables[(b) as usize]
                                        .BuildableType
                                        as i32)
                                        == (buildable_type))
                                    {
                                        let mut genfactory: i32 = -1_i32;
                                        'switch: {
                                            match { buildable_type } {
                                                __v if __v
                                                    == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .InfantryFactory;
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .UnitFactory;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .AircraftFactory;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .BuildingFactory;
                                                    break 'switch;
                                                }
                                                _ => {
                                                    genfactory = -1_i32;
                                                    break 'switch;
                                                }
                                            }
                                        };
                                        let mut fnumber: i32 = (*Map_91_get_mut())
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .Factory;
                                        let mut spc: i32 = 0;
                                        let mut choice: *const ObjectTypeClass = std::ptr::null();
                                        if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32)) {
                                            choice = (unsafe {
                                                Fetch_Techno_Type_190(
                                                    ((buildable_type) as RTTIType),
                                                    buildable_id,
                                                )
                                            }) as *const ObjectTypeClass;
                                        } else {
                                            spc = buildable_id;
                                        }
                                        let mut factory: *mut FactoryClass = std::ptr::null_mut();
                                        if ((fnumber) != (-1_i32)) {
                                            factory = (unsafe {
                                                TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                    &raw mut (*Factories_100_get_mut()),
                                                    fnumber,
                                                )
                                            });
                                        }
                                        if ((spc) == (0)) && (!(choice).is_null()) {
                                            if ((fnumber) == (-1_i32)) && ((genfactory) != (-1_i32))
                                            {
                                                return (false);
                                            }
                                            if !(factory).is_null() {
                                                'switch: {
                                                    match { ( construction_action as i32 )  } { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 )  => { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_CANCELED as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_ABANDON , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
break 'switch ;
}, __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_SUSPENDED as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_SUSPEND , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
} break 'switch ;
}, _ => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
return false ;
} else { if ( unsafe { FactoryClass :: Has_Completed ( &raw mut (*(factory as *mut _)) , ) } ) { let mut pending : *mut TechnoClass = ( unsafe { FactoryClass :: Get_Object ( &raw const ( * ( factory ) .cast_const() ) , ) } ) ;
;
;
if ( ! ( ! ( pending ).is_null() ) ) && ( ( ( unsafe { FactoryClass :: Get_Special_Item ( &raw const ( * ( factory ) .cast_const() ) , ) } ) != 0 ) ) { } else { let mut builder : *mut BuildingClass = ( unsafe { TechnoClass :: Who_Can_Build_Me ( &raw const ( * ( pending ) .cast_const() ) , false , false , ) } ) ;
;
;
if ! ( ! ( builder ).is_null() ) { ( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_ABANDON , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
} else { if ( ( ( ( unsafe { ( * pending ) . What_Am_I ( ) } ) as i32 ) ) == ( ( RTTIType_RTTI_BUILDING as i32 ) ) ) { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT as i32 ) ) ) { ( unsafe { HouseClass :: Manual_Place ( &raw mut ( * (*PlayerPtr_88_get_mut()) ) , builder , ( pending as *mut BuildingClass ) , ) } ) ;
} } else { } } } } else { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION as i32 ) ) ) { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_PRODUCE , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
return true ;
} } } break 'switch ;
}, }
                                                };
                                            } else {
                                                'switch: {
                                                    match { ( construction_action as i32 )  } { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 ) || __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { break 'switch ;
}, _ => { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_PRODUCE , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
( unsafe { Queue_AI_202 ( ) } ) ;
return true ;
}, }
                                                };
                                            }
                                        }
                                    }
                                }
                            }
                            b.postfix_inc();
                        }
                    }
                }
                c.postfix_inc();
            }
        }
        return false;
    }
pub unsafe fn MP_Construction_Action(
        mut construction_action: SidebarRequestEnum,
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        let mut context_sidebar: *mut SidebarGlyphxClass =
            (unsafe { DLLExportClass::Get_Current_Context_Sidebar(std::ptr::null_mut()) });
        {
            let mut c: i32 = 0;
            'loop_: while ((c) < (2)) {
                'for_body: {
                    {
                        let mut b: i32 = 0;
                        'loop__14: while ((b)
                            < ((*context_sidebar).Column[(c) as usize].BuildableCount))
                        {
                            'for_body_12: {
                                if (((*context_sidebar).Column[(c) as usize].Buildables
                                    [(b) as usize]
                                    .BuildableID)
                                    == (buildable_id))
                                {
                                    if (((*context_sidebar).Column[(c) as usize].Buildables
                                        [(b) as usize]
                                        .BuildableType
                                        as i32)
                                        == (buildable_type))
                                    {
                                        let mut genfactory: i32 = -1_i32;
                                        'switch: {
                                            match { buildable_type } {
                                                __v if __v
                                                    == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .InfantryFactory;
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .UnitFactory;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .AircraftFactory;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*PlayerPtr_88_get_mut()))
                                                        .BuildingFactory;
                                                    break 'switch;
                                                }
                                                _ => {
                                                    genfactory = -1_i32;
                                                    break 'switch;
                                                }
                                            }
                                        };
                                        let mut fnumber: i32 = (*context_sidebar).Column
                                            [(c) as usize]
                                            .Buildables[(b) as usize]
                                            .Factory;
                                        let mut spc: i32 = 0;
                                        let mut choice: *const ObjectTypeClass = std::ptr::null();
                                        if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32)) {
                                            choice = (unsafe {
                                                Fetch_Techno_Type_190(
                                                    ((buildable_type) as RTTIType),
                                                    buildable_id,
                                                )
                                            }) as *const ObjectTypeClass;
                                        } else {
                                            spc = buildable_id;
                                        }
                                        let mut factory: *mut FactoryClass = std::ptr::null_mut();
                                        if ((fnumber) != (-1_i32)) {
                                            factory = (unsafe {
                                                TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                    &raw mut (*Factories_100_get_mut()),
                                                    fnumber,
                                                )
                                            });
                                        }
                                        if ((spc) == (0)) && (!(choice).is_null()) {
                                            if ((fnumber) == (-1_i32)) && ((genfactory) != (-1_i32))
                                            {
                                                (unsafe {
                                                    DLLExportClass::On_Speech(
                                                        (*PlayerPtr_88_get_mut())
                                                        .cast_const(),
                                                        (VoxType_VOX_NO_FACTORY as i32),
                                                    )
                                                });
                                                return (false);
                                            }
                                            if !(factory).is_null() {
                                                'switch: {
                                                    match { ( construction_action as i32 )  } { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 )  => { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_CANCELED as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_ABANDON , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
break 'switch ;
}, __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_SUSPENDED as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_SUSPEND , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
} break 'switch ;
}, _ => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
return false ;
} else { if ( unsafe { FactoryClass :: Has_Completed ( &raw mut (*(factory as *mut _)) , ) } ) { let mut pending : *mut TechnoClass = ( unsafe { FactoryClass :: Get_Object ( &raw const ( * ( factory ) .cast_const() ) , ) } ) ;
;
;
if ( ! ( ! ( pending ).is_null() ) ) && ( ( ( unsafe { FactoryClass :: Get_Special_Item ( &raw const ( * ( factory ) .cast_const() ) , ) } ) != 0 ) ) { } else { let mut builder : *mut BuildingClass = ( unsafe { TechnoClass :: Who_Can_Build_Me ( &raw const ( * ( pending ) .cast_const() ) , false , false , ) } ) ;
;
;
if ! ( ! ( builder ).is_null() ) { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_ABANDON , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
} else { if ( ( ( ( unsafe { ( * pending ) . What_Am_I ( ) } ) as i32 ) ) == ( ( RTTIType_RTTI_BUILDING as i32 ) ) ) { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT as i32 ) ) ) { if ( unsafe { DLLExportClass::Legacy_Render_Enabled ( ) } ) { ( unsafe { HouseClass :: Manual_Place ( &raw mut ( * (*PlayerPtr_88_get_mut()) ) , builder , ( pending as *mut BuildingClass ) , ) } ) ;
} else { ( unsafe { Unselect_All_191 ( ) } ) ;
} } } else { } } } } else { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION as i32 ) ) ) { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_PRODUCE , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
return true ;
} } } break 'switch ;
}, }
                                                };
                                            } else {
                                                'switch: {
                                                    match { ( construction_action as i32 )  } { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 ) || __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { break 'switch ;
}, _ => { ( unsafe { DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
( unsafe { QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_1(&raw mut __v, EventClass_EventType_PRODUCE , ( ( buildable_type ) as RTTIType ) , buildable_id ) ;
__v } , ) } ) ;
( unsafe { DLLExportClass::Glyphx_Queue_AI ( ) } ) ;
return true ;
}, }
                                                };
                                            }
                                        }
                                    }
                                }
                            }
                            b.postfix_inc();
                        }
                    }
                }
                c.postfix_inc();
            }
        }
        return false;
    }
pub unsafe fn Start_Placement(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut building: *mut BuildingClass = (unsafe {
            DLLExportClass::Get_Pending_Placement_Object(player_id, buildable_type, buildable_id)
        });
        if !(building).is_null() {
            let mut tech: *const TechnoTypeClass =
                (unsafe { Fetch_Techno_Type_190(((buildable_type) as RTTIType), buildable_id) });
            if !(tech).is_null() {
                let mut building_type: *mut BuildingTypeClass = (tech as *mut BuildingTypeClass);
                (*PlacementType_262_get_mut())
                    [(*CurrentLocalPlayerIndex_258_get_mut())
                        as usize] = building_type;
                (unsafe { DLLExportClass::Recalculate_Placement_Distances() });
                if (((*GameToPlay_34_get_mut()) as i32)
                    == (GameEnum_GAME_NORMAL as i32))
                {
                    return (unsafe {
                        DLLExportClass::Construction_Action(
                            SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT,
                            player_id,
                            buildable_type,
                            buildable_id,
                        )
                    });
                }
                return (unsafe {
                    DLLExportClass::MP_Construction_Action(
                        SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT,
                        player_id,
                        buildable_type,
                        buildable_id,
                    )
                });
            }
        }
        return true;
    }
pub unsafe fn Cancel_Placement(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        (*PlacementType_262_get_mut())
            [(*CurrentLocalPlayerIndex_258_get_mut())
                as usize] = std::ptr::null_mut();
        (*Map_91_get_mut()).PendingObjectPtr =
            std::ptr::null_mut();
        (*Map_91_get_mut()).PendingObject =
            std::ptr::null_mut();
        (*Map_91_get_mut()).PendingHouse =
            (anon_0_HOUSE_NONE as i32);
        (unsafe {
            MapClass::Set_Cursor_Shape(
                &raw mut (*Map_91_get_mut()),
                std::ptr::null(),
            )
        });
        return true;
    }
pub unsafe fn Place(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
        mut cell_x: i16,
        mut cell_y: i16,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut building: *mut BuildingClass = (unsafe {
            DLLExportClass::Get_Pending_Placement_Object(player_id, buildable_type, buildable_id)
        });
        if !(building).is_null() {
            let mut tech: *const TechnoTypeClass =
                (unsafe { Fetch_Techno_Type_190(((buildable_type) as RTTIType), buildable_id) });
            if !(tech).is_null() {
                let mut building_type: *mut BuildingTypeClass = (tech as *mut BuildingTypeClass);
                (*PlacementType_262_get_mut())
                    [(*CurrentLocalPlayerIndex_258_get_mut())
                        as usize] = building_type;
                let mut map_cell_x: i32 =
                    (*Map_91_get_mut()).MapCellX;
                let mut map_cell_y: i32 =
                    (*Map_91_get_mut()).MapCellY;
                let mut map_cell_width: i32 =
                    (*Map_91_get_mut()).MapCellWidth;
                let mut map_cell_height: i32 =
                    (*Map_91_get_mut()).MapCellHeight;
                if ((map_cell_x) > (0)) {
                    map_cell_x.postfix_dec();
                    map_cell_width.postfix_inc();
                }
                if ((map_cell_y) > (0)) {
                    map_cell_y.postfix_dec();
                    map_cell_height.postfix_inc();
                }
                let mut cell: i16 = ((((((map_cell_x) + (cell_x as i32)) as i16) as i32)
                    + (((map_cell_y) + (cell_y as i32))
                        << (*_map_width_shift_bits_326_get_mut()))) as i16);
                if (unsafe {
                    HouseClass::Place_Object(
                        &raw mut (*(*PlayerPtr_88_get_mut())),
                        (unsafe { (*building).What_Am_I() }),
                        (((cell as i32)
                            + ((*Map_91_get_mut()).ZoneOffset
                                as i32)) as i16),
                    )
                }) {
                    (*PlacementType_262_get_mut())
                        [(*CurrentLocalPlayerIndex_258_get_mut()) as usize] = std::ptr::null_mut();
                }
            }
        }
        return true;
    }
pub unsafe fn Get_Pending_Placement_Object(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> *mut BuildingClass {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            {
                let mut c: i32 = 0;
                'loop_: while ((c) < (2)) {
                    'for_body: {
                        {
                            let mut b: i32 = 0;
                            'loop__15: while ((b)
                                < ((*Map_91_get_mut()).Column
                                    [(c) as usize]
                                    .BuildableCount))
                            {
                                'for_body_13: {
                                    if (((*Map_91_get_mut())
                                        .Column[(c) as usize]
                                        .Buildables[(b) as usize]
                                        .BuildableID)
                                        == (buildable_id))
                                    {
                                        if (((*Map_91_get_mut())
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType
                                            as i32)
                                            == (buildable_type))
                                        {
                                            let mut genfactory: i32 = -1_i32;
                                            'switch: {
                                                match { buildable_type } {
                                                    __v if __v
                                                        == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*PlayerPtr_88_get_mut()))
                                                            .InfantryFactory;
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (RTTIType_RTTI_UNITTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*PlayerPtr_88_get_mut()))
                                                            .UnitFactory;
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*PlayerPtr_88_get_mut()))
                                                            .AircraftFactory;
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*PlayerPtr_88_get_mut()))
                                                            .BuildingFactory;
                                                        break 'switch;
                                                    }
                                                    _ => {
                                                        genfactory = -1_i32;
                                                        break 'switch;
                                                    }
                                                }
                                            };
                                            let mut fnumber: i32 =
                                                (*Map_91_get_mut())
                                                .Column
                                                    [(c) as usize]
                                                    .Buildables
                                                    [(b) as usize]
                                                    .Factory;
                                            let mut spc: i32 = 0;
                                            let mut choice: *const ObjectTypeClass =
                                                std::ptr::null();
                                            if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32))
                                            {
                                                choice = (unsafe {
                                                    Fetch_Techno_Type_190(
                                                        ((buildable_type) as RTTIType),
                                                        buildable_id,
                                                    )
                                                }) as *const ObjectTypeClass;
                                            } else {
                                                spc = buildable_id;
                                            }
                                            let mut factory: *mut FactoryClass =
                                                std::ptr::null_mut();
                                            if ((fnumber) != (-1_i32)) {
                                                factory = (unsafe {
                                                    TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                        &raw mut (*Factories_100_get_mut()),
                                                        fnumber,
                                                    )
                                                });
                                            }
                                            if ((spc) == (0)) && (!(choice).is_null()) {
                                                if ((fnumber) == (-1_i32))
                                                    && ((genfactory) != (-1_i32))
                                                {
                                                    return std::ptr::null_mut();
                                                }
                                                if !(factory).is_null() {
                                                    if (unsafe {
                                                        FactoryClass::Has_Completed(
                                                            &raw mut (*(factory as *mut FactoryClass)),
                                                        )
                                                    }) {
                                                        let mut pending: *mut TechnoClass = (unsafe {
                                                            FactoryClass::Get_Object(
                                                                &raw const (*(factory)
                                                                    .cast_const()),
                                                            )
                                                        });
                                                        if (!(!(pending).is_null()))
                                                            && ((unsafe {
                                                                FactoryClass::Get_Special_Item(
                                                                    &raw const (*(factory)
                                                                        .cast_const()),
                                                                )
                                                            }) != 0)
                                                        {
                                                        } else {
                                                            let mut builder: *mut BuildingClass =
                                                                (unsafe {
                                                                    TechnoClass::Who_Can_Build_Me(
                                                                        &raw const (*(pending)
                                                                            .cast_const()),
                                                                        false,
                                                                        false,
                                                                    )
                                                                });
                                                            if !(!(builder).is_null()) {
                                                                (unsafe {
                                                                    QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_2(&raw mut __v, EventClass_EventType_ABANDON , buildable_type , buildable_id ) ;
__v } , )
                                                                });
                                                                (unsafe {
                                                                    DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , )
                                                                });
                                                            } else {
                                                                if (((unsafe {
                                                                    (*pending).What_Am_I()
                                                                })
                                                                    as i32)
                                                                    == (RTTIType_RTTI_BUILDING
                                                                        as i32))
                                                                {
                                                                    return (pending
                                                                        as *mut BuildingClass);
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                b.postfix_inc();
                            }
                        }
                    }
                    c.postfix_inc();
                }
            }
        } else {
            if (((*GameToPlay_34_get_mut()) as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                let mut context_sidebar: *mut SidebarGlyphxClass =
                    (unsafe { DLLExportClass::Get_Current_Context_Sidebar(std::ptr::null_mut()) });
                {
                    let mut c: i32 = 0;
                    'loop_: while ((c) < (2)) {
                        'for_body: {
                            {
                                let mut b: i32 = 0;
                                'loop__16: while ((b)
                                    < ((*context_sidebar).Column[(c) as usize].BuildableCount))
                                {
                                    'for_body_14: {
                                        if (((*context_sidebar).Column[(c) as usize].Buildables
                                            [(b) as usize]
                                            .BuildableID)
                                            == (buildable_id))
                                        {
                                            if (((*context_sidebar).Column[(c) as usize].Buildables
                                                [(b) as usize]
                                                .BuildableType
                                                as i32)
                                                == (buildable_type))
                                            {
                                                let mut genfactory: i32 = -1_i32;
                                                'switch: {
                                                    match { buildable_type } {
                                                        __v if __v
                                                            == (RTTIType_RTTI_INFANTRYTYPE
                                                                as i32) =>
                                                        {
                                                            genfactory = ( * (*PlayerPtr_88_get_mut()) ) . InfantryFactory ;
                                                            break 'switch;
                                                        }
                                                        __v if __v
                                                            == (RTTIType_RTTI_UNITTYPE as i32) =>
                                                        {
                                                            genfactory = ( * (*PlayerPtr_88_get_mut()) ) . UnitFactory ;
                                                            break 'switch;
                                                        }
                                                        __v if __v
                                                            == (RTTIType_RTTI_AIRCRAFTTYPE
                                                                as i32) =>
                                                        {
                                                            genfactory = ( * (*PlayerPtr_88_get_mut()) ) . AircraftFactory ;
                                                            break 'switch;
                                                        }
                                                        __v if __v
                                                            == (RTTIType_RTTI_BUILDINGTYPE
                                                                as i32) =>
                                                        {
                                                            genfactory = ( * (*PlayerPtr_88_get_mut()) ) . BuildingFactory ;
                                                            break 'switch;
                                                        }
                                                        _ => {
                                                            genfactory = -1_i32;
                                                            break 'switch;
                                                        }
                                                    }
                                                };
                                                let mut fnumber: i32 = (*context_sidebar).Column
                                                    [(c) as usize]
                                                    .Buildables
                                                    [(b) as usize]
                                                    .Factory;
                                                let mut spc: i32 = 0;
                                                let mut choice: *const ObjectTypeClass =
                                                    std::ptr::null();
                                                if ((buildable_type)
                                                    != (RTTIType_RTTI_SPECIAL as i32))
                                                {
                                                    choice = (unsafe {
                                                        Fetch_Techno_Type_190(
                                                            ((buildable_type) as RTTIType),
                                                            buildable_id,
                                                        )
                                                    }) as *const ObjectTypeClass;
                                                } else {
                                                    spc = buildable_id;
                                                }
                                                let mut factory: *mut FactoryClass =
                                                    std::ptr::null_mut();
                                                if ((fnumber) != (-1_i32)) {
                                                    factory = (unsafe {
                                                        TFixedIHeapClass_FactoryClass_ :: Raw_Ptr ( &raw mut (*Factories_100_get_mut()) , fnumber , )
                                                    });
                                                }
                                                if ((spc) == (0)) && (!(choice).is_null()) {
                                                    if ((fnumber) == (-1_i32))
                                                        && ((genfactory) != (-1_i32))
                                                    {
                                                        return std::ptr::null_mut();
                                                    }
                                                    if !(factory).is_null() {
                                                        if (unsafe {
                                                            FactoryClass::Has_Completed(
                                                                &raw mut (*(factory as *mut FactoryClass)),
                                                            )
                                                        }) {
                                                            let mut pending: *mut TechnoClass = (unsafe {
                                                                FactoryClass::Get_Object(
                                                                    &raw const (*(factory)
                                                                        .cast_const()),
                                                                )
                                                            });
                                                            if (!(!(pending).is_null()))
                                                                && ((unsafe {
                                                                    FactoryClass::Get_Special_Item(
                                                                        &raw const (*(factory)
                                                                            .cast_const()),
                                                                    )
                                                                }) != 0)
                                                            {
                                                            } else {
                                                                let mut builder : *mut BuildingClass = ( unsafe { TechnoClass :: Who_Can_Build_Me ( &raw const ( * ( pending ) .cast_const() ) , false , false , ) } ) ;
                                                                if !(!(builder).is_null()) {
                                                                    (unsafe {
                                                                        QueueClass_EventClass__64_ :: Add ( &raw mut (*OutList_97_get_mut()) , { let mut __v: EventClass = std::mem::zeroed(); EventClass::construct_2(&raw mut __v, EventClass_EventType_ABANDON , buildable_type , buildable_id ) ;
__v } , )
                                                                    });
                                                                    (unsafe {
                                                                        DLLExportClass::On_Speech ( ( (*PlayerPtr_88_get_mut()) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , )
                                                                    });
                                                                } else {
                                                                    if (((unsafe {
                                                                        (*pending).What_Am_I()
                                                                    })
                                                                        as i32)
                                                                        == (RTTIType_RTTI_BUILDING
                                                                            as i32))
                                                                    {
                                                                        return (pending
                                                                            as *mut BuildingClass);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    b.postfix_inc();
                                }
                            }
                        }
                        c.postfix_inc();
                    }
                }
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Place_Super_Weapon(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
        mut x: i32,
        mut y: i32,
    ) -> bool {
        if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32)) {
            return false;
        }
        let mut coord: u32 = (unsafe {
            MapClass::Pixel_To_Coord(
                &raw mut (*Map_91_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
        let mut weapon_type: SpecialWeaponType = ((buildable_id) as SpecialWeaponType);
        (unsafe {
            QueueClass_EventClass__64_::Add(
                &raw mut (*OutList_97_get_mut()),
                {
                    let mut __v: EventClass = std::mem::zeroed();
                    EventClass::construct_2(
                        &raw mut __v,
                        EventClass_EventType_SPECIAL_PLACE,
                        (weapon_type as i32),
                        (cell as i32),
                    );
                    __v
                },
            )
        });
        return true;
    }
pub unsafe fn Create_Control_Group(mut control_group_index: u8) -> bool {
        (unsafe { Handle_Team_189((control_group_index as i32), 2) });
        return true;
    }
pub unsafe fn Add_To_Control_Group(mut control_group_index: u8) -> bool {
        (unsafe { Handle_Team_189((control_group_index as i32), 1) });
        return true;
    }
pub unsafe fn Toggle_Control_Group_Selection(mut control_group_index: u8) -> bool {
        (unsafe { Handle_Team_189((control_group_index as i32), 0) });
        return true;
    }
pub unsafe fn Get_Shroud_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut shroud: *mut CNCShroudStruct = (buffer_in as *mut CNCShroudStruct);
        let mut memory_needed: u32 =
            (((::std::mem::size_of::<CNCShroudStruct>() as usize).wrapping_add(256_usize)) as u32);
        let mut entry_index: i32 = 0;
        let mut map_cell_x: i32 = (*Map_91_get_mut()).MapCellX;
        let mut map_cell_y: i32 = (*Map_91_get_mut()).MapCellY;
        let mut map_cell_width: i32 =
            (*Map_91_get_mut()).MapCellWidth;
        let mut map_cell_height: i32 =
            (*Map_91_get_mut()).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__17: while ((x) < (map_cell_width)) {
                            'for_body_15: {
                                let mut cell: i16 = (unsafe {
                                    XY_Cell_8(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                });
                                let mut coord: u32 = ((((unsafe { Cell_Coord_14(cell) }) as i64)
                                    & (4278255360_i64))
                                    as u32);
                                memory_needed = ((memory_needed as usize).wrapping_add(
                                    (::std::mem::size_of::<CNCShroudEntryStruct>() as usize),
                                )) as u32;
                                if ((memory_needed) >= (buffer_size)) {
                                    return false;
                                }
                                let mut xpixel: i32 = 0_i32;
                                let mut ypixel: i32 = 0_i32;
                                (unsafe {
                                    MapClass::Coord_To_Pixel(
                                        &raw mut (*Map_91_get_mut()),
                                        coord,
                                        &mut xpixel,
                                        &mut ypixel,
                                    )
                                });
                                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                    MapClass::operator_index(
                                        &raw mut (*Map_91_get_mut()),
                                        (unsafe { Coord_Cell_180(coord) }),
                                    )
                                }))
                                    as *mut CellClass);
                                let shroud_entry: *mut CNCShroudEntryStruct = &mut (*(*shroud)
                                    .Entries
                                    .as_mut_ptr()
                                    .add((entry_index) as usize));
                                (*shroud_entry).IsVisible = (unsafe {
                                    CellClass::Is_Visible(
                                        &raw const (*(cellptr).cast_const()),
                                        (*PlayerPtr_88_get_mut()),
                                    )
                                });
                                (*shroud_entry).IsMapped = (unsafe {
                                    CellClass::Is_Mapped(
                                        &raw const (*(cellptr).cast_const()),
                                        (*PlayerPtr_88_get_mut()),
                                    )
                                });
                                (*shroud_entry).IsJamming = false;
                                (*shroud_entry).ShadowIndex = (-1_i32 as c_char);
                                if !((*shroud_entry).IsMapped) {
                                    if (*shroud_entry).IsVisible {
                                        (*shroud_entry).ShadowIndex = ((unsafe {
                                            MapClass::Cell_Shadow(
                                                &raw mut (*Map_91_get_mut()),
                                                cell,
                                                (*PlayerPtr_88_get_mut()),
                                            )
                                        })
                                            as c_char);
                                    }
                                }
                                entry_index.postfix_inc();
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        (*shroud).Count = entry_index;
        return true;
    }
pub unsafe fn Get_Occupier_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        ();
        let mut occupiers: *mut CNCOccupierHeaderStruct =
            (buffer_in as *mut CNCOccupierHeaderStruct);
        let mut entry: *mut CNCOccupierEntryHeaderStruct =
            (occupiers.offset((1_u32) as isize) as *mut CNCOccupierEntryHeaderStruct);
        (*occupiers).Count = 0;
        let mut memory_needed: u32 = (::std::mem::size_of::<CNCOccupierHeaderStruct>() as u32);
        let mut map_cell_x: i32 = (*Map_91_get_mut()).MapCellX;
        let mut map_cell_y: i32 = (*Map_91_get_mut()).MapCellY;
        let mut map_cell_width: i32 =
            (*Map_91_get_mut()).MapCellWidth;
        let mut map_cell_height: i32 =
            (*Map_91_get_mut()).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__18: while ((x) < (map_cell_width)) {
                            'for_body_16: {
                                let mut cell: i16 = (unsafe {
                                    XY_Cell_8(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                });
                                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                    MapClass::operator_index(
                                        &raw mut (*Map_91_get_mut()),
                                        cell,
                                    )
                                }))
                                    as *mut CellClass);
                                let mut occupier_count: i32 = 0;
                                let cell_occupier: *mut ObjectClass = (unsafe {
                                    CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const()))
                                });
                                {
                                    let mut optr: *mut ObjectClass = cell_occupier;
                                    'loop__19: while !((optr).is_null()) {
                                        'for_body_17: {
                                            if (*optr).IsActive {
                                                occupier_count.postfix_inc();
                                            }
                                        }
                                        optr = (*optr).Next;
                                    }
                                }
                                memory_needed = ((memory_needed as usize).wrapping_add(
                                    (::std::mem::size_of::<CNCOccupierEntryHeaderStruct>()
                                        as usize)
                                        .wrapping_add(
                                            ((::std::mem::size_of::<CNCOccupierObjectStruct>()
                                                as usize)
                                                .wrapping_mul((occupier_count as usize))),
                                        ),
                                )) as u32;
                                if ((memory_needed) >= (buffer_size)) {
                                    return false;
                                }
                                let mut occupier: *mut CNCOccupierObjectStruct = (entry
                                    .offset((1_u32) as isize)
                                    as *mut CNCOccupierObjectStruct);
                                (*entry).Count = occupier_count;
                                {
                                    let mut optr: *mut ObjectClass = cell_occupier;
                                    'loop__20: while !((optr).is_null()) {
                                        'for_body_18: {
                                            if (*optr).IsActive {
                                                let mut object: CNCObjectStruct =
                                                    <CNCObjectStruct>::default();
                                                (unsafe {
                                                    DLLExportClass::Convert_Type(
                                                        (optr).cast_const(),
                                                        &mut object,
                                                    )
                                                });
                                                (*occupier).Type = object.Type;
                                                (*occupier).ID = object.ID;
                                                occupier.postfix_inc();
                                            }
                                        }
                                        optr = (*optr).Next;
                                    }
                                }
                                entry = (occupier.offset((1_u32) as isize)
                                    as *mut CNCOccupierEntryHeaderStruct);
                            }
                            {
                                x.postfix_inc();
                                { let mut __packed_v = (*occupiers).Count; let __packed_old = __packed_v.postfix_inc(); (*occupiers).Count = __packed_v; __packed_old }
                            };
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        return true;
    }
pub unsafe fn Get_Player_Info_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut player_info: *mut CNCPlayerInfoStruct = (buffer_in as *mut CNCPlayerInfoStruct);
        let mut memory_needed: u32 = (((::std::mem::size_of::<CNCPlayerInfoStruct>() as usize)
            .wrapping_add(32_usize)) as u32);
        if ((memory_needed) >= (buffer_size)) {
            return false;
        }
        (*player_info).GlyphxPlayerID = 0_u64;
        if (*PlayerPtr_88_get_mut()).is_null() {
            return false;
        }
        (unsafe {
            cnc_strncpy(
                (&mut (*player_info).Name[(0) as usize] as *mut c_char),
                ((*MPlayerNames_47_get_mut())
                    [(*CurrentLocalPlayerIndex_258_get_mut())
                        as usize]
                    .as_mut_ptr())
                .cast_const(),
                12_usize,
            )
        });
        (*player_info).Name[((12) - (1)) as usize] = (0 as c_char);
        (*player_info).House = ((*(*(*PlayerPtr_88_get_mut()))
            .Class)
            .House as u8);
        (*player_info).AllyFlags = (unsafe {
            HouseClass::Get_Ally_Flags(
                &raw mut (*(*PlayerPtr_88_get_mut())),
            )
        });
        (*player_info).ColorIndex = ((unsafe {
            MPlayerID_To_ColorIndex_78(
                ((*MPlayerID_45_get_mut())
                    [(*CurrentLocalPlayerIndex_258_get_mut())
                        as usize] as u16),
            )
        }) as i32);
        (*player_info).GlyphxPlayerID = player_id;
        (*player_info).HomeCellX = ((unsafe {
            Cell_X_12(
                (*MultiplayerStartPositions_261_get_mut())
                    [(*CurrentLocalPlayerIndex_258_get_mut())
                        as usize],
            )
        }) as u8);
        (*player_info).HomeCellY = ((unsafe {
            Cell_Y_13(
                (*MultiplayerStartPositions_261_get_mut())
                    [(*CurrentLocalPlayerIndex_258_get_mut())
                        as usize],
            )
        }) as u8);
        (*player_info).IsDefeated =
            (*(*PlayerPtr_88_get_mut())).IsDefeated;
        (*player_info).SpiedPowerFlags = 0_u32;
        (*player_info).SpiedMoneyFlags = 0_u32;
        (*player_info).IsRadarJammed = false;
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_109_get_mut()),
            )
        }) > (0))
        {
            let mut object: CNCObjectStruct = <CNCObjectStruct>::default();
            (unsafe {
                DLLExportClass::Convert_Type(
                    (unsafe {
                        SelectedObjectsType::operator_index(
                            &raw const (*CurrentObject_109_get_mut()),
                            0,
                        )
                    })
                    .cast_const(),
                    &mut object,
                )
            });
            (*player_info).SelectedID = object.ID;
            (*player_info).SelectedType = object.Type;
            let left: i32 = (*Map_91_get_mut()).MapCellX;
            let right: i32 = ((((*Map_91_get_mut())
                .MapCellX)
                + ((*Map_91_get_mut()).MapCellWidth))
                - (1));
            let top: i32 = (*Map_91_get_mut()).MapCellY;
            let bottom: i32 = ((((*Map_91_get_mut())
                .MapCellY)
                + ((*Map_91_get_mut()).MapCellHeight))
                - (1));
            let mut action_object: *mut ObjectClass = std::ptr::null_mut();
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*CurrentObject_109_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut object: *mut ObjectClass = (unsafe {
                            SelectedObjectsType::operator_index(
                                &raw const (*CurrentObject_109_get_mut()),
                                i,
                            )
                        });
                        if (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                        {
                            let mut techno: *mut TechnoClass = (object as *mut TechnoClass);
                            if (((*(unsafe {
                                TechnoClass::Techno_Type_Class(&raw const (*(techno).cast_const()))
                            }))
                            .Primary as i32)
                                != (WeaponType_WEAPON_NONE as i32))
                                || (((*(unsafe {
                                    TechnoClass::Techno_Type_Class(
                                        &raw const (*(techno).cast_const()),
                                    )
                                }))
                                .Secondary as i32)
                                    != (WeaponType_WEAPON_NONE as i32))
                            {
                                action_object = object;
                                break 'loop_;
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            if (action_object).is_null() {
                action_object = (unsafe {
                    SelectedObjectsType::operator_index(
                        &raw const (*CurrentObject_109_get_mut()),
                        0,
                    )
                });
            }
            let mut index: i32 = 0;
            {
                let mut y: i32 = top;
                'loop_: while ((y) <= (bottom)) {
                    'for_body: {
                        {
                            let mut x: i32 = left;
                            'loop__21: while ((x) <= (right)) {
                                'for_body_19: {
                                    (unsafe {
                                        let _type_: ActionType = (unsafe {
                                            ObjectClass::What_Action(
                                                &raw const (*(action_object).cast_const()),
                                                (unsafe { XY_Cell_8(x, y) }),
                                            )
                                        });
                                        let _object: *mut ObjectClass = if ((unsafe {
                                            SelectedObjectsType::Count(
                                                &raw const (*CurrentObject_109_get_mut()),
                                            )
                                        }) == (1))
                                        {
                                            action_object
                                        } else {
                                            std::ptr::null_mut()
                                        };
                                        let _target: u16 = (unsafe {
                                            As_Target_213((unsafe { XY_Cell_8(x, y) }))
                                        });
                                        DLLExportClass::Convert_Action_Type(
                                            _type_,
                                            _object,
                                            _target,
                                            &mut (*player_info).ActionWithSelected
                                                [(index) as usize],
                                        )
                                    });
                                }
                                {
                                    x.prefix_inc();
                                    index.prefix_inc()
                                };
                            }
                        }
                    }
                    y.prefix_inc();
                }
            }
            (*player_info).ActionWithSelectedCount =
                ((((*Map_91_get_mut()).MapCellWidth)
                    * ((*Map_91_get_mut()).MapCellHeight))
                    as u32);
        } else {
            (*player_info).SelectedID = -1_i32;
            (*player_info).SelectedType = DllObjectTypeEnum_UNKNOWN;
            (*player_info).ActionWithSelectedCount = 0_u32;
        }
        (*player_info).ScreenShake = ((unsafe {
            HouseClass_ScreenShakeStub::to_i32(
                &raw const (*(*PlayerPtr_88_get_mut()))
                    .ScreenShakeTime,
            )
        }) as u32);
        return true;
    }
pub unsafe fn Get_Dynamic_Map_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        player_id;
        let mut dynamic_map: *mut CNCDynamicMapStruct = (buffer_in as *mut CNCDynamicMapStruct);
        let mut memory_needed: u32 = (((::std::mem::size_of::<CNCDynamicMapStruct>() as usize)
            .wrapping_add(256_usize)) as u32);
        let mut entry_index: i32 = 0;
        let mut map_cell_x: i32 = (*Map_91_get_mut()).MapCellX;
        let mut map_cell_y: i32 = (*Map_91_get_mut()).MapCellY;
        let mut map_cell_width: i32 =
            (*Map_91_get_mut()).MapCellWidth;
        let mut map_cell_height: i32 =
            (*Map_91_get_mut()).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        let mut cell_index: i32 = 0;
        let mut debug_output: bool = false;
        (unsafe { DLLExportClass::Adjust_Internal_View(true) });
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__22: while ((x) < (map_cell_width)) {
                            'for_body_20: {
                                let mut cell: i16 = (unsafe {
                                    XY_Cell_8(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                });
                                let mut coord: u32 = ((((unsafe { Cell_Coord_14(cell) }) as i64)
                                    & (4278255360_i64))
                                    as u32);
                                memory_needed = ((memory_needed as usize).wrapping_add(
                                    ((::std::mem::size_of::<CNCDynamicMapEntryStruct>() as usize)
                                        .wrapping_mul(2_usize)
                                        as usize),
                                )) as u32;
                                if ((memory_needed) >= (buffer_size)) {
                                    return false;
                                }
                                let mut xpixel: i32 = 0_i32;
                                let mut ypixel: i32 = 0_i32;
                                if (unsafe {
                                    MapClass::Coord_To_Pixel(
                                        &raw mut (*Map_91_get_mut()),
                                        coord,
                                        &mut xpixel,
                                        &mut ypixel,
                                    )
                                }) {
                                    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                        MapClass::operator_index(
                                            &raw mut (*Map_91_get_mut()),
                                            (unsafe { Coord_Cell_180(coord) }),
                                        )
                                    }))
                                        as *mut CellClass);
                                    if ((((*GameToPlay_34_get_mut()) as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                        || ((*cellptr).IsVisible))
                                        || (*Debug_Unshroud_58_get_mut())
                                    {
                                        (unsafe {
                                            DLLExportClass::Cell_Class_Draw_It(
                                                dynamic_map,
                                                &mut entry_index,
                                                cellptr,
                                                xpixel,
                                                ypixel,
                                                debug_output,
                                            )
                                        });
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        if (entry_index != 0) {
            (*_call_count_328_get_mut()).postfix_inc();
        }
        (*dynamic_map).Count = entry_index;
        (*dynamic_map).VortexActive = false;
        return true;
    }
pub unsafe fn Cell_Class_Draw_It(
        mut dynamic_map: *mut CNCDynamicMapStruct,
        entry_index: *mut i32,
        mut cell_ptr: *mut CellClass,
        mut xpixel: i32,
        mut ypixel: i32,
        mut debug_output: bool,
    ) {
        let mut cell: i16 =
            (unsafe { CellClass::Cell_Number(&raw const (*(cell_ptr).cast_const())) });
        if (((*cell_ptr).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
            let smudge_type: *const SmudgeTypeClass =
                (unsafe { SmudgeTypeClass::As_Reference((*cell_ptr).Smudge) });
            if !((unsafe { SmudgeTypeClass::Get_Image_Data(&raw const (*(smudge_type as *const SmudgeTypeClass))) }).is_null())
            {
                if debug_output {
                    (*IsTheaterShape_63_get_mut()) = true;
                    (unsafe { Debug_Write_Shape_Type_297((smudge_type as *const ObjectTypeClass), 0) });
                    (*IsTheaterShape_63_get_mut()) = false;
                }
                let smudge_entry: *mut CNCDynamicMapEntryStruct = &mut (*(*dynamic_map)
                    .Entries
                    .as_mut_ptr()
                    .add(((*entry_index).postfix_inc()) as usize));
                (unsafe {
                    cnc_strncpy(
                        (*smudge_entry).AssetName.as_mut_ptr(),
                        (*smudge_type).IniName,
                        16_usize,
                    )
                });
                (*smudge_entry).AssetName[((16) - (1)) as usize] = (0 as c_char);
                (*smudge_entry).Type = ((*cell_ptr).Smudge as i16);
                (*smudge_entry).Owner = ((*cell_ptr).Owner as c_char);
                (*smudge_entry).DrawFlags = (ShapeFlagConstants_SHAPE_WIN_REL as i32);
                (*smudge_entry).PositionX = xpixel;
                (*smudge_entry).PositionY = ypixel;
                (*smudge_entry).Width = ((unsafe {
                    Get_Build_Frame_Width_200(
                        (unsafe { SmudgeTypeClass::Get_Image_Data(&raw const (*(smudge_type as *const SmudgeTypeClass))) }),
                    )
                }) as i32);
                (*smudge_entry).Height = ((unsafe {
                    Get_Build_Frame_Height_201(
                        (unsafe { SmudgeTypeClass::Get_Image_Data(&raw const (*(smudge_type as *const SmudgeTypeClass))) }),
                    )
                }) as i32);
                (*smudge_entry).CellX = ((unsafe { Cell_X_12(cell) }) as u8);
                (*smudge_entry).CellY = ((unsafe { Cell_Y_13(cell) }) as u8);
                (*smudge_entry).ShapeIndex = (*cell_ptr).SmudgeData;
                (*smudge_entry).IsSmudge = true;
                (*smudge_entry).IsOverlay = false;
                (*smudge_entry).IsResource = false;
                (*smudge_entry).IsSellable = false;
                (*smudge_entry).IsTheaterShape = true;
                (*smudge_entry).IsFlag = false;
            }
        }
        if (((*cell_ptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let overlay_type: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cell_ptr).Overlay) });
            if !((unsafe { OverlayTypeClass::Get_Image_Data(&raw const (*(overlay_type as *const OverlayTypeClass))) })
                .is_null())
            {
                let overlay_entry: *mut CNCDynamicMapEntryStruct = &mut (*(*dynamic_map)
                    .Entries
                    .as_mut_ptr()
                    .add(((*entry_index).postfix_inc()) as usize));
                if debug_output {
                    (*IsTheaterShape_63_get_mut()) =
                        (*overlay_type).IsTheater;
                    (unsafe { Debug_Write_Shape_Type_297((overlay_type as *const ObjectTypeClass), 0) });
                    (*IsTheaterShape_63_get_mut()) = false;
                }
                (unsafe {
                    cnc_strncpy(
                        (*overlay_entry).AssetName.as_mut_ptr(),
                        (*overlay_type).IniName,
                        16_usize,
                    )
                });
                (*overlay_entry).AssetName[((16) - (1)) as usize] = (0 as c_char);
                (*overlay_entry).Type = ((*cell_ptr).Overlay as i16);
                (*overlay_entry).Owner = ((*cell_ptr).Owner as c_char);
                (*overlay_entry).DrawFlags = (((ShapeFlagConstants_SHAPE_CENTER as i32)
                    | (ShapeFlagConstants_SHAPE_WIN_REL as i32))
                    | (ShapeFlagConstants_SHAPE_GHOST as i32));
                (*overlay_entry).PositionX = ((xpixel) + ((24) >> (1)));
                (*overlay_entry).PositionY = ((ypixel) + ((24) >> (1)));
                (*overlay_entry).Width = ((unsafe {
                    Get_Build_Frame_Width_200(
                        (unsafe { OverlayTypeClass::Get_Image_Data(&raw const (*(overlay_type as *const OverlayTypeClass))) }),
                    )
                }) as i32);
                (*overlay_entry).Height = ((unsafe {
                    Get_Build_Frame_Height_201(
                        (unsafe { OverlayTypeClass::Get_Image_Data(&raw const (*(overlay_type as *const OverlayTypeClass))) }),
                    )
                }) as i32);
                (*overlay_entry).CellX = ((unsafe { Cell_X_12(cell) }) as u8);
                (*overlay_entry).CellY = ((unsafe { Cell_Y_13(cell) }) as u8);
                (*overlay_entry).ShapeIndex = (*cell_ptr).OverlayData;
                (*overlay_entry).IsSmudge = false;
                (*overlay_entry).IsOverlay = true;
                (*overlay_entry).IsResource = (((*overlay_entry).Type as i32)
                    >= (OverlayType_OVERLAY_TIBERIUM1 as i32))
                    && (((*overlay_entry).Type as i32) <= (OverlayType_OVERLAY_TIBERIUM12 as i32));
                (*overlay_entry).IsSellable = (((*overlay_entry).Type as i32)
                    >= (OverlayType_OVERLAY_SANDBAG_WALL as i32))
                    && (((*overlay_entry).Type as i32) <= (OverlayType_OVERLAY_WOOD_WALL as i32));
                (*overlay_entry).IsTheaterShape = (*overlay_type).IsTheater;
                (*overlay_entry).IsFlag = false;
            }
        }
        if (*cell_ptr).IsFlagged {
            let mut image_data: *const c_void =
                (unsafe { MixFileClass::Retrieve(c"FLAGFLY.SHP".as_ptr()) });
            if !((image_data).is_null()) {
                let flag_entry: *mut CNCDynamicMapEntryStruct = &mut (*(*dynamic_map)
                    .Entries
                    .as_mut_ptr()
                    .add(((*entry_index).postfix_inc()) as usize));
                (unsafe {
                    cnc_strncpy(
                        (*flag_entry).AssetName.as_mut_ptr(),
                        c"FLAGFLY".as_ptr(),
                        16_usize,
                    )
                });
                (*flag_entry).AssetName[((16) - (1)) as usize] = (0 as c_char);
                (*flag_entry).Type = (-1_i32 as i16);
                (*flag_entry).Owner = ((*cell_ptr).Owner as c_char);
                (*flag_entry).DrawFlags = (((ShapeFlagConstants_SHAPE_CENTER as i32)
                    | (ShapeFlagConstants_SHAPE_GHOST as i32))
                    | (ShapeFlagConstants_SHAPE_FADING as i32));
                (*flag_entry).PositionX = ((xpixel) + ((24) / (2)));
                (*flag_entry).PositionY = ((ypixel) + ((24) / (2)));
                (*flag_entry).Width = ((unsafe { Get_Build_Frame_Width_200(image_data) }) as i32);
                (*flag_entry).Height = ((unsafe { Get_Build_Frame_Height_201(image_data) }) as i32);
                (*flag_entry).CellX = ((unsafe { Cell_X_12(cell) }) as u8);
                (*flag_entry).CellY = ((unsafe { Cell_Y_13(cell) }) as u8);
                (*flag_entry).ShapeIndex =
                    (((*Frame_22_get_mut()) % (14)) as u8);
                (*flag_entry).IsSmudge = false;
                (*flag_entry).IsOverlay = false;
                (*flag_entry).IsResource = false;
                (*flag_entry).IsSellable = false;
                (*flag_entry).IsTheaterShape = false;
                (*flag_entry).IsFlag = true;
            }
        }
    }
pub unsafe fn Glyphx_Queue_AI() {
        'loop_: while ((*OutList_97_get_mut()).Count != 0) {
            (*(unsafe {
                QueueClass_EventClass__64_::First(
                    &raw mut (*OutList_97_get_mut()),
                )
            }))
            .IsExecuted = false;
            if !(unsafe {
                QueueClass_EventClass__512_::Add(
                    &raw mut (*DoList_98_get_mut()),
                    (*(unsafe {
                        QueueClass_EventClass__64_::First(
                            &raw mut (*OutList_97_get_mut()),
                        )
                    })),
                )
            }) {}
            (unsafe {
                QueueClass_EventClass__64_::Next(
                    &raw mut (*OutList_97_get_mut()),
                )
            });
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    let mut house: i32 = 0_i32;
                    let mut housep: *mut HouseClass = std::ptr::null_mut();
                    house = (*MPlayerHouses_46_get_mut())
                        [(i) as usize];
                    housep = (unsafe { HouseClass::As_Pointer(house) });
                    if !(!(housep).is_null()) {
                        break 'for_body;
                    }
                    if !((*housep).IsHuman) {
                        break 'for_body;
                    }
                    {
                        let mut j: i32 = 0;
                        'loop__23: while ((j)
                            < ((*DoList_98_get_mut()).Count))
                        {
                            'for_body_21: {
                                if (!((*(unsafe {
                                    QueueClass_EventClass__512_::operator_index(
                                        &raw mut (*DoList_98_get_mut()),
                                        j,
                                    )
                                }))
                                .IsExecuted))
                                    && (((*Frame_22_get_mut())
                                        as u32)
                                        >= ((*(unsafe {
                                            QueueClass_EventClass__512_::operator_index(
                                                &raw mut (*DoList_98_get_mut()),
                                                j,
                                            )
                                        }))
                                        .Frame))
                                {
                                    (unsafe {
                                        EventClass::Execute(
                                            &raw mut (*(unsafe {
                                                QueueClass_EventClass__512_::operator_index(
                                                    &raw mut (*DoList_98_get_mut()),
                                                    j,
                                                )
                                            })),
                                        )
                                    });
                                    (*(unsafe {
                                        QueueClass_EventClass__512_::operator_index(
                                            &raw mut (*DoList_98_get_mut()),
                                            j,
                                        )
                                    }))
                                    .IsExecuted = true;
                                }
                            }
                            j.postfix_inc();
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        'loop_: while ((*DoList_98_get_mut()).Count != 0) {
            if ((*(unsafe {
                QueueClass_EventClass__512_::First(
                    &raw mut (*DoList_98_get_mut()),
                )
            }))
            .IsExecuted)
                || (((*Frame_22_get_mut()) as u32)
                    > ((*(unsafe {
                        QueueClass_EventClass__512_::First(
                            &raw mut (*DoList_98_get_mut()),
                        )
                    }))
                    .Frame))
            {
                (unsafe {
                    QueueClass_EventClass__512_::Next(
                        &raw mut (*DoList_98_get_mut()),
                    )
                });
            } else {
                break;
            }
        }
    }
pub unsafe fn Reset_Sidebars() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*MPlayerHouses_46_get_mut())
                                [(i) as usize],
                        )
                    });
                    (unsafe {
                        SidebarGlyphxClass::Init_Clear(
                            &raw mut (*MultiplayerSidebars_260_get_mut())[(i) as usize],
                            player_ptr,
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Player_Context(mut glyphx_player_id: u64, mut force: bool) -> bool {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            if !(*PlayerPtr_88_get_mut()).is_null() {
                (unsafe {
                    SelectedObjectsType::Set_Active_Context(
                        &raw mut (*CurrentObject_109_get_mut()),
                        (*(*(*PlayerPtr_88_get_mut())).Class)
                            .House,
                    )
                });
            }
            return true;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    if (((*GlyphxPlayerIDs_251_get_mut())
                        [(i) as usize])
                        == (glyphx_player_id))
                    {
                        if (!(force))
                            && ((i)
                                == (*CurrentLocalPlayerIndex_258_get_mut()))
                        {
                            return true;
                        }
                        (*MPlayerLocalID_36_get_mut()) =
                            (*MPlayerID_45_get_mut())
                                [(i) as usize];
                        (*PlayerPtr_88_get_mut()) = (unsafe {
                            HouseClass::As_Pointer(
                                (*MPlayerHouses_46_get_mut())
                                    [(i) as usize],
                            )
                        });
                        (unsafe {
                            SelectedObjectsType::Set_Active_Context(
                                &raw mut (*CurrentObject_109_get_mut()),
                                (*(*(*PlayerPtr_88_get_mut()))
                                .Class)
                                    .House,
                            )
                        });
                        (*CurrentLocalPlayerIndex_258_get_mut()) = i;
                        return true;
                    }
                }
                i.postfix_inc();
            }
        }
        return false;
    }
pub unsafe fn Reset_Player_Context() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    (*PlacementType_262_get_mut())
                        [(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
        (*CurrentLocalPlayerIndex_258_get_mut()) = 0;
        (unsafe {
            SelectedObjectsType::Clear_All(
                &raw mut (*CurrentObject_109_get_mut()),
            )
        });
    }
pub unsafe fn Logic_Switch_Player_Context_69(mut object: *mut ObjectClass) {
        if (object).is_null() {
            return;
        }
        if !(unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }) {
            return;
        }
        let mut tech: *mut TechnoClass = (object as *mut TechnoClass);
        (unsafe { DLLExportClass::Logic_Switch_Player_Context_70((*tech).House) });
    }
pub unsafe fn Logic_Switch_Player_Context_70(mut house: *mut HouseClass) {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (unsafe {
                SelectedObjectsType::Set_Active_Context(
                    &raw mut (*CurrentObject_109_get_mut()),
                    (*(*(*PlayerPtr_88_get_mut())).Class)
                        .House,
                )
            });
            return;
        }
        if (house).is_null() {
            return;
        }
        let mut house_type: i32 = (*(*house).Class).House;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    if ((house_type)
                        == ((*MPlayerHouses_46_get_mut())
                            [(i) as usize]))
                    {
                        if ((i)
                            == (*CurrentLocalPlayerIndex_258_get_mut()))
                        {
                            return;
                        }
                        (*MPlayerLocalID_36_get_mut()) =
                            (*MPlayerID_45_get_mut())
                                [(i) as usize];
                        (*PlayerPtr_88_get_mut()) = (unsafe {
                            HouseClass::As_Pointer(
                                (*MPlayerHouses_46_get_mut())
                                    [(i) as usize],
                            )
                        });
                        (unsafe {
                            SelectedObjectsType::Set_Active_Context(
                                &raw mut (*CurrentObject_109_get_mut()),
                                (*(*(*PlayerPtr_88_get_mut()))
                                .Class)
                                    .House,
                            )
                        });
                        (*CurrentLocalPlayerIndex_258_get_mut()) = i;
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Calculate_Start_Positions() {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (*MultiplayerStartPositions_261_get_mut())
                [(0) as usize] =
                (*Views_239_get_mut())[(0) as usize];
            return;
        }
        let mut player_ptr: *mut HouseClass =
            (*PlayerPtr_88_get_mut());
        (*ScenarioInit_27_get_mut()).postfix_inc();
        let mut old_tac: u32 =
            (*Map_91_get_mut()).TacticalCoord;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    (*PlayerPtr_88_get_mut()) = (unsafe {
                        HouseClass::As_Pointer(
                            (*MPlayerHouses_46_get_mut())
                                [(i) as usize],
                        )
                    });
                    if !(*PlayerPtr_88_get_mut()).is_null() {
                        let mut x: i32 = 0_i32;
                        let mut y: i32 = 0_i32;
                        (unsafe {
                            MapClass::Compute_Start_Pos(
                                &raw mut (*Map_91_get_mut()),
                                &mut x,
                                &mut y,
                            )
                        });
                        (*MultiplayerStartPositions_261_get_mut())[(i) as usize] = (unsafe { XY_Cell_8(x, y) });
                    }
                }
                i.postfix_inc();
            }
        }
        (*Map_91_get_mut()).TacticalCoord = old_tac;
        (*ScenarioInit_27_get_mut()).postfix_dec();
        (*PlayerPtr_88_get_mut()) = player_ptr;
    }
pub unsafe fn Get_GlyphX_Player_ID(mut house: *const HouseClass) -> i64 {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            return 0_i64;
        }
        if (house).is_null() {
            return 0_i64;
        }
        let mut house_type: i32 = (*(*house).Class).House;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    if ((house_type)
                        == ((*MPlayerHouses_46_get_mut())
                            [(i) as usize]))
                    {
                        return ((*GlyphxPlayerIDs_251_get_mut())[(i) as usize] as i64);
                    }
                }
                i.postfix_inc();
            }
        }
        return 0_i64;
    }
pub unsafe fn Adjust_Internal_View(mut force_ignore_view_constraints: bool) {
        if (!(force_ignore_view_constraints))
            && (unsafe { DLLExportClass::Legacy_Render_Enabled() })
        {
            (*IgnoreViewConstraints_92_get_mut()) = false;
            return;
        }
        (*IgnoreViewConstraints_92_get_mut()) = true;
    }
pub unsafe fn Get_Current_Context_Sidebar(
        mut player_ptr: *mut HouseClass,
    ) -> *mut SidebarGlyphxClass {
        if !(player_ptr).is_null() {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*MPlayerCount_37_get_mut()))
                {
                    'for_body: {
                        if ((player_ptr)
                            == (unsafe {
                                HouseClass::As_Pointer(
                                    (*MPlayerHouses_46_get_mut())[(i) as usize],
                                )
                            }))
                        {
                            return (&mut (*MultiplayerSidebars_260_get_mut())[(i) as usize]
                                as *mut SidebarGlyphxClass);
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        return (&mut (*MultiplayerSidebars_260_get_mut())
            [(*CurrentLocalPlayerIndex_258_get_mut()) as usize]
            as *mut SidebarGlyphxClass);
    }
pub unsafe fn Repair_Mode(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        (unsafe { Unselect_All_191() });
    }
pub unsafe fn Repair(mut player_id: u64, mut object_id: i32) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut target: u16 = (unsafe { Build_Target_214(KindType_KIND_BUILDING, object_id) });
        if ((target as i32) != ((0_u16) as i32)) {
            let mut building: *mut BuildingClass = (unsafe { As_Building_211(target, true) });
            if !(building).is_null() {
                if !((*building).IsActive) {
                    (unsafe {
                        GlyphX_Debug_Print_277(
                            c"DLLExportClass::Repair -- trying to repair a non-active building"
                                .as_ptr(),
                        )
                    });
                } else {
                    if (((!(building).is_null())
                        && (unsafe { ObjectClass::Can_Repair(&raw const (*(building as *const ObjectClass))) }))
                        && (!((*building).House).is_null()))
                        && (((*(*(*building).House).Class).House)
                            == ((*(*(*PlayerPtr_88_get_mut()))
                            .Class)
                                .House))
                    {
                        (unsafe { BuildingClass::Repair(&raw mut (*(building as *mut BuildingClass)), -1_i32) });
                    }
                }
            }
        }
    }
pub unsafe fn Sell_Mode(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        (unsafe { Unselect_All_191() });
    }
pub unsafe fn Sell(mut player_id: u64, mut object_id: i32) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut target: u16 = (unsafe { Build_Target_214(KindType_KIND_BUILDING, object_id) });
        if ((target as i32) != ((0_u16) as i32)) {
            let mut building: *mut BuildingClass = (unsafe { As_Building_211(target, true) });
            if !(building).is_null() {
                if !((*building).IsActive) {
                    (unsafe {
                        GlyphX_Debug_Print_277(
                            c"DLLExportClass::Sell -- trying to sell a non-active building"
                                .as_ptr(),
                        )
                    });
                } else {
                    if (!((*building).House).is_null())
                        && (((*(*(*building).House).Class).House)
                            == ((*(*(*PlayerPtr_88_get_mut()))
                            .Class)
                                .House))
                    {
                        (unsafe { BuildingClass::Sell_Back(&raw mut (*(building as *mut BuildingClass)), 1) });
                    }
                }
            }
        }
    }
pub unsafe fn Repair_Sell_Cancel(mut player_id: u64) {}
pub unsafe fn Scatter_Selected(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_109_get_mut()),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*CurrentObject_109_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut tech: *const ObjectClass = (unsafe {
                            SelectedObjectsType::operator_index(
                                &raw const (*CurrentObject_109_get_mut()),
                                index,
                            )
                        })
                        .cast_const();
                        if (!(tech).is_null())
                            && (unsafe { ObjectClass::Can_Player_Move(&raw const (*(tech as *const ObjectClass))) })
                        {
                            (unsafe {
                                QueueClass_EventClass__64_::Add(
                                    &raw mut (*OutList_97_get_mut()),
                                    {
                                        let mut __v: EventClass = std::mem::zeroed();
                                        EventClass::construct_3(
                                            &raw mut __v,
                                            EventClass_EventType_SCATTER,
                                            (unsafe { ObjectClass::As_Target(&raw const (*(tech as *const ObjectClass))) }),
                                        );
                                        __v
                                    },
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Select_Next_Unit(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut obj: *mut ObjectClass = (unsafe {
            MapClass::Next_Object(
                &raw mut (*Map_91_get_mut()),
                if ((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*CurrentObject_109_get_mut()),
                    )
                }) != 0)
                {
                    (unsafe {
                        SelectedObjectsType::operator_index(
                            &raw const (*CurrentObject_109_get_mut()),
                            0,
                        )
                    })
                } else {
                    std::ptr::null_mut()
                },
            )
        });
        if !(obj).is_null() {
            (unsafe { Unselect_All_191() });
            (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass))) });
            let mut center: u32 = (unsafe {
                MapClass::Center_Map(
                    &raw mut (*Map_91_get_mut()),
                )
            });
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*Map_91_get_mut()),
                    true,
                )
            });
            if (center != 0) {
                (unsafe {
                    let _coord_x: i32 = (unsafe { Coord_X_10(center) });
                    let _coord_y: i32 = (unsafe { Coord_Y_11(center) });
                    DLLExportClass::On_Center_Camera(
                        (*PlayerPtr_88_get_mut()).cast_const(),
                        _coord_x,
                        _coord_y,
                    )
                });
            }
        }
    }
pub unsafe fn Select_Previous_Unit(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut obj: *mut ObjectClass = (unsafe {
            MapClass::Prev_Object(
                &raw mut (*Map_91_get_mut()),
                if ((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*CurrentObject_109_get_mut()),
                    )
                }) != 0)
                {
                    (unsafe {
                        SelectedObjectsType::operator_index(
                            &raw const (*CurrentObject_109_get_mut()),
                            0,
                        )
                    })
                } else {
                    std::ptr::null_mut()
                },
            )
        });
        if !(obj).is_null() {
            (unsafe { Unselect_All_191() });
            (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass))) });
            let mut center: u32 = (unsafe {
                MapClass::Center_Map(
                    &raw mut (*Map_91_get_mut()),
                )
            });
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*Map_91_get_mut()),
                    true,
                )
            });
            if (center != 0) {
                (unsafe {
                    let _coord_x: i32 = (unsafe { Coord_X_10(center) });
                    let _coord_y: i32 = (unsafe { Coord_Y_11(center) });
                    DLLExportClass::On_Center_Camera(
                        (*PlayerPtr_88_get_mut()).cast_const(),
                        _coord_x,
                        _coord_y,
                    )
                });
            }
        }
    }
pub unsafe fn Selected_Guard_Mode(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_109_get_mut()),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*CurrentObject_109_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut tech: *const ObjectClass = (unsafe {
                            SelectedObjectsType::operator_index(
                                &raw const (*CurrentObject_109_get_mut()),
                                index,
                            )
                        })
                        .cast_const();
                        if (!(tech).is_null())
                            && (unsafe { ObjectClass::Can_Player_Fire(&raw const (*(tech as *const ObjectClass))) })
                        {
                            if (unsafe { ObjectClass::Can_Player_Move(&raw const (*(tech as *const ObjectClass))) }) {
                                (unsafe {
                                    QueueClass_EventClass__64_::Add(
                                        &raw mut (*OutList_97_get_mut()),
                                        {
                                            let mut __v: EventClass = std::mem::zeroed();
                                            EventClass::construct_5(
                                                &raw mut __v,
                                                (unsafe {
                                                    ObjectClass::As_Target(&raw const (*(tech as *const ObjectClass)))
                                                }),
                                                MissionType_MISSION_GUARD_AREA,
                                            );
                                            __v
                                        },
                                    )
                                });
                            } else {
                                (unsafe {
                                    QueueClass_EventClass__64_::Add(
                                        &raw mut (*OutList_97_get_mut()),
                                        {
                                            let mut __v: EventClass = std::mem::zeroed();
                                            EventClass::construct_5(
                                                &raw mut __v,
                                                (unsafe {
                                                    ObjectClass::As_Target(&raw const (*(tech as *const ObjectClass)))
                                                }),
                                                MissionType_MISSION_GUARD,
                                            );
                                            __v
                                        },
                                    )
                                });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Selected_Stop(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_109_get_mut()),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*CurrentObject_109_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut tech: *const ObjectClass = (unsafe {
                            SelectedObjectsType::operator_index(
                                &raw const (*CurrentObject_109_get_mut()),
                                index,
                            )
                        })
                        .cast_const();
                        if (!(tech).is_null())
                            && ((unsafe { ObjectClass::Can_Player_Move(&raw const (*(tech as *const ObjectClass))) })
                                || ((unsafe { ObjectClass::Can_Player_Fire(&raw const (*(tech as *const ObjectClass))) })
                                    && (((unsafe { (*tech).What_Am_I() }) as i32)
                                        != (RTTIType_RTTI_BUILDING as i32))))
                        {
                            (unsafe {
                                QueueClass_EventClass__64_::Add(
                                    &raw mut (*OutList_97_get_mut()),
                                    {
                                        let mut __v: EventClass = std::mem::zeroed();
                                        EventClass::construct_3(
                                            &raw mut __v,
                                            EventClass_EventType_IDLE,
                                            (unsafe { ObjectClass::As_Target(&raw const (*(tech as *const ObjectClass))) }),
                                        );
                                        __v
                                    },
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Units_Queued_Movement_Toggle(mut _a0: u64, mut _a1: bool) {}
pub unsafe fn Team_Units_Formation_Toggle_On(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
    }
pub unsafe fn Try_Debug_Spawn_Unlimbo(
        mut techno: *mut TechnoClass,
        cell_x: *mut i32,
        cell_y: *mut i32,
    ) -> bool {
        if !(techno).is_null() {
            let mut map_cell_x: i32 =
                (*Map_91_get_mut()).MapCellX;
            let mut map_cell_y: i32 =
                (*Map_91_get_mut()).MapCellY;
            let mut map_cell_right: i32 = ((map_cell_x)
                + ((*Map_91_get_mut()).MapCellWidth));
            let mut map_cell_bottom: i32 = ((map_cell_y)
                + ((*Map_91_get_mut()).MapCellHeight));
            map_cell_right = (unsafe { dll_min_245(map_cell_right, ((*cell_x) + (26))) });
            let mut try_x: i32 = (*cell_x);
            let mut try_y: i32 = (*cell_y);
            'loop_: while ((try_y) < (map_cell_bottom)) {
                let mut cell: i16 = (unsafe { XY_Cell_8(try_x, try_y) });
                if (unsafe {
                    ObjectClass::Unlimbo(
                        &raw mut (*(techno as *mut ObjectClass)),
                        (unsafe { Cell_Coord_14(cell) }),
                        DirType_DIR_N,
                    )
                }) {
                    try_x.postfix_inc();
                    if ((try_x) > ((map_cell_right) - (2))) {
                        try_x = (*cell_x);
                        try_y.postfix_inc();
                    }
                    (*cell_x) = try_x;
                    (*cell_y) = try_y;
                    return true;
                }
                try_x.postfix_inc();
                if ((try_x) > ((map_cell_right) - (2))) {
                    try_x = (*cell_x);
                    try_y.postfix_inc();
                }
            }
            (*cell_x) = try_x;
            (*cell_y) = try_y;
        }
        return false;
    }
pub unsafe fn Debug_Spawn_All(mut x: i32, mut y: i32) {
        let mut map_cell_x: i32 = (*Map_91_get_mut()).MapCellX;
        let mut map_cell_y: i32 = (*Map_91_get_mut()).MapCellY;
        let mut map_cell_bottom: i32 = ((map_cell_y)
            + ((*Map_91_get_mut()).MapCellHeight));
        let mut origin_x: i32 = ((map_cell_x) + (2));
        let mut origin_y: i32 = ((map_cell_y) + (2));
        if ((x) != (0)) || ((y) != (0)) {
            let mut screen_cell: i16 = (unsafe {
                Coord_Cell_180(
                    (unsafe {
                        MapClass::Pixel_To_Coord(
                            &raw mut (*Map_91_get_mut()),
                            x,
                            y,
                        )
                    }),
                )
            });
            origin_x = (unsafe { Cell_X_12(screen_cell) });
            origin_y = (unsafe { Cell_Y_13(screen_cell) });
        }
        let mut try_x: i32 = origin_x;
        let mut try_y: i32 = origin_y;
        let mut house: i32 =
            (*(*(*PlayerPtr_88_get_mut())).Class).House;
        {
            let mut sindex: i32 = (anon_1_STRUCT_FIRST as i32);
            'loop_: while ((sindex) < (anon_1_STRUCT_COUNT as i32)) {
                'for_body: {
                    let building_type: *const BuildingTypeClass =
                        (unsafe { BuildingTypeClass::As_Reference(sindex) });
                    if (*building_type).IsBuildable {
                        let mut building: *mut BuildingClass = {
                            let mut __p: *mut BuildingClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            BuildingClass::construct_2(__p, building_type, house);
                            __p
                        };
                        if !(building).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop__24: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(building as *mut TechnoClass, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                sindex.postfix_inc();
            }
        }
        {
            let mut index: i32 = (anon_3_UNIT_FIRST as i32);
            'loop_: while ((index) < (anon_3_UNIT_COUNT as i32)) {
                'for_body: {
                    let unit_type: *const UnitTypeClass =
                        (unsafe { UnitTypeClass::As_Reference(index) });
                    if (*unit_type).IsBuildable {
                        let mut unit: *mut UnitClass = ((unsafe {
                            (*unit_type).Create_One_Of(
                                (*PlayerPtr_88_get_mut()),
                            )
                        })
                            as *mut UnitClass);
                        if !(unit).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop__25: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(unit as *mut TechnoClass, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        {
            let mut index: i32 = (anon_2_INFANTRY_FIRST as i32);
            'loop_: while ((index) < (anon_2_INFANTRY_COUNT as i32)) {
                'for_body: {
                    let infantry_type: *const InfantryTypeClass =
                        (unsafe { InfantryTypeClass::As_Reference(index) });
                    if (*infantry_type).IsBuildable {
                        let mut inf: *mut InfantryClass = ((unsafe {
                            (*infantry_type).Create_One_Of(
                                (*PlayerPtr_88_get_mut()),
                            )
                        })
                            as *mut InfantryClass);
                        if !(inf).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop__26: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(inf as *mut TechnoClass, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        {
            let mut index: i32 = (anon_4_AIRCRAFT_FIRST as i32);
            'loop_: while ((index) < (anon_4_AIRCRAFT_COUNT as i32)) {
                'for_body: {
                    let aircraft_type: *const AircraftTypeClass =
                        (unsafe { AircraftTypeClass::As_Reference(index) });
                    if (*aircraft_type).IsBuildable {
                        let mut air: *mut AircraftClass = ((unsafe {
                            (*aircraft_type).Create_One_Of(
                                (*PlayerPtr_88_get_mut()),
                            )
                        })
                            as *mut AircraftClass);
                        if !(air).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop__27: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(air as *mut TechnoClass, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Debug_Spawn_Unit(
        mut object_name: *const c_char,
        mut x: i32,
        mut y: i32,
        mut enemy: bool,
    ) {
        if (object_name).is_null() {
            return;
        }
        if ((cnc_strlen(object_name)) == (0_usize)) {
            return;
        }
        let mut coord: u32 = (unsafe {
            MapClass::Pixel_To_Coord(
                &raw mut (*Map_91_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
        let mut house: i32 =
            (*(*(*PlayerPtr_88_get_mut())).Class).House;
        if ((unsafe { stricmp_181(object_name, c"ALLOBJECTS".as_ptr()) }) == (0)) {
            (unsafe { DLLExportClass::Debug_Spawn_All(x, y) });
            return;
        }
        if enemy {
            let mut max_count: u32 = 0_u32;
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TFixedIHeapClass_HouseClass_::Count(
                            &raw const (*Houses_105_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut player: *const HouseClass = (unsafe {
                            TFixedIHeapClass_HouseClass_::Ptr(
                                &raw mut (*Houses_105_get_mut()),
                                i,
                            )
                        })
                        .cast_const();
                        let count: u32 = ((((*player).CurUnits)
                            .wrapping_add((*player).CurBuildings))
                        .wrapping_add((*player).CurInfantry))
                        .wrapping_add((*player).CurAircraft);
                        if (!(unsafe {
                            HouseClass::Is_Ally(
                                &raw const (*(*PlayerPtr_88_get_mut())
                                .cast_const()),
                                player,
                            )
                        })) && ((count) >= (max_count))
                        {
                            house = (*(*player).Class).House;
                            max_count = count;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        let mut structure_type: i32 = (unsafe { BuildingTypeClass::From_Name(object_name) });
        if ((structure_type) != (anon_1_STRUCT_NONE as i32)) {
            let mut building: *mut BuildingClass = {
                let mut __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
                BuildingClass::construct_4(__p, structure_type, house);
                __p
            };
            if !(building).is_null() {
                if !(unsafe {
                    ObjectClass::Unlimbo(
                        &raw mut (*(building as *mut ObjectClass)),
                        (unsafe { Cell_Coord_14(cell) }),
                        DirType_DIR_N,
                    )
                }) {
                    {
                        let mut __p = building;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            };
            return;
        }
        let mut unit_type: i32 = (unsafe { UnitTypeClass::From_Name(object_name) });
        if ((unit_type) != (anon_3_UNIT_NONE as i32)) {
            let mut unit: *mut UnitClass = {
                let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                UnitClass::construct_2(__p, unit_type, house);
                __p
            };
            if !(unit).is_null() {
                (unsafe {
                    ObjectClass::Unlimbo(
                        &raw mut (*(unit as *mut ObjectClass)),
                        (unsafe {
                            MapClass::Pixel_To_Coord(
                                &raw mut (*Map_91_get_mut()),
                                x,
                                y,
                            )
                        }),
                        DirType_DIR_N,
                    )
                });
            };
            return;
        }
        let mut infantry_type: i32 = (unsafe { InfantryTypeClass::From_Name(object_name) });
        if ((infantry_type) != (anon_2_INFANTRY_NONE as i32)) {
            let mut inf: *mut InfantryClass = {
                let mut __p: *mut InfantryClass = Box::leak(Box::new(std::mem::zeroed()));
                InfantryClass::construct_2(__p, infantry_type, house);
                __p
            };
            if !(inf).is_null() {
                (unsafe {
                    ObjectClass::Unlimbo(
                        &raw mut (*(inf as *mut ObjectClass)),
                        (unsafe {
                            MapClass::Pixel_To_Coord(
                                &raw mut (*Map_91_get_mut()),
                                x,
                                y,
                            )
                        }),
                        DirType_DIR_N,
                    )
                });
            };
            return;
        }
        let mut aircraft_type: i32 = (unsafe { AircraftTypeClass::From_Name(object_name) });
        if ((aircraft_type) != (anon_4_AIRCRAFT_NONE as i32)) {
            let mut air: *mut AircraftClass = {
                let mut __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
                AircraftClass::construct_2(__p, aircraft_type, house);
                __p
            };
            if !(air).is_null() {
                (*air).Altitude = 0;
                (unsafe {
                    ObjectClass::Unlimbo(
                        &raw mut (*(air as *mut ObjectClass)),
                        (unsafe {
                            MapClass::Pixel_To_Coord(
                                &raw mut (*Map_91_get_mut()),
                                x,
                                y,
                            )
                        }),
                        DirType_DIR_N,
                    )
                });
            };
            return;
        }
        let mut overlay_type: OverlayType = (unsafe { OverlayTypeClass::From_Name(object_name) });
        if ((overlay_type as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            {
                let mut __p: *mut OverlayClass = Box::leak(Box::new(std::mem::zeroed()));
                OverlayClass::construct_1(__p, overlay_type, cell);
                __p
            };
            return;
        }
    }
pub unsafe fn Debug_Kill_Unit(mut x: i32, mut y: i32) {
        let mut coord: u32 = (unsafe {
            MapClass::Pixel_To_Coord(
                &raw mut (*Map_91_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index(
                &raw mut (*Map_91_get_mut()),
                cell,
            )
        })) as *mut CellClass);
        if !(cellptr).is_null() {
            let mut obj: *mut ObjectClass =
                (unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const()), 0, 0) });
            if !(obj).is_null() {
                let mut damage: i32 =
                    (*debug_damage_335_get_mut());
                (unsafe {
                    ObjectClass::Take_Damage(
                        &raw mut (*(obj as *mut ObjectClass)),
                        &mut damage,
                        0,
                        WarheadType_WARHEAD_HE,
                        std::ptr::null_mut(),
                    )
                });
            } else {
                if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    let mut optr: *const OverlayTypeClass =
                        (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
                    if (*optr).IsTiberium {
                        (unsafe { CellClass::Reduce_Tiberium(&raw mut (*(cellptr as *mut CellClass)), 1) });
                    }
                    if (*optr).IsWall {
                        (unsafe {
                            CellClass::Reduce_Wall(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index(
                                        &raw mut (*Map_91_get_mut()),
                                        cell,
                                    )
                                })),
                                (*debug_damage_335_get_mut()),
                            )
                        });
                    }
                }
            }
        }
    }
pub unsafe fn Debug_Heal_Unit(mut x: i32, mut y: i32) {
        let mut coord: u32 = (unsafe {
            MapClass::Pixel_To_Coord(
                &raw mut (*Map_91_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index(
                &raw mut (*Map_91_get_mut()),
                cell,
            )
        })) as *mut CellClass);
        if !(cellptr).is_null() {
            let mut obj: *mut ObjectClass =
                (unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const()), 0, 0) });
            if !(obj).is_null() {
                (*obj).Strength =
                    ((*(unsafe { ObjectClass::Class_Of(&raw const (*(obj).cast_const())) }))
                        .MaxStrength as i16);
            } else {
                if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    let mut optr: *const OverlayTypeClass =
                        (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
                    if (*optr).IsTiberium {
                        let cellcount: i32 = ((anon_5_FACING_COUNT as i32) + (1));
                        let mut cells: [*mut CellClass; 9] = [std::ptr::null_mut(); 9];
                        cells[(0) as usize] = cellptr;
                        {
                            let mut index: i32 = (anon_5_FACING_N as i32);
                            'loop_: while ((index) < (anon_5_FACING_COUNT as i32)) {
                                'for_body: {
                                    cells[((index as i32) + (1)) as usize] = (unsafe {
                                        CellClass::Adjacent_Cell(&raw mut (*(cellptr as *mut CellClass)), index)
                                    });
                                }
                                index.postfix_inc();
                            }
                        }
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index) < (cellcount)) {
                                'for_body: {
                                    let mut newcell: *mut CellClass = cells[(index) as usize];
                                    if (!(newcell).is_null())
                                        && ((unsafe {
                                            CellClass::Cell_Object(
                                                &raw const (*(newcell).cast_const()),
                                                0,
                                                0,
                                            )
                                        })
                                        .is_null())
                                    {
                                        if (((unsafe {
                                            CellClass::Land_Type(
                                                &raw const (*(newcell).cast_const()),
                                            )
                                        }) as i32)
                                            == (LandType_LAND_CLEAR as i32))
                                            && (((*newcell).Overlay as i32)
                                                == (OverlayType_OVERLAY_NONE as i32))
                                        {
                                            'switch: {
                                                match { (*newcell).TType } {
                                                    __v if __v
                                                        == (TemplateType_TEMPLATE_BRIDGE1
                                                            as i32)
                                                        || __v
                                                            == (TemplateType_TEMPLATE_BRIDGE2
                                                                as i32)
                                                        || __v
                                                            == (TemplateType_TEMPLATE_BRIDGE3
                                                                as i32)
                                                        || __v
                                                            == (TemplateType_TEMPLATE_BRIDGE4
                                                                as i32) =>
                                                    {
                                                        break 'switch;
                                                    }
                                                    _ => {
                                                        {
                                                            let mut __p: *mut OverlayClass =
                                                                Box::leak(Box::new(
                                                                    std::mem::zeroed(),
                                                                ));
                                                            OverlayClass::construct_1(
                                                                __p,
                                                                (unsafe {
                                                                    Random_Picky_249 ( ( OverlayType_OVERLAY_TIBERIUM1 ) , ( OverlayType_OVERLAY_TIBERIUM12 ) , ( c"dllinterface_td.cpp" .as_ptr() ) .cast_mut() , 7309 , )
                                                                }),
                                                                (unsafe {
                                                                    CellClass::Cell_Number(
                                                                        &raw const (*(newcell)
                                                                            .cast_const()),
                                                                    )
                                                                }),
                                                            );
                                                            __p
                                                        };
                                                        (*newcell).OverlayData = 1_u8;
                                                        break 'switch;
                                                    }
                                                }
                                            };
                                        } else if (((unsafe {
                                            CellClass::Land_Type(
                                                &raw const (*(newcell).cast_const()),
                                            )
                                        })
                                            as i32)
                                            == (LandType_LAND_TIBERIUM as i32))
                                        {
                                            (*newcell).OverlayData = ((unsafe {
                                                dll_min_245(
                                                    (((*newcell).OverlayData as i32) + (1)),
                                                    11,
                                                )
                                            })
                                                as u8);
                                            (unsafe {
                                                CellClass::Recalc_Attributes(&raw mut (*(newcell as *mut CellClass)))
                                            });
                                            (unsafe {
                                                CellClass::Redraw_Objects(
                                                    &raw mut (*(newcell as *mut CellClass)),
                                                    false,
                                                )
                                            });
                                        }
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                }
            }
        }
    }
pub unsafe fn Legacy_Render_Enabled() -> bool {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            let mut num_humans: u32 = 0_u32;
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*MPlayerCount_37_get_mut()))
                {
                    'for_body: {
                        let mut player_ptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*MPlayerHouses_46_get_mut())
                                    [(i) as usize],
                            )
                        });
                        if (!(player_ptr).is_null()) && ((*player_ptr).IsHuman) {
                            if (((num_humans.prefix_inc_deref())) > (1_u32)) {
                                break 'loop_;
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            return ((num_humans) < (2_u32));
        }
        return true;
    }
pub unsafe fn Computer_Message(mut last_player_taunt: bool) {
        let mut house: i32 = 0_i32;
        let mut ptr: *mut HouseClass = std::ptr::null_mut();
        let mut ai_players: [*mut HouseClass; 6] = [std::ptr::null_mut(); 6];
        let mut ai_player_count: i32 = 0;
        house = (anon_0_HOUSE_MULTI1 as i32);
        'loop_: while ((house)
            < ((anon_0_HOUSE_MULTI1 as i32)
                + (*MPlayerMax_35_get_mut())))
        {
            'for_body: {
                ptr = (unsafe { HouseClass::As_Pointer(house) });
                if ((!(!(ptr).is_null())) || ((*ptr).IsHuman)) || ((*ptr).IsDefeated) {
                    break 'for_body;
                }
                ai_players[(ai_player_count.postfix_inc()) as usize] = ptr;
            }
            house.postfix_inc();
        }
        if (ai_player_count != 0) {
            let mut ai_player_index: i32 = 0;
            if ((ai_player_count) > (1)) {
                ai_player_index = (unsafe { IRandom_203(0, ((ai_player_count) - (1))) });
            }
            let mut taunt_index: i32 = 0_i32;
            if last_player_taunt {
                taunt_index = 13;
            } else {
                taunt_index = (unsafe { IRandom_203(0, 12) });
            }
            (unsafe {
                DLLExportClass::On_Message(
                    (ai_players[(ai_player_index) as usize]).cast_const(),
                    c"".as_ptr(),
                    15_f32,
                    EventCallbackMessageEnum_MESSAGE_TYPE_COMPUTER_TAUNT,
                    (taunt_index as i64),
                )
            });
        }
    }
pub unsafe fn Set_Special_Key_Flags(mut special_key_flags: u8) {
        (*SpecialKeyFlags_264_get_mut())
            [(*CurrentLocalPlayerIndex_258_get_mut())
                as usize] = special_key_flags;
    }
pub unsafe fn Clear_Special_Key_Flags() {
        (*SpecialKeyFlags_264_get_mut())
            [(*CurrentLocalPlayerIndex_258_get_mut())
                as usize] = 0_u8;
    }
pub unsafe fn Get_Input_Key_State(mut key: i32) -> bool {
        'switch: {
            match { key } {
                __v if __v == (KeyShiftConstants_KN_LCTRL as i32) => {
                    return ((((*SpecialKeyFlags_264_get_mut())
                        [(*CurrentLocalPlayerIndex_258_get_mut()) as usize] as i32)
                        & (SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_CTRL as i32))
                        != (0));
                    break 'switch;
                }
                __v if __v == (KeyShiftConstants_KN_LSHIFT as i32) => {
                    return ((((*SpecialKeyFlags_264_get_mut())
                        [(*CurrentLocalPlayerIndex_258_get_mut()) as usize] as i32)
                        & (SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_SHIFT as i32))
                        != (0));
                    break 'switch;
                }
                __v if __v == (KeyShiftConstants_KN_LALT as i32) => {
                    return ((((*SpecialKeyFlags_264_get_mut())
                        [(*CurrentLocalPlayerIndex_258_get_mut()) as usize] as i32)
                        & (SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_ALT as i32))
                        != (0));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return false;
    }
pub unsafe fn Save(file: *mut FileClass) -> bool {
        let mut version: u32 = 258_u32;
        if (((unsafe {
            let _buffer: *const c_void =
                ((&mut version as *mut u32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*MultiplayerStartPositions_261_get_mut())
                    .as_mut_ptr() as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i16; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*GlyphxPlayerIDs_251_get_mut()).as_mut_ptr()
                    as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[u64; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u64; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void = ((&raw mut (*GlyphXClientSidebarWidthInLeptons_268_get_mut()) as *mut i32)
                as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*MPlayerIsHuman_269_get_mut()).as_mut_ptr()
                    as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[bool; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[bool; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*MultiplayerStartPositions_261_get_mut())
                    .as_mut_ptr() as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i16; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*PlacementType_262_get_mut()).as_mut_ptr()
                    as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[*mut BuildingTypeClass; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[*mut BuildingTypeClass; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerCount_37_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerBases_38_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerCredits_39_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerTiberium_40_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerGoodies_41_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerGhosts_42_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerSolo_43_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerUnitCount_44_get_mut())
                    as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*MPlayerLocalID_36_get_mut())
                    as *mut u8) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u8>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*MPlayerHouses_46_get_mut()).as_mut_ptr()
                    as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[i32; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i32; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*MPlayerNames_47_get_mut()).as_mut_ptr()
                    as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[[c_char; 12]; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[[c_char; 12]; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*MPlayerID_45_get_mut()).as_mut_ptr()
                    as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[u8; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u8; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((*MPlayerIsHuman_269_get_mut()).as_mut_ptr()
                    as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[bool; 6]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[bool; 6]>()))
        {
            return false;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Save_218(
                            file,
                            (&mut (*MultiplayerSidebars_260_get_mut())[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&raw mut (*Special_90_get_mut())
                    as *mut SpecialClass) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<SpecialClass>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<SpecialClass>()))
        {
            return false;
        }
        let mut not_allow_super_weapons: bool =
            !((*Rule_89_get_mut()).AllowSuperWeapons);
        if (((unsafe {
            let _buffer: *const c_void =
                ((&mut not_allow_super_weapons as *mut bool) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<bool>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<bool>()))
        {
            return false;
        }
        let mut padding: [u8; 4095] = [0_u8; 4095];
        {
            let mut __tmp_20 = { (padding.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_20 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4095]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_20
        };
        if (((unsafe {
            let _buffer: *const c_void = (padding.as_mut_ptr() as *const c_void);
            let _size: i32 = (::std::mem::size_of::<[u8; 4095]>() as i32);
            FileClass::Write(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u8; 4095]>()))
        {
            return false;
        }
        return true;
    }
pub unsafe fn Load(file: *mut FileClass) -> bool {
        let mut version: u32 = 0_u32;
        if (((unsafe {
            let _buffer: *mut c_void = ((&mut version as *mut u32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*MultiplayerStartPositions_261_get_mut())
                    .as_mut_ptr() as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i16; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*GlyphxPlayerIDs_251_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[u64; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u64; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void = ((&raw mut (*GlyphXClientSidebarWidthInLeptons_268_get_mut()) as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*MPlayerIsHuman_269_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[bool; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[bool; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*MultiplayerStartPositions_261_get_mut())
                    .as_mut_ptr() as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i16; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*PlacementType_262_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[*mut BuildingTypeClass; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[*mut BuildingTypeClass; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerCount_37_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerBases_38_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerCredits_39_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerTiberium_40_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerGoodies_41_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerGhosts_42_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerSolo_43_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerUnitCount_44_get_mut())
                    as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*MPlayerLocalID_36_get_mut())
                    as *mut u8) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u8>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*MPlayerHouses_46_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[i32; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i32; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*MPlayerNames_47_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[[c_char; 12]; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[[c_char; 12]; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*MPlayerID_45_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[u8; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u8; 6]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((*MPlayerIsHuman_269_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[bool; 6]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[bool; 6]>()))
        {
            return false;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Load_219(
                            file,
                            (&mut (*MultiplayerSidebars_260_get_mut())[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&raw mut (*Special_90_get_mut())
                    as *mut SpecialClass) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<SpecialClass>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<SpecialClass>()))
        {
            return false;
        }
        let mut not_allow_super_weapons: bool = false;
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&mut not_allow_super_weapons as *mut bool) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<bool>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<bool>()))
        {
            return false;
        }
        (*Rule_89_get_mut()).AllowSuperWeapons =
            !(not_allow_super_weapons);
        let mut padding: [u8; 4095] = [0_u8; 4095];
        if (((unsafe {
            let _buffer: *mut c_void = (padding.as_mut_ptr() as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[u8; 4095]>() as i32);
            FileClass::Read(&raw mut (*(file as *mut FileClass)), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u8; 4095]>()))
        {
            return false;
        }
        return true;
    }
pub unsafe fn Code_Pointers() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Code_Pointers_220(
                            (&mut (*MultiplayerSidebars_260_get_mut())[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                    if !((*PlacementType_262_get_mut())
                        [(i) as usize])
                        .is_null()
                    {
                        (*PlacementType_262_get_mut())
                            [(i) as usize] =
                            ((*(*PlacementType_262_get_mut())
                                [(i) as usize])
                                .Type as *mut BuildingTypeClass);
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Decode_Pointers() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Decode_Pointers_221(
                            (&mut (*MultiplayerSidebars_260_get_mut())[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                    if !((*PlacementType_262_get_mut())
                        [(i) as usize])
                        .is_null()
                    {
                        let mut type_: i32 =
                            (((*PlacementType_262_get_mut())
                                [(i) as usize] as u32) as i32);
                        (*PlacementType_262_get_mut())
                            [(i) as usize] = std::ptr::null_mut();
                        if ((type_) >= (anon_1_STRUCT_FIRST as i32))
                            && ((type_) < (anon_1_STRUCT_COUNT as i32))
                        {
                            let mut tech: *const TechnoTypeClass = (unsafe {
                                Fetch_Techno_Type_190(RTTIType_RTTI_BUILDINGTYPE, type_)
                            });
                            if !(tech).is_null() {
                                let mut build_type: *mut BuildingTypeClass =
                                    ((tech) as *mut BuildingTypeClass);
                                if !(build_type).is_null() {
                                    (*PlacementType_262_get_mut())[(i) as usize] = build_type;
                                }
                            }
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentDrawCount_252_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentDrawCount_252_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentDrawCount_252_SyncCell<T> {}
unsafe impl<T> Send for CurrentDrawCount_252_SyncCell<T> {}

unsafe fn __static_init_CurrentDrawCount_252() -> CurrentDrawCount_252_SyncCell<i32> {
    CurrentDrawCount_252_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CurrentDrawCount_252: std::sync::OnceLock<CurrentDrawCount_252_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentDrawCount_252_get() -> &'static i32 {
    &CurrentDrawCount_252.get_or_init(|| unsafe { __static_init_CurrentDrawCount_252() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentDrawCount_252_get_mut() -> &'static mut i32 {
    let cell = CurrentDrawCount_252.get_or_init(|| unsafe { __static_init_CurrentDrawCount_252() });
    &mut (*(cell as *const CurrentDrawCount_252_SyncCell<i32> as *mut CurrentDrawCount_252_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalObjectCount_253_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalObjectCount_253_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalObjectCount_253_SyncCell<T> {}
unsafe impl<T> Send for TotalObjectCount_253_SyncCell<T> {}

unsafe fn __static_init_TotalObjectCount_253() -> TotalObjectCount_253_SyncCell<i32> {
    TotalObjectCount_253_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TotalObjectCount_253: std::sync::OnceLock<TotalObjectCount_253_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalObjectCount_253_get() -> &'static i32 {
    &TotalObjectCount_253.get_or_init(|| unsafe { __static_init_TotalObjectCount_253() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalObjectCount_253_get_mut() -> &'static mut i32 {
    let cell = TotalObjectCount_253.get_or_init(|| unsafe { __static_init_TotalObjectCount_253() });
    &mut (*(cell as *const TotalObjectCount_253_SyncCell<i32> as *mut TotalObjectCount_253_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SortOrder_254_SyncCell<T>(T);
impl<T> std::ops::Deref for SortOrder_254_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SortOrder_254_SyncCell<T> {}
unsafe impl<T> Send for SortOrder_254_SyncCell<T> {}

unsafe fn __static_init_SortOrder_254() -> SortOrder_254_SyncCell<i32> {
    SortOrder_254_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SortOrder_254: std::sync::OnceLock<SortOrder_254_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SortOrder_254_get() -> &'static i32 {
    &SortOrder_254.get_or_init(|| unsafe { __static_init_SortOrder_254() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SortOrder_254_get_mut() -> &'static mut i32 {
    let cell = SortOrder_254.get_or_init(|| unsafe { __static_init_SortOrder_254() });
    &mut (*(cell as *const SortOrder_254_SyncCell<i32> as *mut SortOrder_254_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExportLayer_255_SyncCell<T>(T);
impl<T> std::ops::Deref for ExportLayer_255_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExportLayer_255_SyncCell<T> {}
unsafe impl<T> Send for ExportLayer_255_SyncCell<T> {}

unsafe fn __static_init_ExportLayer_255() -> ExportLayer_255_SyncCell<i32> {
    ExportLayer_255_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ExportLayer_255: std::sync::OnceLock<ExportLayer_255_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExportLayer_255_get() -> &'static i32 {
    &ExportLayer_255.get_or_init(|| unsafe { __static_init_ExportLayer_255() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExportLayer_255_get_mut() -> &'static mut i32 {
    let cell = ExportLayer_255.get_or_init(|| unsafe { __static_init_ExportLayer_255() });
    &mut (*(cell as *const ExportLayer_255_SyncCell<i32> as *mut ExportLayer_255_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectList_256_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectList_256_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectList_256_SyncCell<T> {}
unsafe impl<T> Send for ObjectList_256_SyncCell<T> {}

unsafe fn __static_init_ObjectList_256() -> ObjectList_256_SyncCell<*mut CNCObjectListStruct> {
    ObjectList_256_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ObjectList_256: std::sync::OnceLock<ObjectList_256_SyncCell<*mut CNCObjectListStruct>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectList_256_get() -> &'static *mut CNCObjectListStruct {
    &ObjectList_256.get_or_init(|| unsafe { __static_init_ObjectList_256() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectList_256_get_mut() -> &'static mut *mut CNCObjectListStruct {
    let cell = ObjectList_256.get_or_init(|| unsafe { __static_init_ObjectList_256() });
    &mut (*(cell as *const ObjectList_256_SyncCell<*mut CNCObjectListStruct> as *mut ObjectList_256_SyncCell<*mut CNCObjectListStruct>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MultiplayerSidebars_260_SyncCell<T>(T);
impl<T> std::ops::Deref for MultiplayerSidebars_260_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MultiplayerSidebars_260_SyncCell<T> {}
unsafe impl<T> Send for MultiplayerSidebars_260_SyncCell<T> {}

unsafe fn __static_init_MultiplayerSidebars_260() -> MultiplayerSidebars_260_SyncCell<[SidebarGlyphxClass; 6]> {
    MultiplayerSidebars_260_SyncCell(unsafe {  [<SidebarGlyphxClass>::default(); 6] 
    })
}

/// The static, initialised exactly once.
pub static MultiplayerSidebars_260: std::sync::OnceLock<MultiplayerSidebars_260_SyncCell<[SidebarGlyphxClass; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MultiplayerSidebars_260_get() -> &'static [SidebarGlyphxClass; 6] {
    &MultiplayerSidebars_260.get_or_init(|| unsafe { __static_init_MultiplayerSidebars_260() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MultiplayerSidebars_260_get_mut() -> &'static mut [SidebarGlyphxClass; 6] {
    let cell = MultiplayerSidebars_260.get_or_init(|| unsafe { __static_init_MultiplayerSidebars_260() });
    &mut (*(cell as *const MultiplayerSidebars_260_SyncCell<[SidebarGlyphxClass; 6]> as *mut MultiplayerSidebars_260_SyncCell<[SidebarGlyphxClass; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlyphxPlayerIDs_251_SyncCell<T>(T);
impl<T> std::ops::Deref for GlyphxPlayerIDs_251_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlyphxPlayerIDs_251_SyncCell<T> {}
unsafe impl<T> Send for GlyphxPlayerIDs_251_SyncCell<T> {}

unsafe fn __static_init_GlyphxPlayerIDs_251() -> GlyphxPlayerIDs_251_SyncCell<[u64; 6]> {
    GlyphxPlayerIDs_251_SyncCell(unsafe {  [4294967295_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64] 
    })
}

/// The static, initialised exactly once.
pub static GlyphxPlayerIDs_251: std::sync::OnceLock<GlyphxPlayerIDs_251_SyncCell<[u64; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlyphxPlayerIDs_251_get() -> &'static [u64; 6] {
    &GlyphxPlayerIDs_251.get_or_init(|| unsafe { __static_init_GlyphxPlayerIDs_251() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlyphxPlayerIDs_251_get_mut() -> &'static mut [u64; 6] {
    let cell = GlyphxPlayerIDs_251.get_or_init(|| unsafe { __static_init_GlyphxPlayerIDs_251() });
    &mut (*(cell as *const GlyphxPlayerIDs_251_SyncCell<[u64; 6]> as *mut GlyphxPlayerIDs_251_SyncCell<[u64; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentLocalPlayerIndex_258_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentLocalPlayerIndex_258_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentLocalPlayerIndex_258_SyncCell<T> {}
unsafe impl<T> Send for CurrentLocalPlayerIndex_258_SyncCell<T> {}

unsafe fn __static_init_CurrentLocalPlayerIndex_258() -> CurrentLocalPlayerIndex_258_SyncCell<i32> {
    CurrentLocalPlayerIndex_258_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static CurrentLocalPlayerIndex_258: std::sync::OnceLock<CurrentLocalPlayerIndex_258_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentLocalPlayerIndex_258_get() -> &'static i32 {
    &CurrentLocalPlayerIndex_258.get_or_init(|| unsafe { __static_init_CurrentLocalPlayerIndex_258() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentLocalPlayerIndex_258_get_mut() -> &'static mut i32 {
    let cell = CurrentLocalPlayerIndex_258.get_or_init(|| unsafe { __static_init_CurrentLocalPlayerIndex_258() });
    &mut (*(cell as *const CurrentLocalPlayerIndex_258_SyncCell<i32> as *mut CurrentLocalPlayerIndex_258_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MultiplayerStartPositions_261_SyncCell<T>(T);
impl<T> std::ops::Deref for MultiplayerStartPositions_261_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MultiplayerStartPositions_261_SyncCell<T> {}
unsafe impl<T> Send for MultiplayerStartPositions_261_SyncCell<T> {}

unsafe fn __static_init_MultiplayerStartPositions_261() -> MultiplayerStartPositions_261_SyncCell<[i16; 6]> {
    MultiplayerStartPositions_261_SyncCell(unsafe {  [0_i16; 6] 
    })
}

/// The static, initialised exactly once.
pub static MultiplayerStartPositions_261: std::sync::OnceLock<MultiplayerStartPositions_261_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MultiplayerStartPositions_261_get() -> &'static [i16; 6] {
    &MultiplayerStartPositions_261.get_or_init(|| unsafe { __static_init_MultiplayerStartPositions_261() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MultiplayerStartPositions_261_get_mut() -> &'static mut [i16; 6] {
    let cell = MultiplayerStartPositions_261.get_or_init(|| unsafe { __static_init_MultiplayerStartPositions_261() });
    &mut (*(cell as *const MultiplayerStartPositions_261_SyncCell<[i16; 6]> as *mut MultiplayerStartPositions_261_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlacementType_262_SyncCell<T>(T);
impl<T> std::ops::Deref for PlacementType_262_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlacementType_262_SyncCell<T> {}
unsafe impl<T> Send for PlacementType_262_SyncCell<T> {}

unsafe fn __static_init_PlacementType_262() -> PlacementType_262_SyncCell<[*mut BuildingTypeClass; 6]> {
    PlacementType_262_SyncCell(unsafe {  [std::ptr::null_mut(); 6] 
    })
}

/// The static, initialised exactly once.
pub static PlacementType_262: std::sync::OnceLock<PlacementType_262_SyncCell<[*mut BuildingTypeClass; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlacementType_262_get() -> &'static [*mut BuildingTypeClass; 6] {
    &PlacementType_262.get_or_init(|| unsafe { __static_init_PlacementType_262() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlacementType_262_get_mut() -> &'static mut [*mut BuildingTypeClass; 6] {
    let cell = PlacementType_262.get_or_init(|| unsafe { __static_init_PlacementType_262() });
    &mut (*(cell as *const PlacementType_262_SyncCell<[*mut BuildingTypeClass; 6]> as *mut PlacementType_262_SyncCell<[*mut BuildingTypeClass; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlacementDistance_263_SyncCell<T>(T);
impl<T> std::ops::Deref for PlacementDistance_263_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlacementDistance_263_SyncCell<T> {}
unsafe impl<T> Send for PlacementDistance_263_SyncCell<T> {}

unsafe fn __static_init_PlacementDistance_263() -> PlacementDistance_263_SyncCell<[[u8; 4096]; 6]> {
    PlacementDistance_263_SyncCell(unsafe {  [[0_u8; 4096]; 6] 
    })
}

/// The static, initialised exactly once.
pub static PlacementDistance_263: std::sync::OnceLock<PlacementDistance_263_SyncCell<[[u8; 4096]; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlacementDistance_263_get() -> &'static [[u8; 4096]; 6] {
    &PlacementDistance_263.get_or_init(|| unsafe { __static_init_PlacementDistance_263() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlacementDistance_263_get_mut() -> &'static mut [[u8; 4096]; 6] {
    let cell = PlacementDistance_263.get_or_init(|| unsafe { __static_init_PlacementDistance_263() });
    &mut (*(cell as *const PlacementDistance_263_SyncCell<[[u8; 4096]; 6]> as *mut PlacementDistance_263_SyncCell<[[u8; 4096]; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialKeyFlags_264_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialKeyFlags_264_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialKeyFlags_264_SyncCell<T> {}
unsafe impl<T> Send for SpecialKeyFlags_264_SyncCell<T> {}

unsafe fn __static_init_SpecialKeyFlags_264() -> SpecialKeyFlags_264_SyncCell<[u8; 6]> {
    SpecialKeyFlags_264_SyncCell(unsafe {  [0_u8; 6] 
    })
}

/// The static, initialised exactly once.
pub static SpecialKeyFlags_264: std::sync::OnceLock<SpecialKeyFlags_264_SyncCell<[u8; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialKeyFlags_264_get() -> &'static [u8; 6] {
    &SpecialKeyFlags_264.get_or_init(|| unsafe { __static_init_SpecialKeyFlags_264() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialKeyFlags_264_get_mut() -> &'static mut [u8; 6] {
    let cell = SpecialKeyFlags_264.get_or_init(|| unsafe { __static_init_SpecialKeyFlags_264() });
    &mut (*(cell as *const SpecialKeyFlags_264_SyncCell<[u8; 6]> as *mut SpecialKeyFlags_264_SyncCell<[u8; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModSearchPaths_265_SyncCell<T>(T);
impl<T> std::ops::Deref for ModSearchPaths_265_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModSearchPaths_265_SyncCell<T> {}
unsafe impl<T> Send for ModSearchPaths_265_SyncCell<T> {}

unsafe fn __static_init_ModSearchPaths_265() -> ModSearchPaths_265_SyncCell<DynamicVectorClass_char_ptr_> {
    ModSearchPaths_265_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_char_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ModSearchPaths_265: std::sync::OnceLock<ModSearchPaths_265_SyncCell<DynamicVectorClass_char_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModSearchPaths_265_get() -> &'static DynamicVectorClass_char_ptr_ {
    &ModSearchPaths_265.get_or_init(|| unsafe { __static_init_ModSearchPaths_265() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModSearchPaths_265_get_mut() -> &'static mut DynamicVectorClass_char_ptr_ {
    let cell = ModSearchPaths_265.get_or_init(|| unsafe { __static_init_ModSearchPaths_265() });
    &mut (*(cell as *const ModSearchPaths_265_SyncCell<DynamicVectorClass_char_ptr_> as *mut ModSearchPaths_265_SyncCell<DynamicVectorClass_char_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameOver_259_SyncCell<T>(T);
impl<T> std::ops::Deref for GameOver_259_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameOver_259_SyncCell<T> {}
unsafe impl<T> Send for GameOver_259_SyncCell<T> {}

unsafe fn __static_init_GameOver_259() -> GameOver_259_SyncCell<bool> {
    GameOver_259_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameOver_259: std::sync::OnceLock<GameOver_259_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameOver_259_get() -> &'static bool {
    &GameOver_259.get_or_init(|| unsafe { __static_init_GameOver_259() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameOver_259_get_mut() -> &'static mut bool {
    let cell = GameOver_259.get_or_init(|| unsafe { __static_init_GameOver_259() });
    &mut (*(cell as *const GameOver_259_SyncCell<bool> as *mut GameOver_259_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DLLForceMouseX_266_SyncCell<T>(T);
impl<T> std::ops::Deref for DLLForceMouseX_266_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DLLForceMouseX_266_SyncCell<T> {}
unsafe impl<T> Send for DLLForceMouseX_266_SyncCell<T> {}

unsafe fn __static_init_DLLForceMouseX_266() -> DLLForceMouseX_266_SyncCell<i32> {
    DLLForceMouseX_266_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DLLForceMouseX_266: std::sync::OnceLock<DLLForceMouseX_266_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseX_266_get() -> &'static i32 {
    &DLLForceMouseX_266.get_or_init(|| unsafe { __static_init_DLLForceMouseX_266() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseX_266_get_mut() -> &'static mut i32 {
    let cell = DLLForceMouseX_266.get_or_init(|| unsafe { __static_init_DLLForceMouseX_266() });
    &mut (*(cell as *const DLLForceMouseX_266_SyncCell<i32> as *mut DLLForceMouseX_266_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DLLForceMouseY_267_SyncCell<T>(T);
impl<T> std::ops::Deref for DLLForceMouseY_267_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DLLForceMouseY_267_SyncCell<T> {}
unsafe impl<T> Send for DLLForceMouseY_267_SyncCell<T> {}

unsafe fn __static_init_DLLForceMouseY_267() -> DLLForceMouseY_267_SyncCell<i32> {
    DLLForceMouseY_267_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DLLForceMouseY_267: std::sync::OnceLock<DLLForceMouseY_267_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseY_267_get() -> &'static i32 {
    &DLLForceMouseY_267.get_or_init(|| unsafe { __static_init_DLLForceMouseY_267() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseY_267_get_mut() -> &'static mut i32 {
    let cell = DLLForceMouseY_267.get_or_init(|| unsafe { __static_init_DLLForceMouseY_267() });
    &mut (*(cell as *const DLLForceMouseY_267_SyncCell<i32> as *mut DLLForceMouseY_267_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EventCallback_257_SyncCell<T>(T);
impl<T> std::ops::Deref for EventCallback_257_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EventCallback_257_SyncCell<T> {}
unsafe impl<T> Send for EventCallback_257_SyncCell<T> {}

unsafe fn __static_init_EventCallback_257() -> EventCallback_257_SyncCell<Option<
unsafe fn(*const EventCallbackStruct)>> {
    EventCallback_257_SyncCell(unsafe {  None 
    })
}

/// The static, initialised exactly once.
pub static EventCallback_257: std::sync::OnceLock<EventCallback_257_SyncCell<Option<
unsafe fn(*const EventCallbackStruct)>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EventCallback_257_get() -> &'static Option<
unsafe fn(*const EventCallbackStruct)> {
    &EventCallback_257.get_or_init(|| unsafe { __static_init_EventCallback_257() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EventCallback_257_get_mut() -> &'static mut Option<
unsafe fn(*const EventCallbackStruct)> {
    let cell = EventCallback_257.get_or_init(|| unsafe { __static_init_EventCallback_257() });
    &mut (*(cell as *const EventCallback_257_SyncCell<Option<
unsafe fn(*const EventCallbackStruct)>> as *mut EventCallback_257_SyncCell<Option<
unsafe fn(*const EventCallbackStruct)>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlyphXClientSidebarWidthInLeptons_268_SyncCell<T>(T);
impl<T> std::ops::Deref for GlyphXClientSidebarWidthInLeptons_268_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlyphXClientSidebarWidthInLeptons_268_SyncCell<T> {}
unsafe impl<T> Send for GlyphXClientSidebarWidthInLeptons_268_SyncCell<T> {}

unsafe fn __static_init_GlyphXClientSidebarWidthInLeptons_268() -> GlyphXClientSidebarWidthInLeptons_268_SyncCell<i32> {
    GlyphXClientSidebarWidthInLeptons_268_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GlyphXClientSidebarWidthInLeptons_268: std::sync::OnceLock<GlyphXClientSidebarWidthInLeptons_268_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlyphXClientSidebarWidthInLeptons_268_get() -> &'static i32 {
    &GlyphXClientSidebarWidthInLeptons_268.get_or_init(|| unsafe { __static_init_GlyphXClientSidebarWidthInLeptons_268() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlyphXClientSidebarWidthInLeptons_268_get_mut() -> &'static mut i32 {
    let cell = GlyphXClientSidebarWidthInLeptons_268.get_or_init(|| unsafe { __static_init_GlyphXClientSidebarWidthInLeptons_268() });
    &mut (*(cell as *const GlyphXClientSidebarWidthInLeptons_268_SyncCell<i32> as *mut GlyphXClientSidebarWidthInLeptons_268_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerIsHuman_269_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerIsHuman_269_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerIsHuman_269_SyncCell<T> {}
unsafe impl<T> Send for MPlayerIsHuman_269_SyncCell<T> {}

unsafe fn __static_init_MPlayerIsHuman_269() -> MPlayerIsHuman_269_SyncCell<[bool; 6]> {
    MPlayerIsHuman_269_SyncCell(unsafe {  [false; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerIsHuman_269: std::sync::OnceLock<MPlayerIsHuman_269_SyncCell<[bool; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerIsHuman_269_get() -> &'static [bool; 6] {
    &MPlayerIsHuman_269.get_or_init(|| unsafe { __static_init_MPlayerIsHuman_269() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerIsHuman_269_get_mut() -> &'static mut [bool; 6] {
    let cell = MPlayerIsHuman_269.get_or_init(|| unsafe { __static_init_MPlayerIsHuman_269() });
    &mut (*(cell as *const MPlayerIsHuman_269_SyncCell<[bool; 6]> as *mut MPlayerIsHuman_269_SyncCell<[bool; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTeamIDs_270_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTeamIDs_270_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTeamIDs_270_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTeamIDs_270_SyncCell<T> {}

unsafe fn __static_init_MPlayerTeamIDs_270() -> MPlayerTeamIDs_270_SyncCell<[i32; 6]> {
    MPlayerTeamIDs_270_SyncCell(unsafe {  [0_i32; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerTeamIDs_270: std::sync::OnceLock<MPlayerTeamIDs_270_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTeamIDs_270_get() -> &'static [i32; 6] {
    &MPlayerTeamIDs_270.get_or_init(|| unsafe { __static_init_MPlayerTeamIDs_270() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTeamIDs_270_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerTeamIDs_270.get_or_init(|| unsafe { __static_init_MPlayerTeamIDs_270() });
    &mut (*(cell as *const MPlayerTeamIDs_270_SyncCell<[i32; 6]> as *mut MPlayerTeamIDs_270_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerStartLocations_271_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerStartLocations_271_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerStartLocations_271_SyncCell<T> {}
unsafe impl<T> Send for MPlayerStartLocations_271_SyncCell<T> {}

unsafe fn __static_init_MPlayerStartLocations_271() -> MPlayerStartLocations_271_SyncCell<[i32; 6]> {
    MPlayerStartLocations_271_SyncCell(unsafe {  [0_i32; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerStartLocations_271: std::sync::OnceLock<MPlayerStartLocations_271_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerStartLocations_271_get() -> &'static [i32; 6] {
    &MPlayerStartLocations_271.get_or_init(|| unsafe { __static_init_MPlayerStartLocations_271() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerStartLocations_271_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerStartLocations_271.get_or_init(|| unsafe { __static_init_MPlayerStartLocations_271() });
    &mut (*(cell as *const MPlayerStartLocations_271_SyncCell<[i32; 6]> as *mut MPlayerStartLocations_271_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShareAllyVisibility_272_SyncCell<T>(T);
impl<T> std::ops::Deref for ShareAllyVisibility_272_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShareAllyVisibility_272_SyncCell<T> {}
unsafe impl<T> Send for ShareAllyVisibility_272_SyncCell<T> {}

unsafe fn __static_init_ShareAllyVisibility_272() -> ShareAllyVisibility_272_SyncCell<bool> {
    ShareAllyVisibility_272_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static ShareAllyVisibility_272: std::sync::OnceLock<ShareAllyVisibility_272_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShareAllyVisibility_272_get() -> &'static bool {
    &ShareAllyVisibility_272.get_or_init(|| unsafe { __static_init_ShareAllyVisibility_272() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShareAllyVisibility_272_get_mut() -> &'static mut bool {
    let cell = ShareAllyVisibility_272.get_or_init(|| unsafe { __static_init_ShareAllyVisibility_272() });
    &mut (*(cell as *const ShareAllyVisibility_272_SyncCell<bool> as *mut ShareAllyVisibility_272_SyncCell<bool>)).0
}
pub unsafe fn Play_Movie_GlyphX_273(mut movie_name: *const c_char, mut theme: ThemeType) {
    if ((((*movie_name.offset((0) as isize)) as i32) == (('x' as c_char) as i32))
        || (((*movie_name.offset((0) as isize)) as i32) == (('X' as c_char) as i32)))
        && (((*movie_name.offset((1) as isize)) as i32) == (0))
    {
        return;
    }
    (unsafe { DLLExportClass::On_Play_Movie(movie_name, theme, false) });
}
pub unsafe fn On_Sound_Effect_274(mut sound_index: i32, mut variation: i32, mut coord: u32) {
    let mut voc: i32 = sound_index;
    if ((voc) == (VocType_VOC_NONE as i32)) {
        return;
    }
    let mut ext: *const c_char = c"".as_ptr();
    if ((*Special_90_get_mut()).IsJuvenile)
        && (((*SoundEffectName_237_get_mut())[(voc) as usize]
            .Where as i32)
            == (anon_250_IN_JUV as i32))
    {
        ext = c".JUV".as_ptr();
    } else {
        if (((*SoundEffectName_237_get_mut())[(voc) as usize]
            .Where as i32)
            == (anon_250_IN_VAR as i32))
        {
            if ((variation) < (0)) {
                if (((if ((variation) < (0)) {
                    -(variation)
                } else {
                    (variation)
                }) % (2))
                    != 0)
                {
                    ext = c".V00".as_ptr();
                } else {
                    ext = c".V02".as_ptr();
                }
            } else {
                if (((variation) % (2)) != 0) {
                    ext = c".V01".as_ptr();
                } else {
                    ext = c".V03".as_ptr();
                }
            }
        }
    }
    (unsafe {
        DLLExportClass::On_Sound_Effect(
            (*PlayerPtr_88_get_mut()).cast_const(),
            sound_index,
            ext,
            variation,
            coord,
        )
    });
}
pub unsafe fn On_Speech_275(mut speech_index: i32, mut house: *mut HouseClass) {
    if (house).is_null() {
        (unsafe {
            DLLExportClass::On_Speech(
                (*PlayerPtr_88_get_mut()).cast_const(),
                speech_index,
            )
        });
    } else {
        (unsafe { DLLExportClass::On_Speech((house).cast_const(), speech_index) });
    }
}
pub unsafe fn On_Ping_276(mut player_ptr: *const HouseClass, mut coord: u32) {
    (unsafe { DLLExportClass::On_Ping(player_ptr, coord) });
}
pub unsafe fn GlyphX_Debug_Print_277(mut debug_text: *const c_char) {
    (unsafe { DLLExportClass::On_Debug_Output(debug_text) });
}
pub unsafe fn On_Achievement_Event_278(
    mut player_ptr: *const HouseClass,
    mut achievement_type: *const c_char,
    mut achievement_reason: *const c_char,
) {
    (unsafe { DLLExportClass::On_Achievement(player_ptr, achievement_type, achievement_reason) });
}
pub unsafe fn CNC_Version_279(mut version_in: u32) -> u32 {
    version_in;
    return 258_u32;
}
pub unsafe fn CNC_Init_280(
    mut command_line: *const c_char,
    mut event_callback: Option<
unsafe fn(*const EventCallbackStruct)>,
) {
    (unsafe { DLLExportClass::Set_Content_Directory(std::ptr::null()) });
    (unsafe { DLL_Startup_241(command_line) });
    (unsafe { DLLExportClass::Set_Event_Callback(event_callback) });
    (unsafe { DLLExportClass::Init() });
}
pub unsafe fn DLL_Shutdown_281() {
    (unsafe { DLLExportClass::Shutdown() });
}
pub unsafe fn CNC_Config_282(rules: *const CNCRulesDataStruct) {
    (unsafe { DLLExportClass::Config(rules) });
}
pub unsafe fn CNC_Add_Mod_Path_283(mut mod_path: *const c_char) {
    (unsafe { DLLExportClass::Add_Mod_Path(mod_path) });
}
pub unsafe fn CNC_Get_Visible_Page_284(
    mut buffer_in: *mut u8,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    if (!(unsafe { DLLExportClass::Legacy_Render_Enabled() })) || ((buffer_in).is_null()) {
        return false;
    }
    let mut gbuffer: *mut GraphicBufferClass = (unsafe {
        GraphicViewPortClass::Get_Graphic_Buffer(
            &raw mut (*HidPage_114_get_mut()),
        )
    });
    if (gbuffer).is_null() {
        return false;
    }
    let mut view_port_width: i32 =
        (((*Map_91_get_mut()).MapCellWidth) * (24));
    let mut view_port_height: i32 =
        (((*Map_91_get_mut()).MapCellHeight) * (24));
    if ((view_port_width) == (0)) || ((view_port_height) == (0)) {
        return false;
    }
    let mut raw_buffer: *mut u8 = (unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*(gbuffer as *mut GraphicBufferClass))) });
    let mut raw_size: i64 = ((unsafe { GraphicBufferClass::Get_Size(&raw mut (*(gbuffer as *mut GraphicBufferClass))) }) as i64);
    if (((raw_buffer).is_null())
        || ((unsafe { GraphicBufferClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicBufferClass))) }) < (view_port_width)))
        || ((unsafe { GraphicBufferClass::Get_Height(&raw mut (*(gbuffer as *mut GraphicBufferClass))) }) < (view_port_height))
    {
        return false;
    }
    (*width) = (view_port_width as u32);
    (*height) = (view_port_height as u32);
    let mut pitch: i32 = (unsafe { GraphicBufferClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicBufferClass))) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (view_port_height)) {
            'for_body: {
                {
                    let mut __tmp_1 = { (buffer_in as *mut c_void) };
                    let mut __tmp_2 = { (raw_buffer as *const c_void) };
                    let mut __tmp_3 = { (view_port_width as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                    }
                    __tmp_1
                };
            }
            {
                {
                    i.prefix_inc();
                    buffer_in = (buffer_in).wrapping_add(view_port_width as usize)
                };
                raw_buffer = (raw_buffer).wrapping_add(pitch as usize)
            };
        }
    }
    return true;
}
pub unsafe fn CNC_Get_Palette_285(palette_in: *mut [[u8; 3]; 256]) -> bool {
    {
        let mut __tmp_4 = { ((*palette_in).as_mut_ptr() as *mut c_void) };
        let mut __tmp_5 = {
            ((*CurrentPalette_73_get_mut())
                as *const c_void)
        };
        if ::std::mem::size_of::<[[u8; 3]; 256]>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_5,
                __tmp_4,
                ::std::mem::size_of::<[[u8; 3]; 256]>(),
            )
        }
        __tmp_4
    };
    return true;
}
pub unsafe fn CNC_Set_Multiplayer_Data_286(
    mut scenario_index: i32,
    game_options: *mut CNCMultiplayerOptionsStruct,
    mut num_players: i32,
    mut player_list: *mut CNCPlayerInfoStruct,
    mut max_players: i32,
) -> bool {
    if ((num_players) <= (0)) {
        return false;
    }
    if ((num_players) > (unsafe { dll_min_245(6, max_players) })) {
        return false;
    }
    (unsafe { DLLExportClass::Init() });
    (*MPlayerCount_37_get_mut()) = num_players;
    (*MPlayerBases_38_get_mut()) =
        (*game_options).MPlayerBases;
    (*MPlayerCredits_39_get_mut()) =
        (*game_options).MPlayerCredits;
    (*MPlayerTiberium_40_get_mut()) =
        (*game_options).MPlayerTiberium;
    (*MPlayerGoodies_41_get_mut()) =
        (*game_options).MPlayerGoodies;
    (*MPlayerGhosts_42_get_mut()) =
        (*game_options).MPlayerGhosts;
    (*MPlayerSolo_43_get_mut()) = (*game_options).MPlayerSolo;
    (*MPlayerUnitCount_44_get_mut()) =
        (*game_options).MPlayerUnitCount;
    (*Special_90_get_mut()).IsMCVDeploy =
        (*game_options).IsMCVDeploy;
    (*Special_90_get_mut()).IsVisceroids =
        (*game_options).SpawnVisceroids;
    (*Special_90_get_mut()).IsCaptureTheFlag =
        (*game_options).CaptureTheFlag;
    (*Special_90_get_mut()).IsEarlyWin =
        (*game_options).DestroyStructures;
    (*Special_90_get_mut()).ModernBalance =
        (*game_options).ModernBalance;
    (*Rule_89_get_mut()).AllowSuperWeapons =
        (*game_options).EnableSuperweapons;
    if ((*MPlayerTiberium_40_get_mut()) != 0) {
        (*Special_90_get_mut()).IsTGrowth = true;
        (*Special_90_get_mut()).IsTSpread = true;
    } else {
        (*Special_90_get_mut()).IsTGrowth = false;
        (*Special_90_get_mut()).IsTSpread = false;
    }
    (*Scenario_28_get_mut()) = (scenario_index as u32);
    (*MPlayerCount_37_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_players)) {
            'for_body: {
                let player_info: *mut CNCPlayerInfoStruct =
                    &mut (*player_list.offset((i) as isize));
                (*MPlayerHouses_46_get_mut())[(i) as usize] =
                    ((*player_info).House as i32);
                (unsafe {
                    cnc_strncpy(
                        (*MPlayerNames_47_get_mut())
                            [(i) as usize]
                            .as_mut_ptr(),
                        ((*player_info).Name.as_mut_ptr()).cast_const(),
                        12_usize,
                    )
                });
                (*MPlayerNames_47_get_mut())[(i) as usize]
                    [((12) - (1)) as usize] = (0 as c_char);
                (*MPlayerID_45_get_mut())[(i) as usize] = ((unsafe {
                    let _c_idx: i32 = (*player_info).ColorIndex;
                    let _htype: i32 = ((*player_info).House as i32);
                    Build_MPlayerID_80(_c_idx, _htype)
                })
                    as u8);
                (*GlyphxPlayerIDs_251_get_mut())
                    [(i) as usize] = (*player_info).GlyphxPlayerID;
                (*MPlayerIsHuman_269_get_mut())
                    [(i) as usize] = !((*player_info).IsAI);
                if (*player_info).IsAI {
                    (*MPlayerGhosts_42_get_mut()) =
                        (true as i32);
                }
                (*MPlayerTeamIDs_270_get_mut())
                    [(i) as usize] = (*player_info).Team;
                (*MPlayerStartLocations_271_get_mut())
                    [(i) as usize] = (*player_info).StartLocationIndex;
                if (((i) > (0))
                    && (((*MPlayerStartLocations_271_get_mut())[(i) as usize])
                        == (0)))
                    && (((*MPlayerStartLocations_271_get_mut())[(0) as usize])
                        == (0))
                {
                    (*MPlayerStartLocations_271_get_mut())
                        [(i) as usize] = i;
                }
                (*MPlayerCount_37_get_mut()).postfix_inc();
            }
            i.postfix_inc();
        }
    }
    (*MPlayerLocalID_36_get_mut()) =
        (*MPlayerID_45_get_mut())[(0) as usize];
    return true;
}
pub unsafe fn CNC_Clear_Object_Selection_287(mut player_id: u64) -> bool {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return false;
    }
    (unsafe { Unselect_All_191() });
    return true;
}
pub unsafe fn CNC_Select_Object_288(
    mut player_id: u64,
    mut object_type_id: i32,
    mut object_to_select_id: i32,
) -> bool {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return false;
    }
    'switch: {
        match { object_type_id } {
            __v if __v == (DllObjectTypeEnum_INFANTRY as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_InfantryClass_::Count(
                                    &raw const (*Infantry_101_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut InfantryClass = (unsafe {
                                    TFixedIHeapClass_InfantryClass_::Ptr(
                                        &raw mut (*Infantry_101_get_mut()),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && (((*obj).House)
                                        == (*PlayerPtr_88_get_mut())))
                                    && ((unsafe {
                                        TFixedIHeapClass_InfantryClass_::ID(
                                            &raw mut (*Infantry_101_get_mut()),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*(obj as *const ObjectClass)),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass))) });
                                        (*AllowVoice_61_get_mut()) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DllObjectTypeEnum_UNIT as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_UnitClass_::Count(
                                    &raw const (*Units_99_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut UnitClass = (unsafe {
                                    TFixedIHeapClass_UnitClass_::Ptr(
                                        &raw mut (*Units_99_get_mut()),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && (((*obj).House)
                                        == (*PlayerPtr_88_get_mut())))
                                    && ((unsafe {
                                        TFixedIHeapClass_UnitClass_::ID(
                                            &raw mut (*Units_99_get_mut()),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*(obj as *const ObjectClass)),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass))) });
                                        (*AllowVoice_61_get_mut()) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DllObjectTypeEnum_AIRCRAFT as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_AircraftClass_::Count(
                                    &raw const (*Aircraft_104_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut AircraftClass = (unsafe {
                                    TFixedIHeapClass_AircraftClass_::Ptr(
                                        &raw mut (*Aircraft_104_get_mut()),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && (((*obj).House)
                                        == (*PlayerPtr_88_get_mut())))
                                    && ((unsafe {
                                        TFixedIHeapClass_AircraftClass_::ID(
                                            &raw mut (*Aircraft_104_get_mut()),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*(obj as *const ObjectClass)),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass))) });
                                        (*AllowVoice_61_get_mut()) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DllObjectTypeEnum_BUILDING as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_BuildingClass_::Count(
                                    &raw const (*Buildings_102_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut BuildingClass = (unsafe {
                                    TFixedIHeapClass_BuildingClass_::Ptr(
                                        &raw mut (*Buildings_102_get_mut()),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && (((*obj).House)
                                        == (*PlayerPtr_88_get_mut())))
                                    && ((unsafe {
                                        TFixedIHeapClass_BuildingClass_::ID(
                                            &raw mut (*Buildings_102_get_mut()),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*(obj as *const ObjectClass)),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass))) });
                                        (*AllowVoice_61_get_mut()) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            _ => {}
        }
    };
    return false;
}
pub unsafe fn GlyphX_Assign_Houses_289() {
    let mut house: i32 = 0_i32;
    let mut pref_house: i32 = 0_i32;
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut house_used: [bool; 6] = [false; 6];
    let mut color_used: [bool; 16] = [false; 16];
    let mut preassigned: bool = false;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut random_start_location: i32 = 0_i32;
    let mut color: PlayerColorType = (0 as c_char);
    let mut house2: i32 = 0_i32;
    let mut housep2: *mut HouseClass = std::ptr::null_mut();
    (unsafe { crate::cnc_dllinterface_td_srand((unsafe { timeGetTime_183() })) });
    i = 0;
    'loop_: while ((i) < (6)) {
        'for_body: {
            house_used[(i) as usize] = false;
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            color_used[(i) as usize] = false;
        }
        i.postfix_inc();
    }
    let mut random_start_locations: [i32; 26] = [0_i32; 26];
    let mut num_start_locations: i32 = 0;
    let mut num_random_start_locations: i32 = 0;
    i = 0;
    'loop_: while ((i) < (26)) {
        'for_body: {
            if (((*Waypoint_23_get_mut())[(i) as usize]
                as i32)
                != (-1_i32))
            {
                preassigned = false;
                j = 0;
                'loop__28: while (!(preassigned))
                    && ((j) < (*MPlayerCount_37_get_mut()))
                {
                    'for_body_22: {
                        if (((*MPlayerStartLocations_271_get_mut())[(j) as usize])
                            == (num_start_locations))
                        {
                            preassigned = true;
                        }
                    }
                    j.postfix_inc();
                }
                if (!(preassigned)) && ((i) < (6)) {
                    random_start_locations[(num_random_start_locations) as usize] =
                        num_start_locations;
                    num_random_start_locations.postfix_inc();
                }
                num_start_locations.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    if ((num_random_start_locations) > (1)) {
        i = 0;
        'loop_: while ((i) < ((num_random_start_locations) - (1))) {
            'for_body: {
                j = ((i)
                    + ((unsafe { crate::cnc_dllinterface_td_rand() })
                        / (((2147483647) / ((num_random_start_locations) - (i))) + (1))));
                let mut t: i32 = random_start_locations[(j) as usize];
                random_start_locations[(j) as usize] = random_start_locations[(i) as usize];
                random_start_locations[(i) as usize] = t;
            }
            i.postfix_inc();
        }
    }
    random_start_location = 0;
    i = 0;
    'loop_: while ((i) < (*MPlayerCount_37_get_mut())) {
        'for_body: {
            j = (unsafe {
                Random_Picky_248(
                    (0),
                    ((*MPlayerMax_35_get_mut()) - (1)),
                    (c"dllinterface_td.cpp".as_ptr()).cast_mut(),
                    897,
                )
            });
            if house_used[(j) as usize] {
                i.postfix_dec();
                break 'for_body;
            }
            house = (((j) + (anon_0_HOUSE_MULTI1 as i32)) as i32);
            pref_house = (unsafe {
                MPlayerID_To_HousesType_79(
                    ((*MPlayerID_45_get_mut())[(i) as usize]
                        as u16),
                )
            });
            color = (unsafe {
                MPlayerID_To_ColorIndex_78(
                    ((*MPlayerID_45_get_mut())[(i) as usize]
                        as u16),
                )
            });
            housep = (unsafe { HouseClass::As_Pointer(house) });
            (*MPlayerHouses_46_get_mut())[(i) as usize] =
                house;
            house_used[(j) as usize] = true;
            color_used[(color) as usize] = true;
            {
                let mut __tmp_6 = { ((*housep).Name.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_6 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_6
            };
            (unsafe {
                cnc_strncpy(
                    (*housep).Name.as_mut_ptr(),
                    ((*MPlayerNames_47_get_mut())
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const(),
                    (((12) - (1)) as usize),
                )
            });
            (*housep).IsHuman =
                (*MPlayerIsHuman_269_get_mut())[(i) as usize];
            (unsafe {
                HouseClass::Init_Data(
                    &raw mut (*(housep as *mut HouseClass)),
                    color,
                    pref_house,
                    (*MPlayerCredits_39_get_mut()),
                )
            });
            if (((*MPlayerStartLocations_271_get_mut())
                [(i) as usize])
                != (127))
            {
                (*housep).StartLocationOverride =
                    (*MPlayerStartLocations_271_get_mut())
                        [(i) as usize];
            } else {
                if ((random_start_location) < (num_random_start_locations)) {
                    (*housep).StartLocationOverride =
                        random_start_locations[(random_start_location.postfix_inc()) as usize];
                } else {
                    (*housep).StartLocationOverride = -1_i32;
                }
            }
            if (((*MPlayerID_45_get_mut())[(i) as usize]
                as i32)
                == ((*MPlayerLocalID_36_get_mut()) as i32))
            {
                (*PlayerPtr_88_get_mut()) = housep;
            }
        }
        i.postfix_inc();
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (6)) {
            'for_body: {
                if house_used[(i) as usize] {
                    break 'for_body;
                }
                house = (((i) + (anon_0_HOUSE_MULTI1 as i32)) as i32);
                housep = (unsafe { HouseClass::As_Pointer(house) });
                if (!(housep).is_null()) && (((*housep).IsHuman as i32) == (false as i32)) {
                    (unsafe { HouseClass::Clobber_All(&raw mut (*(housep as *mut HouseClass))) });
                }
            }
            i.postfix_inc();
        }
    }
    i = 0;
    'loop_: while ((i) < (*MPlayerCount_37_get_mut())) {
        'for_body: {
            house =
                (*MPlayerHouses_46_get_mut())[(i) as usize];
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(housep).is_null() {
                let mut team: i32 =
                    (*MPlayerTeamIDs_270_get_mut())
                        [(i) as usize];
                {
                    let mut j: i32 = 0;
                    'loop__29: while ((j)
                        < (*MPlayerCount_37_get_mut()))
                    {
                        'for_body_23: {
                            if ((i) != (j)) {
                                if ((team)
                                    == ((*MPlayerTeamIDs_270_get_mut())[(j) as usize]))
                                {
                                    house2 = (*MPlayerHouses_46_get_mut())[(j) as usize];
                                    housep2 = (unsafe { HouseClass::As_Pointer(house2) });
                                    if !(housep2).is_null() {
                                        (unsafe {
                                            HouseClass::Make_Ally(&raw mut (*(housep as *mut HouseClass)), house2)
                                        });
                                    }
                                }
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
        }
        i.postfix_inc();
    }
}
pub unsafe fn CNC_Start_Instance_290(
    mut scenario_index: i32,
    mut build_level: i32,
    mut faction: *const c_char,
    mut game_type: *const c_char,
    mut content_directory: *const c_char,
    mut sabotaged_structure: i32,
    mut override_map_name: *const c_char,
) -> bool {
    return (unsafe {
        CNC_Start_Instance_Variation_291(
            scenario_index,
            (ScenarioVarEnum_SCEN_VAR_NONE as i32),
            (ScenarioDirEnum_SCEN_DIR_EAST as i32),
            build_level,
            faction,
            game_type,
            content_directory,
            sabotaged_structure,
            override_map_name,
        )
    });
}
pub unsafe fn HandleSabotagedStructure_292(mut structure_type: i32) {
    (*SabotagedType_21_get_mut()) = (structure_type as i32);
    let mut index: i32 = 0_i32;
    if (((*SabotagedType_21_get_mut())
        != (anon_1_STRUCT_NONE as i32))
        && ((*Scenario_28_get_mut()) == (7_u32)))
        && (((*(*(*PlayerPtr_88_get_mut())).Class).House)
            == (anon_0_HOUSE_GOOD as i32))
    {
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_BuildingClass_::Count(
                    &raw const (*Buildings_102_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut building: *mut BuildingClass = (unsafe {
                    TFixedIHeapClass_BuildingClass_::Ptr(
                        &raw mut (*Buildings_102_get_mut()),
                        index,
                    )
                });
                if (((!(building).is_null()) && (!((*building).IsInLimbo)))
                    && (((*building).House)
                        != (*PlayerPtr_88_get_mut())))
                    && (((*(*building).Class).Type)
                        == (*SabotagedType_21_get_mut()))
                {
                    (unsafe { BuildingClass::Limbo(&raw mut (*(building as *mut BuildingClass))) });
                    {
                        let mut __p = building;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_BaseNodeClass_ptr_::Count(
                    &raw const (*Base_95_get_mut()).Nodes,
                )
            }))
        {
            'for_body: {
                let mut node: *mut BaseNodeClass = (unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*Base_95_get_mut()),
                        index,
                    )
                });
                if (!(node).is_null())
                    && (((*node).Type)
                        == (*SabotagedType_21_get_mut()))
                {
                    (unsafe {
                        DynamicVectorClass_BaseNodeClass_ptr_::Delete(
                            &raw mut (*Base_95_get_mut())
                                .Nodes,
                            index,
                        )
                    });
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
    }
    (*SabotagedType_21_get_mut()) =
        (anon_1_STRUCT_NONE as i32);
}
pub unsafe fn CNC_Read_INI_293(
    mut scenario_index: i32,
    mut scenario_variation: i32,
    mut scenario_direction: i32,
    mut content_directory: *const c_char,
    mut override_map_name: *const c_char,
    mut ini_buffer: *mut c_char,
    mut _ini_buffer_size: i32,
) -> bool {
    if (content_directory).is_null() {
        return false;
    }
    (unsafe { DLLExportClass::Set_Content_Directory(content_directory) });
    (*Scenario_28_get_mut()) = (if ((scenario_index) == (81)) {
        21
    } else {
        scenario_index
    } as u32);
    (*ScenVar_31_get_mut()) =
        ((scenario_variation) as ScenarioVarEnum);
    (*ScenDir_30_get_mut()) =
        ((scenario_direction) as ScenarioDirEnum);
    (*GameToPlay_34_get_mut()) =
        GameEnum_GAME_GLYPHX_MULTIPLAYER;
    (*ScenPlayer_29_get_mut()) =
        ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
    if (!(override_map_name).is_null()) && (cnc_strlen(override_map_name) != 0) {
        (unsafe {
            cnc_strcpy(
                (*ScenarioName_32_get_mut()).as_mut_ptr(),
                override_map_name,
            )
        });
    } else {
        (unsafe {
            Set_Scenario_Name_197(
                (*ScenarioName_32_get_mut()).as_mut_ptr(),
                ((*Scenario_28_get_mut()) as i32),
                (*ScenPlayer_29_get_mut()),
                ((scenario_direction) as ScenarioDirEnum),
                ((scenario_variation) as ScenarioVarEnum),
            )
        });
    }
    if ((_ini_buffer_size as u32)
        < (*_ShapeBufferSize_56_get_mut()))
    {
        (unsafe { GlyphX_Debug_Print_277(c"INI file buffer may be too small".as_ptr()) });
        return false;
    }
    if !(!(ini_buffer).is_null()) {
        (unsafe { GlyphX_Debug_Print_277(c"No INI file buffer".as_ptr()) });
        return false;
    }
    {
        let mut __tmp_7 = { (ini_buffer as *mut c_void) };
        let mut byte_0 = __tmp_7 as *mut u8;
        for offset in 0..0_usize {
            *byte_0.offset(offset as isize) = _ini_buffer_size as u8;
        }
        __tmp_7
    };
    let mut fname: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([
                CrtArg::Str((*ScenarioName_32_get_mut()).as_mut_ptr()),
            ]),
        )
    });
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (fname.as_mut_ptr()).cast_const());
    if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
        (unsafe { GlyphX_Debug_Print_277(c"Failed to find scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_277((fname.as_mut_ptr()).cast_const()) });
        return (false);
    } else {
        (unsafe { GlyphX_Debug_Print_277(c"Opened scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_277((fname.as_mut_ptr()).cast_const()) });
        let mut bytes_read: i32 = (unsafe {
            CCFileClass::Read(
                &raw mut file,
                (ini_buffer as *mut c_void),
                ((_ini_buffer_size) - (1)),
            )
        });
        if ((bytes_read) == ((_ini_buffer_size) - (1))) {
            (unsafe { GlyphX_Debug_Print_277(c"INI file buffer is too small".as_ptr()) });
            return false;
        }
    }
    if (((cnc_strlen((ini_buffer).cast_const())) as i32) >= (_ini_buffer_size)) {
        (unsafe { GlyphX_Debug_Print_277(c"INI file buffer overrun".as_ptr()) });
        return false;
    }
    return true;
}
pub unsafe fn CNC_Set_Home_Cell_295(mut x: i32, mut y: i32, mut player_id: u64) {
    (unsafe { DLLExportClass::Set_Home_Cell(x, y, player_id) });
}
pub unsafe fn CNC_Start_Instance_Variation_291(
    mut scenario_index: i32,
    mut scenario_variation: i32,
    mut scenario_direction: i32,
    mut build_level: i32,
    mut faction: *const c_char,
    mut game_type: *const c_char,
    mut content_directory: *const c_char,
    mut sabotaged_structure: i32,
    mut override_map_name: *const c_char,
) -> bool {
    if (game_type).is_null() {
        return false;
    }
    if (faction).is_null() {
        return false;
    }
    if (content_directory).is_null() {
        return false;
    }
    if ((unsafe { stricmp_181(faction, c"GDI".as_ptr()) }) == (0)) {
        (*ScenPlayer_29_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_GDI;
        (*Whom_24_get_mut()) = (anon_0_HOUSE_GOOD as i32);
    }
    if ((unsafe { stricmp_181(faction, c"NOD".as_ptr()) }) == (0)) {
        (*ScenPlayer_29_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_NOD;
        (*Whom_24_get_mut()) = (anon_0_HOUSE_BAD as i32);
    }
    if ((unsafe { stricmp_181(faction, c"Jurassic".as_ptr()) }) == (0)) {
        (*ScenPlayer_29_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_JP;
        (*Whom_24_get_mut()) = (anon_0_HOUSE_JP as i32);
        (*Special_90_get_mut()).IsJurassic = true;
        (*AreThingiesEnabled_62_get_mut()) = (true as i32);
    }
    (unsafe { DLLExportClass::Set_Content_Directory(content_directory) });
    (*Scenario_28_get_mut()) = (if ((scenario_index) == (81)) {
        21
    } else {
        scenario_index
    } as u32);
    (*BuildLevel_33_get_mut()) = (build_level as u32);
    (*SabotagedType_21_get_mut()) =
        (sabotaged_structure as i32);
    (*ScenVar_31_get_mut()) =
        ((scenario_variation) as ScenarioVarEnum);
    (*ScenDir_30_get_mut()) =
        ((scenario_direction) as ScenarioDirEnum);
    if ((unsafe { stricmp_181(game_type, c"GAME_NORMAL".as_ptr()) }) == (0)) {
        (*GameToPlay_34_get_mut()) = GameEnum_GAME_NORMAL;
    } else {
        if ((unsafe { stricmp_181(game_type, c"GAME_GLYPHX_MULTIPLAYER".as_ptr()) }) == (0)) {
            (*GameToPlay_34_get_mut()) =
                GameEnum_GAME_GLYPHX_MULTIPLAYER;
            (*ScenPlayer_29_get_mut()) =
                ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
        } else {
            return false;
        }
    }
    if (!(override_map_name).is_null()) && (cnc_strlen(override_map_name) != 0) {
        (unsafe {
            cnc_strcpy(
                (*ScenarioName_32_get_mut()).as_mut_ptr(),
                override_map_name,
            )
        });
    } else {
        (unsafe {
            Set_Scenario_Name_197(
                (*ScenarioName_32_get_mut()).as_mut_ptr(),
                ((*Scenario_28_get_mut()) as i32),
                (*ScenPlayer_29_get_mut()),
                ((scenario_direction) as ScenarioDirEnum),
                ((scenario_variation) as ScenarioVarEnum),
            )
        });
    }
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HiddenPage_112_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_111_get_mut()),
        )
    });
    (*DLLForceMouseX_266_get_mut()) = 100;
    (*DLLForceMouseY_267_get_mut()) = 100;
    (*(*_Kbd_110_get_mut())).MouseQX = 100;
    (*(*_Kbd_110_get_mut())).MouseQY = 100;
    (*GlyphXClientSidebarWidthInLeptons_268_get_mut()) = 0;
    (*Seed_48_get_mut()) =
        ((unsafe { timeGetTime_183() }) as i32);
    if !(unsafe {
        Start_Scenario_208(
            (*ScenarioName_32_get_mut()).as_mut_ptr(),
            true,
        )
    }) {
        return (false);
    }
    (unsafe { HandleSabotagedStructure_292(sabotaged_structure) });
    (unsafe { DLLExportClass::Reset_Sidebars() });
    (unsafe { DLLExportClass::Reset_Player_Context() });
    let mut origin_coord: u32 = (unsafe {
        Coord_Add_82(
            (*Map_91_get_mut()).TacticalCoord,
            (unsafe { XY_Coord_9(1, 0) }),
        )
    });
    (unsafe {
        MapClass::Set_Tactical_Position(
            &raw mut (*Map_91_get_mut()),
            origin_coord,
        )
    });
    origin_coord = (unsafe {
        Coord_Add_82(
            (*Map_91_get_mut()).TacticalCoord,
            (unsafe { XY_Coord_9(-1_i32, 0) }),
        )
    });
    (unsafe {
        MapClass::Set_Tactical_Position(
            &raw mut (*Map_91_get_mut()),
            origin_coord,
        )
    });
    (unsafe { DLLExportClass::Calculate_Start_Positions() });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HiddenPage_112_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_111_get_mut()),
        )
    });
    (unsafe {
        Set_Logic_Page_222(&mut (*SeenBuff_113_get_mut()))
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*Map_91_get_mut()),
            true,
        )
    });
    (unsafe {
        MapClass::Render(&raw mut (*Map_91_get_mut()))
    });
    (unsafe {
        Set_Palette_215(
            ((*GamePalette_50_get_mut())
                as *mut c_void),
        )
    });
    return true;
}
pub unsafe fn CNC_Start_Custom_Instance_296(
    mut content_directory: *const c_char,
    mut directory_path: *const c_char,
    mut scenario_name: *const c_char,
    mut build_level: i32,
    mut multiplayer: bool,
) -> bool {
    if (content_directory).is_null() {
        return false;
    }
    (unsafe { DLLExportClass::Set_Content_Directory(content_directory) });
    if multiplayer {
        (*GameToPlay_34_get_mut()) =
            GameEnum_GAME_GLYPHX_MULTIPLAYER;
        (*ScenPlayer_29_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
    } else {
        (*GameToPlay_34_get_mut()) = GameEnum_GAME_NORMAL;
        (*ScenPlayer_29_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_GDI;
    }
    (*BuildLevel_33_get_mut()) = (build_level as u32);
    let MAX_FILE_PATH: i32 = 1024;
    let mut scenario_file_name: [c_char; 1024] = [(0 as c_char); 1024];
    let mut bin_file_name: [c_char; 1024] = [(0 as c_char); 1024];
    (unsafe {
        crate::cnc_dllinterface_td_snprintf_ss(
            scenario_file_name.as_mut_ptr() as *mut c_char,
            (MAX_FILE_PATH as usize) as usize,
            c"%s%s.INI".as_ptr() as *const c_char,
            (directory_path),
            (scenario_name),
        )
    });
    (unsafe {
        crate::cnc_dllinterface_td_snprintf_ss(
            bin_file_name.as_mut_ptr() as *mut c_char,
            (MAX_FILE_PATH as usize) as usize,
            c"%s%s.BIN".as_ptr() as *const c_char,
            (directory_path),
            (scenario_name),
        )
    });
    (*Seed_48_get_mut()) =
        ((unsafe { timeGetTime_183() }) as i32);
    (unsafe { Clear_Scenario_210() });
    if !(unsafe {
        Read_Scenario_Ini_File_199(
            scenario_file_name.as_mut_ptr(),
            bin_file_name.as_mut_ptr(),
            scenario_name,
            true,
        )
    }) {
        return false;
    }
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HiddenPage_112_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_111_get_mut()),
        )
    });
    (*DLLForceMouseX_266_get_mut()) = 100;
    (*DLLForceMouseY_267_get_mut()) = 100;
    (*(*_Kbd_110_get_mut())).MouseQX = 100;
    (*(*_Kbd_110_get_mut())).MouseQY = 100;
    (*GlyphXClientSidebarWidthInLeptons_268_get_mut()) = 0;
    (unsafe {
        Play_Movie_223((*IntroMovie_65_get_mut()).as_mut_ptr())
    });
    (unsafe {
        Play_Movie_223((*BriefMovie_66_get_mut()).as_mut_ptr())
    });
    (unsafe {
        Play_Movie_224(
            (*ActionMovie_67_get_mut()).as_mut_ptr(),
            (*TransitTheme_81_get_mut()),
        )
    });
    (unsafe { DLLExportClass::Reset_Sidebars() });
    (unsafe { DLLExportClass::Reset_Player_Context() });
    let mut origin_coord: u32 = (unsafe {
        Coord_Add_82(
            (*Map_91_get_mut()).TacticalCoord,
            (unsafe { XY_Coord_9(1, 0) }),
        )
    });
    (unsafe {
        MapClass::Set_Tactical_Position(
            &raw mut (*Map_91_get_mut()),
            origin_coord,
        )
    });
    origin_coord = (unsafe {
        Coord_Add_82(
            (*Map_91_get_mut()).TacticalCoord,
            (unsafe { XY_Coord_9(-1_i32, 0) }),
        )
    });
    (unsafe {
        MapClass::Set_Tactical_Position(
            &raw mut (*Map_91_get_mut()),
            origin_coord,
        )
    });
    (unsafe { DLLExportClass::Calculate_Start_Positions() });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HiddenPage_112_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_111_get_mut()),
        )
    });
    (unsafe {
        Set_Logic_Page_222(&mut (*SeenBuff_113_get_mut()))
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*Map_91_get_mut()),
            true,
        )
    });
    (unsafe {
        MapClass::Render(&raw mut (*Map_91_get_mut()))
    });
    (unsafe {
        Set_Palette_215(
            ((*GamePalette_50_get_mut())
                as *mut c_void),
        )
    });
    return true;
}
pub unsafe fn Debug_Write_Shape_Type_297(
    mut type_: *const ObjectTypeClass,
    mut shapenum: i32,
) -> bool {
    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
    let mut file: CCFileClass = std::mem::zeroed();
    if !(((*type_).ImageData).is_null()) {
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s_%d".as_ptr(),
                Box::new([CrtArg::Str((*type_).IniName), (shapenum).into()]),
            )
        });
        (unsafe {
            _makepath_187(
                fullname.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                (buffer.as_mut_ptr()).cast_const(),
                c".PCX".as_ptr(),
            )
        });
        return (unsafe {
            Debug_Write_Shape_298(
                (fullname.as_mut_ptr()).cast_const(),
                (*type_).ImageData,
                shapenum,
                0,
                std::ptr::null(),
            )
        });
    }
    return false;
}
pub unsafe fn Debug_Write_Shape_298(
    mut file_name: *const c_char,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut flags: i32,
    mut ghostdata: *const c_void,
) -> bool {
    let mut shape_pointer: *mut c_char = (unsafe {
        Build_Frame_225(
            shapefile,
            shapenum,
            (*_ShapeBuffer_55_get_mut()),
        )
    });
    if (shape_pointer).is_null() {
        return false;
    }
    if (((unsafe { Get_Last_Frame_Length_226() }) as u32)
        > (*_ShapeBufferSize_56_get_mut()))
    {
        return false;
    }
    let mut width: i32 = ((unsafe { Get_Build_Frame_Width_200(shapefile) }) as i32);
    let mut height: i32 = ((unsafe { Get_Build_Frame_Height_201(shapefile) }) as i32);
    let mut temp_gbuffer: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct_1(&raw mut temp_gbuffer, width, height);
    let mut temp_viewport: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct_1(&raw mut temp_viewport, 
            (&mut temp_gbuffer as *mut GraphicBufferClass),
            0,
            0,
            width,
            height
        );
    (*WindowList_54_get_mut())
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWX) as usize] = 0;
    (*WindowList_54_get_mut())
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWY) as usize] = 0;
    (*WindowList_54_get_mut())
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWWIDTH) as usize] = width;
    (*WindowList_54_get_mut())
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWHEIGHT) as usize] =
        height;
    if ((flags) == (0)) {
        (unsafe {
            Buffer_Frame_To_Page_227(
                0,
                0,
                width,
                height,
                (shape_pointer as *mut c_void),
                &mut temp_viewport,
                (((ShapeFlagConstants_SHAPE_NORMAL as i32)
                    | (ShapeFlagConstants_SHAPE_WIN_REL as i32))
                    | ((*_shape_trans_299_get_mut()) as i32)),
            )
        });
    } else {
        (unsafe {
            Buffer_Frame_To_Page_228(
                0,
                0,
                width,
                height,
                (shape_pointer as *mut c_void),
                &mut temp_viewport,
                flags,
                ghostdata,
            )
        });
    }
    (unsafe {
        Write_PCX_File_244(
            (file_name as *mut c_char),
            &mut temp_viewport,
            (*GamePalette_50_get_mut()),
        )
    });
    return true;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _shape_trans_299_SyncCell<T>(T);
impl<T> std::ops::Deref for _shape_trans_299_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _shape_trans_299_SyncCell<T> {}
unsafe impl<T> Send for _shape_trans_299_SyncCell<T> {}

unsafe fn __static_init__shape_trans_299() -> _shape_trans_299_SyncCell<c_char> {
    _shape_trans_299_SyncCell(unsafe {  (64 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static _shape_trans_299: std::sync::OnceLock<_shape_trans_299_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _shape_trans_299_get() -> &'static c_char {
    &_shape_trans_299.get_or_init(|| unsafe { __static_init__shape_trans_299() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _shape_trans_299_get_mut() -> &'static mut c_char {
    let cell = _shape_trans_299.get_or_init(|| unsafe { __static_init__shape_trans_299() });
    &mut (*(cell as *const _shape_trans_299_SyncCell<c_char> as *mut _shape_trans_299_SyncCell<c_char>)).0
}
pub unsafe fn CNC_Advance_Instance_300(mut player_id: u64) -> bool {
    (*InMainLoop_49_get_mut()) = true;
    if ((*Frame_22_get_mut()) <= (10)) {
        (unsafe { GlyphX_Debug_Print_277(c"CNC_Advance_Instance - TD".as_ptr()) });
    }
    if ((player_id) != (0_u64)) {
        (unsafe { DLLExportClass::Set_Player_Context(player_id, false) });
    } else {
        (unsafe {
            DLLExportClass::Set_Player_Context(
                (*GlyphxPlayerIDs_251_get_mut())[(0) as usize],
                false,
            )
        });
    }
    (unsafe { Reallocate_Big_Shape_Buffer_242() });
    let mut input: i32 = (KeyNumConstants_KN_NONE as i32);
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    (unsafe {
        MapClass::Input(
            &raw mut (*Map_91_get_mut()),
            &mut input,
            x,
            y,
        )
    });
    if (((*GameToPlay_34_get_mut()) as i32)
        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        let mut old_player_ptr: *mut HouseClass =
            (*PlayerPtr_88_get_mut());
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*MPlayerCount_37_get_mut()))
            {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*MPlayerHouses_46_get_mut())
                                [(i) as usize],
                        )
                    });
                    (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(player_ptr) });
                    (unsafe { Sidebar_Glyphx_AI_216(player_ptr, &mut input) });
                }
                i.postfix_inc();
            }
        }
        (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(old_player_ptr) });
    }
    (unsafe {
        MapLayerStub::Sort(
            &raw mut (*Map_91_get_mut()).Layer
                [(LayerType_LAYER_GROUND) as usize],
        )
    });
    if !(*FirstUpdate_301_get_mut()) {
        let mut old_player_ptr: *mut HouseClass =
            (*PlayerPtr_88_get_mut());
        (unsafe {
            LogicClass::Clear_Recently_Created_Bits(
                &raw mut (*Logic_94_get_mut()),
            )
        });
        (unsafe {
            LogicClass::AI(&raw mut (*Logic_94_get_mut()))
        });
        (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(old_player_ptr) });
    }
    (*FirstUpdate_301_get_mut()) = false;
    if (((*GameToPlay_34_get_mut()) as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        (unsafe { Queue_AI_202() });
    } else {
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { DLLExportClass::Glyphx_Queue_AI() });
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*MPlayerCount_37_get_mut()))
                {
                    'for_body: {
                        let mut player_ptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*MPlayerHouses_46_get_mut())
                                    [(i) as usize],
                            )
                        });
                        (unsafe { Sidebar_Glyphx_Recalc_217(player_ptr) });
                    }
                    i.postfix_inc();
                }
            }
        }
    }
    if ((*EndCountDown_25_get_mut()) != 0) {
        (*EndCountDown_25_get_mut()).postfix_dec();
    }
    if (*PlayerWins_18_get_mut()) {
        (*PlayerLoses_19_get_mut()) = false;
        (*PlayerWins_18_get_mut()) = false;
        (*PlayerRestarts_20_get_mut()) = false;
        (unsafe {
            MapClass::Help_Text(
                &raw mut (*Map_91_get_mut()),
                0,
            )
        });
        (*InMainLoop_49_get_mut()) = false;
        (unsafe { GlyphX_Debug_Print_277(c"PlayerWins = true".as_ptr()) });
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { DLLExportClass::On_Multiplayer_Game_Over() });
        } else {
            (unsafe { DLLExportClass::On_Game_Over(player_id, true) });
        }
        return false;
    }
    if (*PlayerLoses_19_get_mut()) {
        (*PlayerWins_18_get_mut()) = false;
        (*PlayerLoses_19_get_mut()) = false;
        (*PlayerRestarts_20_get_mut()) = false;
        (unsafe {
            MapClass::Help_Text(
                &raw mut (*Map_91_get_mut()),
                0,
            )
        });
        (unsafe { GlyphX_Debug_Print_277(c"PlayerLoses = true".as_ptr()) });
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { DLLExportClass::On_Multiplayer_Game_Over() });
        } else {
            (unsafe { DLLExportClass::On_Game_Over(player_id, false) });
        }
        (*InMainLoop_49_get_mut()) = false;
        return false;
    }
    (*Frame_22_get_mut()).postfix_inc();
    if ((((*GameToPlay_34_get_mut()) as i32)
        != (GameEnum_GAME_NORMAL as i32))
        && ((*MPlayerGhosts_42_get_mut()) != 0))
        && ((unsafe { IRandom_203(0, 10000) }) == (1))
    {
        (unsafe { DLLExportClass::Computer_Message(false) });
    }
    (unsafe { MapClass::Clean(&raw mut (*Map_91_get_mut())) });
    if !(unsafe {
        MapClass::Validate(&raw mut (*Map_91_get_mut()))
    }) {
        (unsafe { GlyphX_Debug_Print_277(c"Map.Validate() failed".as_ptr()) });
        (unsafe {
            MapClass::Validate(&raw mut (*Map_91_get_mut()))
        });
    }
    (*InMainLoop_49_get_mut()) = false;
    if (*ProgEndCalled_240_get_mut()) {
        (unsafe { GlyphX_Debug_Print_277(c"ProgEndCalled - GameActive = false".as_ptr()) });
        (*GameActive_26_get_mut()) = false;
    }
    if (unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
        (unsafe {
            MapClass::Render(&raw mut (*Map_91_get_mut()))
        });
    }
    (unsafe { Color_Cycle_243() });
    return (*GameActive_26_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FirstUpdate_301_SyncCell<T>(T);
impl<T> std::ops::Deref for FirstUpdate_301_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FirstUpdate_301_SyncCell<T> {}
unsafe impl<T> Send for FirstUpdate_301_SyncCell<T> {}

unsafe fn __static_init_FirstUpdate_301() -> FirstUpdate_301_SyncCell<bool> {
    FirstUpdate_301_SyncCell(unsafe { 
    (((*GameToPlay_34_get_mut()) as i32)
        != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))

    })
}

/// The static, initialised exactly once.
pub static FirstUpdate_301: std::sync::OnceLock<FirstUpdate_301_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FirstUpdate_301_get() -> &'static bool {
    &FirstUpdate_301.get_or_init(|| unsafe { __static_init_FirstUpdate_301() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FirstUpdate_301_get_mut() -> &'static mut bool {
    let cell = FirstUpdate_301.get_or_init(|| unsafe { __static_init_FirstUpdate_301() });
    &mut (*(cell as *const FirstUpdate_301_SyncCell<bool> as *mut FirstUpdate_301_SyncCell<bool>)).0
}
pub unsafe fn CNC_Save_Load_302(
    mut save: bool,
    mut file_path_and_name: *const c_char,
    mut game_type: *const c_char,
) -> bool {
    let mut result: bool = false;
    if save {
        result = (unsafe { Save_Game_207(file_path_and_name, c"internal".as_ptr()) });
    } else {
        if (game_type).is_null() {
            return false;
        }
        if ((unsafe { stricmp_181(game_type, c"GAME_NORMAL".as_ptr()) }) == (0)) {
            (*GameToPlay_34_get_mut()) = GameEnum_GAME_NORMAL;
        } else {
            if ((unsafe { stricmp_181(game_type, c"GAME_GLYPHX_MULTIPLAYER".as_ptr()) }) == (0)) {
                (*GameToPlay_34_get_mut()) =
                    GameEnum_GAME_GLYPHX_MULTIPLAYER;
                (*ScenPlayer_29_get_mut()) =
                    ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
            } else {
                return false;
            }
        }
        result = (unsafe { Load_Game_205(file_path_and_name) });
        if ((result as i32) == (false as i32)) {
            return false;
        }
        (unsafe {
            DLLExportClass::Set_Player_Context(
                (*GlyphxPlayerIDs_251_get_mut())[(0) as usize],
                true,
            )
        });
        (unsafe {
            DLLExportClass::Cancel_Placement(
                (*GlyphxPlayerIDs_251_get_mut())[(0) as usize],
                -1_i32,
                -1_i32,
            )
        });
        (unsafe {
            Set_Logic_Page_222(&mut (*SeenBuff_113_get_mut()))
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_111_get_mut()),
            )
        });
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*Map_91_get_mut()),
                true,
            )
        });
        if (unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
            (unsafe {
                MapClass::Render(&raw mut (*Map_91_get_mut()))
            });
        }
        (unsafe {
            Set_Palette_215(
                ((*GamePalette_50_get_mut())
                    as *mut c_void),
            )
        });
    }
    return result;
}
pub unsafe fn CNC_Set_Difficulty_303(mut difficulty: i32) {
    if (((*GameToPlay_34_get_mut()) as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        (unsafe { Set_Scenario_Difficulty_209(difficulty) });
    }
}
pub unsafe fn CNC_Handle_Player_Switch_To_AI_304(mut player_id: u64) {
    if ((*PlayerWins_18_get_mut())
        || (*PlayerLoses_19_get_mut()))
        || (unsafe { DLLExportClass::Get_Game_Over() })
    {
        return;
    }
    (unsafe { GlyphX_Debug_Print_277(c"CNC_Handle_Player_Switch_To_AI".as_ptr()) });
    if (((*GameToPlay_34_get_mut()) as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        return;
    }
    if ((player_id) != (0_u64)) {
        (unsafe { DLLExportClass::Set_Player_Context(player_id, false) });
        if !(*PlayerPtr_88_get_mut()).is_null() {
            (unsafe {
                HouseClass::Flag_To_Die(
                    &raw mut (*(*PlayerPtr_88_get_mut())),
                )
            });
        }
    }
}
pub unsafe fn CNC_Handle_Human_Team_Wins_305(mut quitting_player_id: u64) {
    (unsafe { GlyphX_Debug_Print_277(c"CNC_Handle_Human_Team_Wins".as_ptr()) });
    (unsafe { DLLExportClass::Force_Human_Team_Wins(quitting_player_id) });
}
pub unsafe fn CNC_Start_Mission_Timer_306(mut time: i32) {}
pub unsafe fn CNC_Get_Start_Game_Info_307(
    mut player_id: u64,
    start_location_waypoint_index: *mut i32,
) -> bool {
    (*start_location_waypoint_index) = 0;
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return false;
    }
    (*start_location_waypoint_index) =
        (*(*PlayerPtr_88_get_mut())).StartLocationOverride;
    return true;
}

pub unsafe fn On_Message_309(
    mut message: *const c_char,
    mut timeout_seconds: f32,
    mut message_type: EventCallbackMessageEnum,
    mut message_id: i64,
) {
    (unsafe {
        DLLExportClass::On_Message(
            (*PlayerPtr_88_get_mut()).cast_const(),
            message,
            timeout_seconds,
            message_type,
            message_id,
        )
    });
}
pub unsafe fn On_Message_310(
    mut message: *const c_char,
    mut timeout_seconds: f32,
    mut message_id: i64,
) {
    (unsafe {
        DLLExportClass::On_Message(
            (*PlayerPtr_88_get_mut()).cast_const(),
            message,
            timeout_seconds,
            EventCallbackMessageEnum_MESSAGE_TYPE_DIRECT,
            message_id,
        )
    });
}
pub unsafe fn On_Defeated_Message_311(mut message: *const c_char, mut timeout_seconds: f32) {
    (unsafe {
        DLLExportClass::On_Message(
            (*PlayerPtr_88_get_mut()).cast_const(),
            message,
            timeout_seconds,
            EventCallbackMessageEnum_MESSAGE_TYPE_PLAYER_DEFEATED,
            (-1_i32 as i64),
        )
    });
}

pub unsafe fn CNC_Get_Game_State_312(
    mut state_type: GameStateRequestEnum,
    mut player_id: u64,
    mut buffer_in: *mut u8,
    mut buffer_size: u32,
) -> bool {
    let mut got_state: bool = false;
    'switch: {
        match { (state_type as i32) } {
            __v if __v == (GameStateRequestEnum_GAME_STATE_LAYERS as i32) => {
                got_state =
                    (unsafe { DLLExportClass::Get_Layer_State(player_id, buffer_in, buffer_size) });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_SIDEBAR as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Sidebar_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_PLACEMENT as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Placement_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_DYNAMIC_MAP as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Dynamic_Map_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_SHROUD as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Shroud_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_OCCUPIER as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Occupier_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_PLAYER_INFO as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Player_Info_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_STATIC_MAP as i32) => {
                if ((buffer_size as usize) < (::std::mem::size_of::<CNCMapDataStruct>())) {
                    got_state = false;
                    break 'switch;
                }
                let mut map_cell_x: i32 =
                    (*Map_91_get_mut()).MapCellX;
                let mut map_cell_y: i32 =
                    (*Map_91_get_mut()).MapCellY;
                let mut map_cell_width: i32 =
                    (*Map_91_get_mut()).MapCellWidth;
                let mut map_cell_height: i32 =
                    (*Map_91_get_mut()).MapCellHeight;
                let mut map_data: *mut CNCMapDataStruct = (buffer_in as *mut CNCMapDataStruct);
                (*map_data).OriginalMapCellX = map_cell_x;
                (*map_data).OriginalMapCellY = map_cell_y;
                (*map_data).OriginalMapCellWidth = map_cell_width;
                (*map_data).OriginalMapCellHeight = map_cell_height;
                if ((map_cell_x) > (0)) {
                    map_cell_x.postfix_dec();
                    map_cell_width.postfix_inc();
                }
                if ((map_cell_width) < (128)) {
                    map_cell_width.postfix_inc();
                }
                if ((map_cell_y) > (0)) {
                    map_cell_y.postfix_dec();
                    map_cell_height.postfix_inc();
                }
                if ((map_cell_height) < (128)) {
                    map_cell_height.postfix_inc();
                }
                (*map_data).MapCellX = map_cell_x;
                (*map_data).MapCellY = map_cell_y;
                (*map_data).MapCellWidth = map_cell_width;
                (*map_data).MapCellHeight = map_cell_height;
                (*map_data).Theater = (((*Map_91_get_mut())
                    .Theater) as CnCTheaterType);
                {
                    let mut __tmp_9 =
                        { ((*map_data).ScenarioName.as_mut_ptr() as *mut c_void) };
                    let mut byte_0 = __tmp_9 as *mut u8;
                    for offset in 0..::std::mem::size_of::<[c_char; 512]>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_9
                };
                if (((*Map_91_get_mut()).Theater)
                    == (CnCTheaterType_CNC_THEATER_DESERT as i32))
                    && ((*Scenario_28_get_mut()) == (21_u32))
                {
                    (unsafe {
                        let ___dest: *mut c_char = (*map_data).ScenarioName.as_mut_ptr();
                        let ___n: usize = (::std::mem::size_of::<[c_char; 512]>() as usize)
                            .wrapping_sub(1_usize);
                        cnc_strncpy(___dest, c"SCB81EA".as_ptr(), ___n)
                    });
                } else {
                    (unsafe {
                        let ___dest: *mut c_char = (*map_data).ScenarioName.as_mut_ptr();
                        let ___n: usize = (::std::mem::size_of::<[c_char; 512]>() as usize)
                            .wrapping_sub(1_usize);
                        cnc_strncpy(
                            ___dest,
                            ((*ScenarioName_32_get_mut())
                                .as_mut_ptr())
                            .cast_const(),
                            ___n,
                        )
                    });
                }
                let mut cell_index: i32 = 0;
                let mut cell_name: [c_char; 260] = [(0 as c_char); 260];
                let mut icon_number: [c_char; 32] = [(0 as c_char); 32];
                {
                    let mut y: i32 = 0;
                    'loop_: while ((y) < (map_cell_height)) {
                        'for_body: {
                            {
                                let mut x: i32 = 0;
                                'loop__30: while ((x) < (map_cell_width)) {
                                    'for_body_24: {
                                        let mut cell: i16 = (unsafe {
                                            XY_Cell_8(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                        });
                                        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index(
                                                &raw mut (*Map_91_get_mut()),
                                                cell,
                                            )
                                        }))
                                            as *mut CellClass);
                                        cell_name[(0) as usize] = (0 as c_char);
                                        let mut icon: i32 = 0;
                                        let mut image_data: *mut c_void =
                                            std::ptr::null_mut();
                                        if (unsafe {
                                            CellClass::Get_Template_Info(
                                                &raw mut (*(cellptr as *mut CellClass)),
                                                cell_name.as_mut_ptr(),
                                                &mut icon,
                                                &mut image_data,
                                            )
                                        }) {
                                            (unsafe {
                                                itoa_182(icon, icon_number.as_mut_ptr(), 10)
                                            });
                                            (unsafe {
                                                cnc_strncat(
                                                    cell_name.as_mut_ptr(),
                                                    c"_i".as_ptr(),
                                                    32_usize,
                                                )
                                            });
                                            (unsafe {
                                                cnc_strncat(
                                                    cell_name.as_mut_ptr(),
                                                    (icon_number.as_mut_ptr()).cast_const(),
                                                    32_usize,
                                                )
                                            });
                                            (unsafe {
                                                cnc_strncat(
                                                    cell_name.as_mut_ptr(),
                                                    c".tga".as_ptr(),
                                                    32_usize,
                                                )
                                            });
                                            cell_name[(31) as usize] = (0 as c_char);
                                            let cell_info: *mut CNCStaticCellStruct =
                                                &mut (*map_data).StaticCells
                                                    [(cell_index.postfix_inc()) as usize];
                                            (unsafe {
                                                cnc_strncpy(
                                                    (*cell_info).TemplateTypeName.as_mut_ptr(),
                                                    (cell_name.as_mut_ptr()).cast_const(),
                                                    32_usize,
                                                )
                                            });
                                            (*cell_info).TemplateTypeName[(31) as usize] =
                                                (0 as c_char);
                                            (*cell_info).IconNumber = icon;
                                        }
                                    }
                                    x.postfix_inc();
                                }
                            }
                        }
                        y.postfix_inc();
                    }
                }
                got_state = true;
                break 'switch;
            }
            _ => {
                got_state = false;
                break 'switch;
            }
        }
    };
    return got_state;
}
pub unsafe fn CNC_Handle_Game_Request_313(mut request_type: GameRequestEnum) {
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (GameRequestEnum_INPUT_GAME_MOVIE_DONE as i32) => {
                (*InMainLoop_49_get_mut()) = true;
                break 'switch;
            }
            _ => {}
        }
    };
}
pub unsafe fn CNC_Handle_Game_Settings_Request_314(
    mut health_bar_display_mode: i32,
    mut resource_bar_display_mode: i32,
) {
    if !(unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
        return;
    }
    let mut new_hb_mode: SpecialClass_eHealthBarDisplayMode =
        ((health_bar_display_mode) as SpecialClass_eHealthBarDisplayMode);
    if ((new_hb_mode as i32)
        != ((*Special_90_get_mut()).HealthBarDisplayMode
            as i32))
    {
        (*Special_90_get_mut()).HealthBarDisplayMode =
            new_hb_mode;
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*Map_91_get_mut()),
                true,
            )
        });
    }
    let mut new_rb_mode: SpecialClass_eResourceBarDisplayMode =
        ((resource_bar_display_mode) as SpecialClass_eResourceBarDisplayMode);
    if ((new_rb_mode as i32)
        != ((*Special_90_get_mut()).ResourceBarDisplayMode
            as i32))
    {
        (*Special_90_get_mut()).ResourceBarDisplayMode =
            new_rb_mode;
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*Map_91_get_mut()),
                true,
            )
        });
    }
}
pub unsafe fn DLL_Draw_Intercept_315(
    mut shape_number: i32,
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut height: i32,
    mut flags: i32,
    mut object: *mut ObjectClass,
    mut shape_file_name: *const c_char,
    mut override_owner: c_char,
    mut scale: i32,
) {
    (unsafe {
        DLLExportClass::DLL_Draw_Intercept(
            shape_number,
            x,
            y,
            width,
            height,
            flags,
            object,
            shape_file_name,
            override_owner,
            scale,
        )
    });
}
pub unsafe fn DLL_Draw_Pip_Intercept_316(mut object: *const ObjectClass, mut pip: i32) {
    (unsafe { DLLExportClass::DLL_Draw_Pip_Intercept(object, pip) });
}
pub unsafe fn DLL_Draw_Line_Intercept_317(
    mut x: i32,
    mut y: i32,
    mut x1: i32,
    mut y1: i32,
    mut color: u8,
    mut frame: i32,
) {
    (unsafe { DLLExportClass::DLL_Draw_Line_Intercept(x, y, x1, y1, color, frame) });
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _export_count_318_SyncCell<T>(T);
impl<T> std::ops::Deref for _export_count_318_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _export_count_318_SyncCell<T> {}
unsafe impl<T> Send for _export_count_318_SyncCell<T> {}

unsafe fn __static_init__export_count_318() -> _export_count_318_SyncCell<i32> {
    _export_count_318_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static _export_count_318: std::sync::OnceLock<_export_count_318_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _export_count_318_get() -> &'static i32 {
    &_export_count_318.get_or_init(|| unsafe { __static_init__export_count_318() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _export_count_318_get_mut() -> &'static mut i32 {
    let cell = _export_count_318.get_or_init(|| unsafe { __static_init__export_count_318() });
    &mut (*(cell as *const _export_count_318_SyncCell<i32> as *mut _export_count_318_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct shadow_flags_319_SyncCell<T>(T);
impl<T> std::ops::Deref for shadow_flags_319_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for shadow_flags_319_SyncCell<T> {}
unsafe impl<T> Send for shadow_flags_319_SyncCell<T> {}

unsafe fn __static_init_shadow_flags_319() -> shadow_flags_319_SyncCell<i32> {
    shadow_flags_319_SyncCell(unsafe { 
    ((ShapeFlagConstants_SHAPE_PREDATOR as i32) | (ShapeFlagConstants_SHAPE_FADING as i32))

    })
}

/// The static, initialised exactly once.
pub static shadow_flags_319: std::sync::OnceLock<shadow_flags_319_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn shadow_flags_319_get() -> &'static i32 {
    &shadow_flags_319.get_or_init(|| unsafe { __static_init_shadow_flags_319() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn shadow_flags_319_get_mut() -> &'static mut i32 {
    let cell = shadow_flags_319.get_or_init(|| unsafe { __static_init_shadow_flags_319() });
    &mut (*(cell as *const shadow_flags_319_SyncCell<i32> as *mut shadow_flags_319_SyncCell<i32>)).0
}

pub unsafe fn CNC_Handle_Input_320(
    mut input_event: InputRequestEnum,
    mut special_key_flags: u8,
    mut player_id: u64,
    mut x1: i32,
    mut y1: i32,
    mut x2: i32,
    mut y2: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (input_event as i32) } {
            __v if __v == (InputRequestEnum_INPUT_REQUEST_SPECIAL_KEYS as i32) => {
                (unsafe { DLLExportClass::Set_Special_Key_Flags(special_key_flags) });
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_MOVE as i32) => {
                if !(unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
                    break 'switch;
                }
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
                if (coord != 0) {
                    if ((cell as i32)
                        != ((*Map_91_get_mut()).ZoneCell
                            as i32))
                    {
                        (unsafe {
                            MapClass::Set_Cursor_Pos(
                                &raw mut (*Map_91_get_mut()),
                                cell,
                            )
                        });
                    }
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_LEFT_CLICK as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut key: i32 = (((KeyNumConstants_KN_LMOUSE as i32)
                    | (KeyNumConstants_KN_RLSE_BIT as i32))
                    as i32);
                if ((unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    (unsafe {
                        TacticalClass::Clicked_On(
                            &raw mut (*TacButton_93_get_mut()),
                            &mut key,
                            (GadgetClass_GadgetFlags_LEFTRELEASE as u32),
                            100,
                            100,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_CLICK as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut key: i32 = (((KeyNumConstants_KN_RMOUSE as i32)
                    | (KeyNumConstants_KN_RLSE_BIT as i32))
                    as i32);
                if ((unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    (unsafe {
                        TacticalClass::Clicked_On(
                            &raw mut (*TacButton_93_get_mut()),
                            &mut key,
                            (GadgetClass_GadgetFlags_RIGHTRELEASE as u32),
                            100,
                            100,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_DOWN as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut key: i32 = ((KeyNumConstants_KN_RMOUSE) as i32);
                if ((unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    (unsafe {
                        TacticalClass::Clicked_On(
                            &raw mut (*TacButton_93_get_mut()),
                            &mut key,
                            (GadgetClass_GadgetFlags_RIGHTPRESS as u32),
                            100,
                            100,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_AREA as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (unsafe {
                    let _coord1: u32 = (unsafe { XYPixel_Coord_15(x1, y1) });
                    let _coord2: u32 = (unsafe { XYPixel_Coord_15(x2, y2) });
                    MapClass::Select_These(
                        &raw mut (*Map_91_get_mut()),
                        _coord1,
                        _coord2,
                        false,
                    )
                });
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_AREA_ADDITIVE as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (unsafe {
                    let _coord1: u32 = (unsafe { XYPixel_Coord_15(x1, y1) });
                    let _coord2: u32 = (unsafe { XYPixel_Coord_15(x2, y2) });
                    MapClass::Select_These(
                        &raw mut (*Map_91_get_mut()),
                        _coord1,
                        _coord2,
                        true,
                    )
                });
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_SELL_AT_POSITION as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
                if ((unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    (unsafe {
                        HouseClass::Sell_Wall(
                            &raw mut (*(*PlayerPtr_88_get_mut())),
                            cell,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_SELECT_AT_POSITION as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
                if ((unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    let mut key: i32 = (((KeyNumConstants_KN_LMOUSE as i32)
                        | (KeyNumConstants_KN_RLSE_BIT as i32))
                        as i32);
                    (unsafe {
                        TacticalClass::Selection_At_Mouse(
                            &raw mut (*TacButton_93_get_mut()),
                            (GadgetClass_GadgetFlags_LEFTRELEASE as u32),
                            &mut key,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_COMMAND_AT_POSITION as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
                if ((unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    let mut key: i32 = (((KeyNumConstants_KN_LMOUSE as i32)
                        | (KeyNumConstants_KN_RLSE_BIT as i32))
                        as i32);
                    (unsafe {
                        TacticalClass::Command_Object(
                            &raw mut (*TacButton_93_get_mut()),
                            (GadgetClass_GadgetFlags_LEFTRELEASE as u32),
                            &mut key,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v
                == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_1_AT_POSITION as i32)
                || __v
                    == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_2_AT_POSITION as i32)
                || __v
                    == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_3_AT_POSITION as i32)
                || __v
                    == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_4_AT_POSITION as i32) =>
            {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*DLLForceMouseX_266_get_mut()) = x1;
                (*DLLForceMouseY_267_get_mut()) = y1;
                (*(*_Kbd_110_get_mut())).MouseQX = x1;
                (*(*_Kbd_110_get_mut())).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_180(coord) });
                if ((unsafe {
                    MapClass::Pixel_To_Coord(
                        &raw mut (*Map_91_get_mut()),
                        x1,
                        y1,
                    )
                }) != 0)
                {}
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Structure_Request_321(
    mut request_type: StructureRequestEnum,
    mut player_id: u64,
    mut object_id: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_REPAIR_START as i32) => {
                (unsafe { DLLExportClass::Repair_Mode(player_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_REPAIR as i32) => {
                (unsafe { DLLExportClass::Repair(player_id, object_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_SELL_START as i32) => {
                (unsafe { DLLExportClass::Sell_Mode(player_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_SELL as i32) => {
                (unsafe { DLLExportClass::Sell(player_id, object_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_CANCEL as i32) => {
                (unsafe { DLLExportClass::Repair_Sell_Cancel(player_id) });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Unit_Request_322(mut request_type: UnitRequestEnum, mut player_id: u64) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (UnitRequestEnum_INPUT_UNIT_SCATTER as i32) => {
                (unsafe { DLLExportClass::Scatter_Selected(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_SELECT_NEXT as i32) => {
                (unsafe { DLLExportClass::Select_Next_Unit(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_SELECT_PREVIOUS as i32) => {
                (unsafe { DLLExportClass::Select_Previous_Unit(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_GUARD_MODE as i32) => {
                (unsafe { DLLExportClass::Selected_Guard_Mode(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_STOP as i32) => {
                (unsafe { DLLExportClass::Selected_Stop(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_FORMATION_TOGGLE as i32) => {
                (unsafe { DLLExportClass::Team_Units_Formation_Toggle_On(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_ON as i32) => {
                (unsafe { DLLExportClass::Units_Queued_Movement_Toggle(player_id, true) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_OFF as i32) => {
                (unsafe { DLLExportClass::Units_Queued_Movement_Toggle(player_id, false) });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Sidebar_Request_323(
    mut request_type: SidebarRequestEnum,
    mut player_id: u64,
    mut buildable_type: i32,
    mut buildable_id: i32,
    mut cell_x: i16,
    mut cell_y: i16,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION_MULTI as i32)
                || __v == (SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION as i32) =>
            {
                (unsafe {
                    DLLExportClass::Start_Construction(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32) => {
                (unsafe {
                    DLLExportClass::Hold_Construction(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32) => {
                (unsafe {
                    DLLExportClass::Cancel_Construction(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT as i32) => {
                (unsafe {
                    DLLExportClass::Start_Placement(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_PLACE as i32) => {
                (unsafe {
                    DLLExportClass::Place(player_id, buildable_type, buildable_id, cell_x, cell_y)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_CANCEL_PLACE as i32) => {
                (unsafe {
                    DLLExportClass::Cancel_Placement(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_SuperWeapon_Request_324(
    mut request_type: SuperWeaponRequestEnum,
    mut player_id: u64,
    mut buildable_type: i32,
    mut buildable_id: i32,
    mut x1: i32,
    mut y1: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v
                == (SuperWeaponRequestEnum_SUPERWEAPON_REQUEST_PLACE_SUPER_WEAPON as i32) =>
            {
                (unsafe {
                    DLLExportClass::Place_Super_Weapon(
                        player_id,
                        buildable_type,
                        buildable_id,
                        x1,
                        y1,
                    )
                });
                break 'switch;
            }
            _ => {}
        }
    };
}
pub unsafe fn CNC_Handle_ControlGroup_Request_325(
    mut request_type: ControlGroupRequestEnum,
    mut player_id: u64,
    mut control_group_index: u8,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_CREATE as i32) => {
                (unsafe { DLLExportClass::Create_Control_Group(control_group_index) });
                break 'switch;
            }
            __v if __v == (ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_TOGGLE as i32) => {
                (unsafe { DLLExportClass::Toggle_Control_Group_Selection(control_group_index) });
                break 'switch;
            }
            __v if __v
                == (ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_ADDITIVE_SELECTION as i32) =>
            {
                (unsafe { DLLExportClass::Add_To_Control_Group(control_group_index) });
                break 'switch;
            }
            _ => {}
        }
    };
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _map_width_shift_bits_326_SyncCell<T>(T);
impl<T> std::ops::Deref for _map_width_shift_bits_326_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _map_width_shift_bits_326_SyncCell<T> {}
unsafe impl<T> Send for _map_width_shift_bits_326_SyncCell<T> {}

unsafe fn __static_init__map_width_shift_bits_326() -> _map_width_shift_bits_326_SyncCell<i32> {
    _map_width_shift_bits_326_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static _map_width_shift_bits_326: std::sync::OnceLock<_map_width_shift_bits_326_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _map_width_shift_bits_326_get() -> &'static i32 {
    &_map_width_shift_bits_326.get_or_init(|| unsafe { __static_init__map_width_shift_bits_326() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _map_width_shift_bits_326_get_mut() -> &'static mut i32 {
    let cell = _map_width_shift_bits_326.get_or_init(|| unsafe { __static_init__map_width_shift_bits_326() });
    &mut (*(cell as *const _map_width_shift_bits_326_SyncCell<i32> as *mut _map_width_shift_bits_326_SyncCell<i32>)).0
}

pub unsafe fn Recalculate_Placement_Distances_327() {
    (unsafe { DLLExportClass::Recalculate_Placement_Distances() });
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _call_count_328_SyncCell<T>(T);
impl<T> std::ops::Deref for _call_count_328_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _call_count_328_SyncCell<T> {}
unsafe impl<T> Send for _call_count_328_SyncCell<T> {}

unsafe fn __static_init__call_count_328() -> _call_count_328_SyncCell<i32> {
    _call_count_328_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static _call_count_328: std::sync::OnceLock<_call_count_328_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _call_count_328_get() -> &'static i32 {
    &_call_count_328.get_or_init(|| unsafe { __static_init__call_count_328() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _call_count_328_get_mut() -> &'static mut i32 {
    let cell = _call_count_328.get_or_init(|| unsafe { __static_init__call_count_328() });
    &mut (*(cell as *const _call_count_328_SyncCell<i32> as *mut _call_count_328_SyncCell<i32>)).0
}

pub unsafe fn Logic_Switch_Player_Context_329(mut object: *mut ObjectClass) {
    (unsafe { DLLExportClass::Logic_Switch_Player_Context_69(object) });
}

pub unsafe fn Logic_Switch_Player_Context_330(mut object: *mut HouseClass) {
    (unsafe { DLLExportClass::Logic_Switch_Player_Context_70(object) });
}

pub unsafe fn Get_Current_Context_Sidebar_331(
    mut player_ptr: *mut HouseClass,
) -> *mut SidebarGlyphxClass {
    return (unsafe { DLLExportClass::Get_Current_Context_Sidebar(player_ptr) });
}

pub unsafe fn CNC_Handle_Debug_Request_332(
    mut debug_request_type: DebugRequestEnum,
    mut player_id: u64,
    mut object_name: *const c_char,
    mut x: i32,
    mut y: i32,
    mut unshroud: bool,
    mut enemy: bool,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (debug_request_type as i32) } {
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_SPAWN_OBJECT as i32) => {
                {
                    (unsafe { DLLExportClass::Debug_Spawn_Unit(object_name, x, y, enemy) });
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_FORCE_CRASH as i32) => {
                (*Debug_Force_Crash_59_get_mut()) = true;
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_KILL_OBJECT as i32) => {
                if ((cnc_strcmp(object_name, c"HEAL".as_ptr())) == (0)) {
                    (unsafe { DLLExportClass::Debug_Heal_Unit(x, y) });
                } else {
                    (unsafe { DLLExportClass::Debug_Kill_Unit(x, y) });
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_END_GAME as i32) => {
                {
                    let mut win: bool = true;
                    let lose: [c_char; 5] = std::mem::transmute(*b"LOSE\0");
                    if ((cnc_strcmp(lose.as_ptr(), object_name)) == (0)) {
                        win = false;
                    }
                    (*PlayerWins_18_get_mut()) = win;
                    (*PlayerLoses_19_get_mut()) = !(win);
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_UNSHROUD as i32) => {
                (*Debug_Unshroud_58_get_mut()) = unshroud;
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*Map_91_get_mut()),
                        true,
                    )
                });
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_SUPERWEAPON_RECHARGE as i32) => {
                (unsafe {
                    SuperClass::Forced_Charge(
                        &raw mut (*(*PlayerPtr_88_get_mut()))
                            .IonCannon,
                        true,
                    )
                });
                (unsafe {
                    SuperClass::Forced_Charge(
                        &raw mut (*(*PlayerPtr_88_get_mut()))
                            .NukeStrike,
                        true,
                    )
                });
                (unsafe {
                    SuperClass::Forced_Charge(
                        &raw mut (*(*PlayerPtr_88_get_mut()))
                            .AirStrike,
                        true,
                    )
                });
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_END_PRODUCTION as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_FactoryClass_::Count(
                                    &raw const (*Factories_100_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut factory: *mut FactoryClass = (unsafe {
                                    TFixedIHeapClass_FactoryClass_::Ptr(
                                        &raw mut (*Factories_100_get_mut()),
                                        index,
                                    )
                                });
                                if (*(unsafe { FactoryClass::Get_House(&raw mut (*(factory as *mut FactoryClass))) }))
                                    .IsHuman
                                {
                                    (unsafe {
                                        FactoryClass::Force_Complete(
                                            &raw mut (*(unsafe {
                                                TFixedIHeapClass_FactoryClass_::Ptr(
                                                    &raw mut (*Factories_100_get_mut()),
                                                    index,
                                                )
                                            })),
                                        )
                                    });
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_ADD_RESOURCES as i32) => {
                {
                    if !(object_name).is_null() {
                        let mut amount: i32 = (unsafe { cnc_atoi(object_name) });
                        (*(*PlayerPtr_88_get_mut()))
                            .Credits += amount;
                        if (((*(*PlayerPtr_88_get_mut()))
                            .Credits)
                            < (0))
                        {
                            (*(*PlayerPtr_88_get_mut()))
                                .Credits = 0;
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_UNLOCK_BUILDABLES as i32) => {
                (*(*PlayerPtr_88_get_mut()))
                    .DebugUnlockBuildables =
                    !((*(*PlayerPtr_88_get_mut()))
                        .DebugUnlockBuildables);
                (*(*PlayerPtr_88_get_mut())).IsRecalcNeeded =
                    true;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Beacon_Request_334(
    mut beacon_request_type: BeaconRequestEnum,
    mut player_id: u64,
    mut pixel_x: i32,
    mut pixel_y: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    if (unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
        return;
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_AnimClass_::Count(
                    &raw const (*Anims_103_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut anim: *mut AnimClass = (unsafe {
                    TFixedIHeapClass_AnimClass_::Ptr(
                        &raw mut (*Anims_103_get_mut()),
                        index,
                    )
                });
                if ((!((anim).is_null()))
                    && ((unsafe {
                        AnimClass::operator_eq(&raw const (*(anim as *const AnimClass)), AnimType_ANIM_BEACON)
                    }) || (unsafe {
                        AnimClass::operator_eq(&raw const (*(anim as *const AnimClass)), AnimType_ANIM_BEACON_VIRTUAL)
                    })))
                    && (((*anim).OwnerHouse)
                        == ((*(*(*PlayerPtr_88_get_mut()))
                            .Class)
                            .House))
                {
                    {
                        let mut __p = anim;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            }
            index.prefix_inc();
        }
    }
    (unsafe {
        QueueClass_EventClass__64_::Add(
            &raw mut (*OutList_97_get_mut()),
            {
                let mut __v: EventClass = std::mem::zeroed();
                EventClass::construct_4(
                    &raw mut __v,
                    AnimType_ANIM_BEACON,
                    (*(*(*PlayerPtr_88_get_mut())).Class)
                        .House,
                    (unsafe {
                        MapClass::Pixel_To_Coord(
                            &raw mut (*Map_91_get_mut()),
                            pixel_x,
                            pixel_y,
                        )
                    }),
                    (unsafe {
                        HouseClass::Get_Allies(
                            &raw const (*(*PlayerPtr_88_get_mut())
                            .cast_const()),
                        )
                    }),
                );
                __v
            },
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_HouseClass_::Count(
                    &raw const (*Houses_105_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe {
                    TFixedIHeapClass_HouseClass_::Ptr(
                        &raw mut (*Houses_105_get_mut()),
                        index,
                    )
                });
                if (((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman))
                    && (unsafe {
                        HouseClass::Is_Ally(
                            &raw const (*(*PlayerPtr_88_get_mut())
                            .cast_const()),
                            (hptr).cast_const(),
                        )
                    })
                {
                    (unsafe {
                        DLLExportClass::On_Sound_Effect(
                            (hptr).cast_const(),
                            (VocType_VOC_BEACON as i32),
                            c"".as_ptr(),
                            0,
                            0_u32,
                        )
                    });
                }
            }
            index.prefix_inc();
        }
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct debug_damage_335_SyncCell<T>(T);
impl<T> std::ops::Deref for debug_damage_335_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for debug_damage_335_SyncCell<T> {}
unsafe impl<T> Send for debug_damage_335_SyncCell<T> {}

unsafe fn __static_init_debug_damage_335() -> debug_damage_335_SyncCell<i32> {
    debug_damage_335_SyncCell(unsafe {  1000 
    })
}

/// The static, initialised exactly once.
pub static debug_damage_335: std::sync::OnceLock<debug_damage_335_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn debug_damage_335_get() -> &'static i32 {
    &debug_damage_335.get_or_init(|| unsafe { __static_init_debug_damage_335() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn debug_damage_335_get_mut() -> &'static mut i32 {
    let cell = debug_damage_335.get_or_init(|| unsafe { __static_init_debug_damage_335() });
    &mut (*(cell as *const debug_damage_335_SyncCell<i32> as *mut debug_damage_335_SyncCell<i32>)).0
}

pub unsafe fn DLL_Export_Get_Input_Key_State_336(mut key: i32) -> bool {
    return (unsafe { DLLExportClass::Get_Input_Key_State(key) });
}
pub unsafe fn DLLSave_337(file: *mut FileClass) -> bool {
    return (unsafe { DLLExportClass::Save(file) });
}
pub unsafe fn DLLLoad_338(file: *mut FileClass) -> bool {
    return (unsafe { DLLExportClass::Load(file) });
}

pub unsafe fn DLL_Code_Pointers_339() {
    (unsafe { DLLExportClass::Code_Pointers() });
}
pub unsafe fn DLL_Decode_Pointers_340() {
    (unsafe { DLLExportClass::Decode_Pointers() });
}

pub unsafe fn __cpp2rust_init_globals() {
    *VISIBLE_FLAGS_ALL_6_get();
    *Stub_RenderCount_115_get();
    *Stub_CleanCount_116_get();
    *Stub_ValidateCount_117_get();
    *Stub_FlagRedrawCount_118_get();
    *Stub_InputCount_119_get();
    *Stub_SetTacticalCount_120_get();
    *Stub_ClearScenarioCount_121_get();
    *Stub_QueueAICount_122_get();
    *Stub_SetDifficultyLast_123_get();
    *Stub_SetDifficultyCount_124_get();
    *Stub_PlayMovieCount_125_get();
    *Stub_SetPaletteCount_126_get();
    *Stub_HandleTeamCount_127_get();
    *Stub_HandleTeamLast_128_get();
    *Stub_UnselectAllCount_129_get();
    *Stub_LoadGameCount_130_get();
    *Stub_SaveGameCount_131_get();
    *Stub_StartScenarioCount_132_get();
    *Stub_IRandomLastMin_133_get();
    *Stub_IRandomLastMax_134_get();
    *Stub_IRandomReturn_135_get();
    *Stub_SafeArrayCreateCount_136_get();
    *Stub_SafeArrayLastVT_137_get();
    *Stub_SafeArrayLastElements_138_get();
    *Stub_SafeArrayAccessCount_139_get();
    *Stub_SafeArrayUnaccessCount_140_get();
    *Stub_SafeArrayFailAccess_141_get();
    *Stub_CCFileCtorCount_83_get();
    *Stub_CCFileReadCount_142_get();
    *Stub_ClearSearchDrivesCount_143_get();
    *Stub_ResetRawPathCount_144_get();
    *Stub_SetSearchDrivesCount_145_get();
    *Stub_SetSearchDrivesLast_146_get();
    *Stub_FileCtorCount_85_get();
    *Stub_MixFileCtorCount_84_get();
    *Stub_MixFileRetrieveCount_147_get();
    *Stub_BuildFrameCount_148_get();
    *Stub_BufferFrameCount_149_get();
    *Stub_SetLogicPageCount_150_get();
    *Stub_SidebarAICount_151_get();
    *Stub_SidebarRecalcCount_152_get();
    *Stub_ReadScenarioIniCount_153_get();
    *Stub_ReadScenarioIniReturn_154_get();
    *Stub_LoadGameReturn_155_get();
    *Stub_SaveGameReturn_156_get();
    *Stub_StartScenarioReturn_157_get();
    *Stub_TargetLegalReturn_158_get();
    *Stub_BestObjectActionReturn_159_get();
    *Stub_TimeGetTimeReturn_160_get();
    *PlayerWins_18_get();
    *PlayerLoses_19_get();
    *PlayerRestarts_20_get();
    *SabotagedType_21_get();
    *Frame_22_get();
    *Waypoint_23_get();
    *Whom_24_get();
    *EndCountDown_25_get();
    *GameActive_26_get();
    *ScenarioInit_27_get();
    *Scenario_28_get();
    *ScenPlayer_29_get();
    *ScenDir_30_get();
    *ScenVar_31_get();
    *ScenarioName_32_get();
    *BuildLevel_33_get();
    *GameToPlay_34_get();
    *MPlayerMax_35_get();
    *MPlayerLocalID_36_get();
    *MPlayerCount_37_get();
    *MPlayerBases_38_get();
    *MPlayerCredits_39_get();
    *MPlayerTiberium_40_get();
    *MPlayerGoodies_41_get();
    *MPlayerGhosts_42_get();
    *MPlayerSolo_43_get();
    *MPlayerUnitCount_44_get();
    *MPlayerID_45_get();
    *MPlayerHouses_46_get();
    *MPlayerNames_47_get();
    *Seed_48_get();
    *InMainLoop_49_get();
    *GamePalette_50_get();
    *BlackPalette_51_get();
    *WhitePalette_52_get();
    *OriginalPalette_53_get();
    *WindowList_54_get();
    *_ShapeBuffer_55_get();
    *_ShapeBufferSize_56_get();
    *SeenBuffPtr_57_get();
    *Debug_Unshroud_58_get();
    *Debug_Force_Crash_59_get();
    *Debug_Map_60_get();
    *AllowVoice_61_get();
    *AreThingiesEnabled_62_get();
    *IsTheaterShape_63_get();
    *TempleIoned_64_get();
    *IntroMovie_65_get();
    *BriefMovie_66_get();
    *ActionMovie_67_get();
    *WinMovie_68_get();
    *LoseMovie_69_get();
    *WinMovie2_70_get();
    *WinMovie3_71_get();
    *WinMovie4_72_get();
    *CurrentPalette_73_get();
    *TransitTheme_81_get();
    *Weapons_86_get();
    *PlayerPtr_88_get();
    *Rule_89_get();
    *Special_90_get();
    *Map_91_get();
    *Logic_94_get();
    *Base_95_get();
    *OutList_97_get();
    *DoList_98_get();
    *Units_99_get();
    *Factories_100_get();
    *Infantry_101_get();
    *Buildings_102_get();
    *Anims_103_get();
    *Aircraft_104_get();
    *Houses_105_get();
    *Bullets_106_get();
    *Smudges_107_get();
    *Terrains_108_get();
    *CurrentObject_109_get();
    *_Kbd_110_get();
    *VisiblePage_111_get();
    *HiddenPage_112_get();
    *SeenBuff_113_get();
    *HidPage_114_get();
    *Stub_Houses_161_get();
    *Stub_HouseTypes_162_get();
    *Stub_BuildingTypes_163_get();
    *Stub_UnitTypes_164_get();
    *Stub_InfantryTypes_165_get();
    *Stub_AircraftTypes_166_get();
    *Stub_BulletTypes_167_get();
    *Stub_OverlayTypes_168_get();
    *Stub_Smudges_169_get();
    let _ = Stub_ObjectType_170_get();
    *Stub_TechnoType_171_get();
    *Stub_Cells_172_get();
    let _ = Stub_Objects_173_get();
    *Stub_Technos_174_get();
    *Stub_Buildings_175_get();
    *Stub_Weapons_176_get();
    *dllinterface_td_rand_state_184_get();
    *Stub_DLLStartupCount_233_get();
    *Stub_ReallocateShapeCount_234_get();
    *Stub_ColorCycleCount_235_get();
    *Stub_WritePCXCount_236_get();
    *SoundEffectName_237_get();
    *Speech_238_get();
    *Views_239_get();
    *ProgEndCalled_240_get();
    *IgnoreViewConstraints_92_get();
    *TacButton_93_get();
    *CurrentDrawCount_252_get();
    *TotalObjectCount_253_get();
    *SortOrder_254_get();
    *ExportLayer_255_get();
    *ObjectList_256_get();
    *MultiplayerSidebars_260_get();
    *GlyphxPlayerIDs_251_get();
    *CurrentLocalPlayerIndex_258_get();
    *MultiplayerStartPositions_261_get();
    *PlacementType_262_get();
    *PlacementDistance_263_get();
    *SpecialKeyFlags_264_get();
    *ModSearchPaths_265_get();
    *GameOver_259_get();
    *DLLForceMouseX_266_get();
    *DLLForceMouseY_267_get();
    *EventCallback_257_get();
    *GlyphXClientSidebarWidthInLeptons_268_get();
    *MPlayerIsHuman_269_get();
    *MPlayerTeamIDs_270_get();
    *MPlayerStartLocations_271_get();
    *ShareAllyVisibility_272_get();
    *_map_width_shift_bits_326_get();
}

// --- What_Am_I on ObjectClass-derived classes ---
// cpp2rust emitted What_Am_I only on ObjectClass (the defining
// class); the TU calls it through TechnoClass/BuildingClass/etc.
// pointers. Same recorder default the stub returns (RTTI_NONE).
impl TechnoClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl FootClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl InfantryClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl UnitClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl AircraftClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl BuildingClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl AnimClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl OverlayClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl TerrainClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl BulletClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl SmudgeClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}

// --- Create_One_Of on TechnoType-derived type classes ---
// cpp2rust emitted Create_One_Of only on TechnoTypeClass (the
// defining class); the TU calls it through the derived type
// pointers. Same recorder default the stub returns (null).
impl BuildingTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl UnitTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl InfantryTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl AircraftTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}

// --- HouseClass::ScreenShakeTime conversion ---
// The stub's `struct ScreenShakeStub { operator int(void) const; }`
// lowers to a `to_i32` associated call; the stub recorder converts
// to 0 (no shake time scripted).
impl HouseClass_ScreenShakeStub {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        let _ = this;
        return 0;
    }
}
