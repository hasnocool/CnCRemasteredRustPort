use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type TemplateType = u8;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub type OverlayType = i8;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 0;
pub type SmudgeType = i8;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 0;
pub type FacingType = c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type DirType = u8;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 1;
pub const DirType_DIR_E: DirType = 2;
pub const DirType_DIR_SE: DirType = 3;
pub const DirType_DIR_S: DirType = 4;
pub const DirType_DIR_SW: DirType = 5;
pub const DirType_DIR_W: DirType = 6;
pub const DirType_DIR_NW: DirType = 7;
pub const DirType_DIR_COUNT: DirType = 8;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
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
pub unsafe fn Build_Target_0(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | (value as u32)) as u16);
}
pub unsafe fn Cell_X_1(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_2(mut cell: i16) -> i32 {
    return ((((((cell as u16) as i32) >> (7)) as u32) & (127_u32)) as i32);
}
pub unsafe fn XY_Cell_3(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Coord_X_4(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_5(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Cell_6(mut coord: u32) -> i16 {
    let mut xcell: u32 = (((coord as u32) >> (8)) & (255_u32));
    let mut ycell: u32 = (((coord as u32) >> (24)) & (255_u32));
    return ((((xcell) & (127_u32)) | (((ycell) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_7(mut cell: i16) -> u32 {
    let mut x: u32 = (((cell as u16) as u32) & (127_u32));
    let mut y: u32 = (((((cell as u16) as i32) >> (7)) as u32) & (127_u32));
    return (((((((256) / (2)) as u32) | ((x) << (8))) | ((((256) / (2)) << (16)) as u32))
        | ((y) << (24))) as u32);
}
pub unsafe fn Coord_Whole_8(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
pub unsafe fn template_is_delim_10(mut c: c_char, mut delim: *const c_char) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while (((*delim.offset((i) as isize)) as i32) != (('\0' as c_char) as i32)) {
            'for_body: {
                if (((*delim.offset((i) as isize)) as i32) == (c as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    return (false);
}
pub unsafe fn template_strtok_11(
    mut s: *mut c_char,
    mut delim: *const c_char,
) -> *mut c_char {
    let mut p: *mut c_char = if (!((s).is_null())) {
        s
    } else {
        (*TemplateStrtokState_9_get_mut())
    };
    if (p).is_null() {
        return std::ptr::null_mut();
    }
    'loop_: while (((*p) as i32) != (('\0' as c_char) as i32))
        && (unsafe { template_is_delim_10((*p), delim) })
    {
        p.postfix_inc();
    }
    if (((*p) as i32) == (('\0' as c_char) as i32)) {
        (*TemplateStrtokState_9_get_mut()) =
            std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut start: *mut c_char = p;
    'loop_: while (((*p) as i32) != (('\0' as c_char) as i32))
        && (!(unsafe { template_is_delim_10((*p), delim) }))
    {
        p.postfix_inc();
    }
    if (((*p) as i32) != (('\0' as c_char) as i32)) {
        (*p) = ('\0' as c_char);
        (*TemplateStrtokState_9_get_mut()) =
            p.offset((1) as isize);
    } else {
        (*TemplateStrtokState_9_get_mut()) =
            std::ptr::null_mut();
    }
    return (start);
}
pub unsafe fn template_strcat_12(
    mut dst: *mut c_char,
    mut src: *const c_char,
) -> *mut c_char {
    let mut p: *mut c_char = dst;
    'loop__2: while ((*p) != 0) {
        p.postfix_inc();
    }
    'loop_: while (((match ({ (*src.postfix_inc()) }, &mut (*p.postfix_inc())) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = __tmp_0;
            (*__tmp_1)
        }
    }) as i32)
        != (('\0' as c_char) as i32))
    {}
    return (dst);
}
pub unsafe fn template_strcspn_13(
    mut s: *const c_char,
    mut reject: *const c_char,
) -> i32 {
    let mut count: i32 = 0;
    'loop_: while (((*s.offset((count) as isize)) as i32) != (('\0' as c_char) as i32)) {
        'for_body: {
            {
                let mut i: i32 = 0;
                'loop__3: while (((*reject.offset((i) as isize)) as i32)
                    != (('\0' as c_char) as i32))
                {
                    'for_body_2: {
                        if (((*s.offset((count) as isize)) as i32)
                            == ((*reject.offset((i) as isize)) as i32))
                        {
                            return (count);
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        count.postfix_inc();
    }
    return (count);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IconSetStub {
    pub Map: i32,
    pub Bytes: [u8; 256],
}
impl Default for IconSetStub {
    fn default() -> Self {
        unsafe {
            IconSetStub {
                Map: 0_i32,
                Bytes: [0_u8; 256],
            }
        }
    }
}
pub unsafe fn Get_Icon_Set_Map_15(mut iconset: *const c_void) -> *mut c_void {
    if !(!(iconset).is_null()) {
        return std::ptr::null_mut();
    }
    return (((iconset as *const c_char)
        .offset(((*(iconset as *const IconSetStub)).Map) as isize))
        as *mut c_void);
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 { coord }
    pub unsafe fn Get_Image_Data(&self) -> *const c_void { self.ImageData }
    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const c_char) {
        let mut i: i32 = 0;
        'loop_: while ((!((buf).is_null()))
            && (((*buf.offset((i) as isize)) as i32) != (('\0' as c_char) as i32)))
            && ((i) < ((::std::mem::size_of::<[c_char; 9]>() as i32) - (1)))
        {
            'for_body: {
                (*this).IniName[(i) as usize] = (*buf.offset((i) as isize));
            }
            i.postfix_inc();
        }
        (*this).IniName[(i) as usize] = ('\0' as c_char);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,

    pub Type: TemplateType,
    pub Theater: u8,
    pub Land: LandType,
    pub FullName: i32,
    pub Width: u8,
    pub Height: u8,
    pub AltLand: LandType,
    pub AltIcons: *const c_char,
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub TType: TemplateType,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Land: LandType,
    pub CellIndex: i32,
    pub RedrawCount: i32,
    pub RecalcCount: i32,
}
impl CellClass {
pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        return ((*this).CellIndex as i16);
    }
pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        if (unsafe {
            MapClass::In_View(
                &raw const (*Map_20_get_mut()),
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
            )
        }) && ((forced)
            || (!(unsafe {
                MapClass::Is_Cell_Flagged(
                    &raw const (*Map_20_get_mut()),
                    (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                )
            })))
        {
            (unsafe {
                MapClass::Flag_Cell(
                    &raw mut (*Map_20_get_mut()),
                    (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                )
            });
        }
    }
pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*this).RecalcCount.postfix_inc();
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            (*this).Land = LandType_LAND_WALL;
            return;
        }
        if (((*this).TType as i32) != (TemplateType_TEMPLATE_NONE as i32))
            && (((*this).TType as i32) != (TemplateType_TEMPLATE_CLEAR1 as i32))
        {
            (*this).Land = LandType_LAND_ROCK;
            return;
        }
        (*this).Land = LandType_LAND_CLEAR;
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut c_void,
    pub Strength: i16,
    pub ObjectPadding: [u8; 16],
}
impl ObjectClass {
pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (!(self.IsInLimbo != 0)) && (self.IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if (self.IsToDisplay != 0) {
                    return (false);
                }
                if (self.IsDown != 0) {
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_UP as i32)) {
                if (self.IsDown != 0) {
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_6(self.Coord) });
                        let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Up(
                            &raw mut (*Map_20_get_mut()),
                            _arg0,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (self.IsDown != 0) {
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_6(self.Coord) });
                        let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Down(
                            &raw mut (*Map_20_get_mut()),
                            _arg0,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!(self.IsDown != 0)) {
                self.IsDown = (true as u32);
                (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && (self.IsDown != 0) {
                (unsafe {
                    let _arg0: i16 = (unsafe { Coord_Cell_6(self.Coord) });
                    let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                    MapClass::Overlap_Up(
                        &raw mut (*Map_20_get_mut()),
                        _arg0,
                        _arg1,
                    )
                });
                self.IsDown = (false as u32);
                return (true);
            }
        }
        return (false);
    }
unsafe fn Limbo(&mut self) -> bool {
        if (*GameActive_17_get_mut())
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*Map_20_get_mut()),
                    _arg0,
                    _arg1,
                )
            });
            (unsafe { ObjectClass::Hidden((self as *mut ObjectClass)) });
            self.IsInLimbo = (true as u32);
            self.IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
unsafe fn Unlimbo(&mut self, coord: u32, _a1: DirType) -> bool {
        if ((*GameActive_17_get_mut())
            && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*ScenarioInit_18_get_mut()) != 0)
                || (((unsafe {
                    self.Can_Enter_Cell((unsafe { Coord_Cell_6(coord) }), FacingType_FACING_NONE)
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                self.IsInLimbo = (false as u32);
                self.IsToDisplay = (false as u32);
                self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });
                if (unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_DOWN) }) {
                    if (self.IsActive != 0) {
                        if (((unsafe { self.In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*Map_20_get_mut()),
                                    _arg0,
                                    _arg1,
                                )
                            });
                        }
                    }
                    return (true);
                }
            }
        }
        return (false);
    }
unsafe fn In_Which_Layer(&self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*dummy_21_get_mut());
    }
pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }
    pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*Map_20_get_mut()),
                    false,
                )
            });
        }
    }
pub unsafe fn Unselect_All_Players(this: *mut Self) {
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { TemplateClass::Mark(&mut *(this as *mut TemplateClass), MarkType_MARK_OVERLAP_UP) });
        }
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u16;
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { TemplateClass::Mark(&mut *(this as *mut TemplateClass), MarkType_MARK_OVERLAP_DOWN) });
        }
    }
pub unsafe fn Detach_All(this: *mut Self, mut _a0: bool) {
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { TemplateClass::Mark(&mut *(this as *mut TemplateClass), MarkType_MARK_OVERLAP_UP) });
        }
        (unsafe {
            MapClass::Detach(
                &raw mut (*Map_20_get_mut()),
                this,
            )
        });
    }
pub unsafe fn Hidden(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub FlagToRedraw: i32,
    pub SubmitCount: i32,
    pub RemoveCount: i32,
    pub Array: [CellClass; 16384],
    pub Flagged: [bool; 16384],
}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if (((cell as u32) & (61440_u32)) != 0) {
            return (false);
        }
        return (((((unsafe { Cell_X_1(cell) }) - ((*this).MapCellX)) as u32)
            < ((*this).MapCellWidth as u32))
            && ((((unsafe { Cell_Y_2(cell) }) - ((*this).MapCellY)) as u32)
                < ((*this).MapCellHeight as u32)));
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut cell: i32) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_7(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*this).Array[(unsafe { Coord_Cell_6(coord) }) as usize]);
    }
    pub unsafe fn In_View(this: *const Self, mut _a0: i16) -> bool {
        return (true);
    }
    pub unsafe fn Is_Cell_Flagged(this: *const Self, mut cell: i16) -> bool {
        return ((*this).Flagged[(cell) as usize]);
    }
    pub unsafe fn Flag_Cell(this: *mut Self, mut cell: i16) {
        (*this).Flagged[(cell) as usize] = true;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*this).FlagToRedraw.postfix_inc();
    }
    pub unsafe fn Remove(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).RemoveCount.postfix_inc();
    }
    pub unsafe fn Submit(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).SubmitCount.postfix_inc();
    }
    pub unsafe fn Overlap_Up(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
    pub unsafe fn Overlap_Down(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
    pub unsafe fn Detach(this: *mut Self, mut _a0: *mut ObjectClass) {}
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();

                __v
            }
        }
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_21_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_21_SyncCell<T> {}
unsafe impl<T> Send for dummy_21_SyncCell<T> {}

unsafe fn __static_init_dummy_21() -> dummy_21_SyncCell<ObjectTypeClass> {
    dummy_21_SyncCell(unsafe {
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
pub static dummy_21: std::sync::OnceLock<dummy_21_SyncCell<ObjectTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_21_get() -> &'static ObjectTypeClass {
    &dummy_21.get_or_init(|| unsafe { __static_init_dummy_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_21_get_mut() -> &'static mut ObjectTypeClass {
    let cell = dummy_21.get_or_init(|| unsafe { __static_init_dummy_21() });
    &mut (*(cell as *const dummy_21_SyncCell<ObjectTypeClass> as *mut dummy_21_SyncCell<ObjectTypeClass>)).0
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateHeapClass {
    pub ActiveCount: i32,
    pub Buffer: *mut c_void,
    pub Size: i32,
    pub TotalCount: i32,
    pub FreeFlag: [bool; 256],
}
impl TemplateHeapClass {
    pub unsafe fn Set_Heap(
        this: *mut Self,
        mut buffer: *mut c_void,
        mut count: i32,
        mut size: i32,
    ) {
        (*this).Buffer = buffer;
        (*this).Size = size;
        (*this).TotalCount = if ((count) > (256)) { 256 } else { count };
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        if (((*this).ActiveCount) < ((*this).TotalCount)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).TotalCount)) {
                    'for_body: {
                        if !((*this).FreeFlag[(index) as usize]) {
                            (*this).ActiveCount.postfix_inc();
                            (*this).FreeFlag[(index) as usize] = true;
                            let mut ptr: *mut c_void = ((((*this).Buffer
                                as *mut c_char)
                                .offset(((index) * ((*this).Size)) as isize))
                                as *mut c_void);
                            {
                                let mut byte_0 = ptr as *mut u8;
                                for offset in 0..((*this).Size as usize) {
                                    *byte_0.offset(offset as isize) = 0 as u8;
                                }
                                ptr
                            };
                            return (ptr);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 =
                (unsafe { TemplateHeapClass::ID((this).cast_const(), (pointer).cast_const()) });
            if (((index) >= (0)) && ((index) < ((*this).TotalCount)))
                && ((*this).FreeFlag[(index) as usize])
            {
                (*this).ActiveCount.postfix_dec();
                (*this).FreeFlag[(index) as usize] = false;
                return ((true) as i32);
            }
        }
        return ((false) as i32);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const c_char) as usize
                - ((*this).Buffer as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64)
                / ((*this).Size as i64)) as i32);
        }
        return (-1_i32);
    }
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
        return ((true) as i32);
    }
}
impl Default for TemplateHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateHeapClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TemplateClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub BaseSaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut c_void,
    pub Strength: i16,
    pub ObjectPadding: [u8; 16],

    pub Class: *const TemplateTypeClass,
    SaveLoadPadding: [u8; 8],
}
impl TemplateClass {
pub unsafe fn construct_1(this: *mut Self, mut type_: TemplateType, mut pos: i16) {
        (*this).Coord = 4294967295_u32;
        (*this).IsDown = 0;
        (*this).IsToDamage = 0;
        (*this).IsToDisplay = 0;
        (*this).IsInLimbo = 1;
        (*this).IsSelected = 0;
        (*this).IsSelectedMask = 0;
        (*this).IsAnimAttached = 0;
        (*this).Next = std::ptr::null_mut();
        (*this).Trigger = std::ptr::null_mut();
        (*this).Strength = 255;
        (&raw mut (*this).Class).write((unsafe { TemplateTypeClass::As_Reference(type_) }));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos as i32) != (-1_i32)) {
            (unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), (unsafe { Cell_Coord_7(pos) }), DirType_DIR_N) });
        }
    }
pub unsafe fn to_TemplateType(this: *const Self) -> TemplateType {
        return (*(*this).Class).Type;
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"TEMPLATE".as_ptr()).cast_mut();
    }
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut cell: i16 = 0_i16;
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        len = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_26(
                (unsafe { TemplateClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*ShapeBufferSize_19_get_mut()) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            let mut temp: TemplateType = 0_u8;
            cell = ((unsafe { cnc_atoi((tbuffer).cast_const()) }) as i16);
            (unsafe {
                let _retbuffer: *mut c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_26(
                    (unsafe { TemplateClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            temp = (unsafe {
                TemplateTypeClass::From_Name(
                    (unsafe { template_strtok_11(buf.as_mut_ptr(), c",\r\n".as_ptr()) })
                        .cast_const(),
                )
            });
            if ((temp as i32) != (TemplateType_TEMPLATE_NONE as i32)) {
                {
                    let mut __p: *mut TemplateClass = TemplateClass::operator_new(::std::mem::size_of::<TemplateClass>()) as *mut TemplateClass;
                    if !__p.is_null() {
                        TemplateClass::construct_1(__p, temp, cell);
                    }
                    __p
                };
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        let mut uname: [c_char; 10] = [(0 as c_char); 10];
        let mut buf: [c_char; 127] = [(0 as c_char); 127];
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((cnc_strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*ShapeBufferSize_19_get_mut()) as usize)
                    .wrapping_sub(cnc_strlen((buffer).cast_const()))) as i32);
            let _profile: *mut c_char = buffer;
            WWGetPrivateProfileString_26(
                (unsafe { TemplateClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                WWWritePrivateProfileString_28(
                    (unsafe { TemplateClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    buffer,
                )
            });
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((128) * (128))) {
                'for_body: {
                    let mut ptr: *mut CellClass = std::ptr::null_mut();
                    ptr = (&mut (*(unsafe {
                        MapClass::operator_index_5(
                            &raw mut (*Map_20_get_mut()),
                            index,
                        )
                    })) as *mut CellClass);
                    if (((*ptr).TType as i32) != (TemplateType_TEMPLATE_NONE as i32))
                        && (((*ptr).TIcon as i32) == (0))
                    {
                        (unsafe {
                            cnc_sprintf(
                                uname.as_mut_ptr(),
                                c"%03d".as_ptr(),
                                Box::new([(index).into()]),
                            )
                        });
                        (unsafe {
                            cnc_sprintf(
                                buf.as_mut_ptr(),
                                c"%s".as_ptr(),
                                Box::new([CrtArg::Str((*(unsafe { TemplateTypeClass::As_Reference((*ptr).TType) })).IniName.as_ptr())]),
                            )
                        });
                        (unsafe {
                            WWWritePrivateProfileString_28(
                                (unsafe { TemplateClass::INI_Name() }).cast_const(),
                                (uname.as_mut_ptr()).cast_const(),
                                (buf.as_mut_ptr()).cast_const(),
                                buffer,
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn As_Target(&self) -> u16 {
        return (unsafe {
            Build_Target_0(
                KindType_KIND_TEMPLATE,
                (unsafe {
                    TemplateHeapClass::ID(
                        &raw const (*Templates_22_get_mut()),
                        ((self as *const TemplateClass) as *const c_void),
                    )
                }),
            )
        });
    }
pub unsafe fn Init() {
        (unsafe {
            TemplateHeapClass::Free_All(
                &raw mut (*Templates_22_get_mut()),
            )
        });
    }

pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TemplateHeapClass::Allocate(
                &raw mut (*Templates_22_get_mut()),
            )
        });
        if !(ptr).is_null() {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut TemplateClass)) as *mut ObjectClass) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TemplateClass)).IsActive = (false as u32);
        }
        (unsafe {
            TemplateHeapClass::Free(
                &raw mut (*Templates_22_get_mut()),
                ((ptr as *mut TemplateClass) as *mut c_void),
            )
        });
    }
unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_TEMPLATE;
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (self.Class as *const ObjectTypeClass);
    }
unsafe fn Draw_It(&mut self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        let iset: *const c_void = (unsafe { (*self.Class).Get_Image_Data() });
        if (!(iset).is_null()) && (unsafe { ObjectClass::Mark(&mut *(self as *mut TemplateClass as *mut ObjectClass), mark) }) {
            let map: *mut c_void = (unsafe { Get_Icon_Set_Map_15(iset) });
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < ((*self.Class).Height as i32)) {
                    'for_body: {
                        {
                            let mut x: i32 = 0;
                            'loop__4: while ((x) < ((*self.Class).Width as i32)) {
                                'for_body_3: {
                                    let mut cell: i16 =
                                        (((((unsafe { Coord_Cell_6(self.Coord) }) as i32)
                                            + ((y) * (128)))
                                            + (x)) as i16);
                                    if (unsafe {
                                        MapClass::In_Radar(
                                            &raw const (*Map_20_get_mut()),
                                            cell,
                                        )
                                    }) {
                                        let cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_3(
                                                &raw mut (*Map_20_get_mut()),
                                                cell,
                                            )
                                        }))
                                            as *mut CellClass);
                                        let number: i32 =
                                            (((y) * ((*self.Class).Width as i32)) + (x));
                                        let mapptr: *mut c_char = (map as *mut c_char);
                                        let real: bool = (((*mapptr.offset((number) as isize))
                                            as i32)
                                            != (-1_i32));
                                        if real {
                                            if ((mark as i32) == (MarkType_MARK_UP as i32))
                                                && (!(*noup_24_get_mut()))
                                            {
                                                if (((*cellptr).TType as i32)
                                                    == ((*self.Class).Type as i32))
                                                    && (((*cellptr).TIcon as i32) == (number))
                                                {
                                                    (*cellptr).TType = TemplateType_TEMPLATE_NONE;
                                                    (*cellptr).TIcon = 0_u8;
                                                }
                                            }
                                            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                                                if (((unsafe {
                                                    TemplateClass::to_TemplateType(
                                                        &raw const (*(self as *mut TemplateClass)),
                                                    )
                                                })
                                                    as i32)
                                                    == (TemplateType_TEMPLATE_CLEAR1 as i32))
                                                {
                                                    (*cellptr).TType = TemplateType_TEMPLATE_NONE;
                                                    (*cellptr).TIcon = 0_u8;
                                                } else {
                                                    (*cellptr).TType = (*self.Class).Type;
                                                    (*cellptr).TIcon = (number as u8);
                                                }
                                            }
                                            (unsafe {
                                                CellClass::Redraw_Objects(
                                                    &raw mut (*cellptr),
                                                    false,
                                                )
                                            });
                                            (unsafe {
                                                CellClass::Recalc_Attributes(&raw mut (*cellptr))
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
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                (*noup_24_get_mut()) = true;
                (unsafe { CNC_Template_Delete_This_25((self as *mut TemplateClass)) });
                (*noup_24_get_mut()) = false;
            }
            return (true);
        }
        return (false);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct noup_24_SyncCell<T>(T);
impl<T> std::ops::Deref for noup_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for noup_24_SyncCell<T> {}
unsafe impl<T> Send for noup_24_SyncCell<T> {}

unsafe fn __static_init_noup_24() -> noup_24_SyncCell<bool> {
    noup_24_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static noup_24: std::sync::OnceLock<noup_24_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn noup_24_get() -> &'static bool {
    &noup_24.get_or_init(|| unsafe { __static_init_noup_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn noup_24_get_mut() -> &'static mut bool {
    let cell = noup_24.get_or_init(|| unsafe { __static_init_noup_24() });
    &mut (*(cell as *const noup_24_SyncCell<bool> as *mut noup_24_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_23_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_23_SyncCell<T> {}
unsafe impl<T> Send for VTable_23_SyncCell<T> {}

unsafe fn __static_init_VTable_23() -> VTable_23_SyncCell<*mut c_void> {
    VTable_23_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_23: std::sync::OnceLock<VTable_23_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_23_get() -> &'static *mut c_void {
    &VTable_23.get_or_init(|| unsafe { __static_init_VTable_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_23_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_23.get_or_init(|| unsafe { __static_init_VTable_23() });
    &mut (*(cell as *const VTable_23_SyncCell<*mut c_void> as *mut VTable_23_SyncCell<*mut c_void>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn stub_strupr_30(mut s: *mut c_char) -> *mut c_char {
    {
        let mut p: *mut c_char = s;
        'loop_: while (!(p).is_null()) && ((*p) != 0) {
            'for_body: {
                if (((*p) as i32) >= (('a' as c_char) as i32))
                    && (((*p) as i32) <= (('z' as c_char) as i32))
                {
                    (*p) = (((((*p) as i32) - (('a' as c_char) as i32))
                        + (('A' as c_char) as i32))
                        as c_char);
                }
            }
            p.postfix_inc();
        }
    }
    return (s);
}
pub unsafe fn stub_memicmp_31(
    mut a: *const c_char,
    mut b: *const c_char,
    mut n: i32,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                let mut ca: c_char = (*a.offset((i) as isize));
                let mut cb: c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as c_char) as i32))
                    && ((ca as i32) <= (('Z' as c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((cb as i32) >= (('A' as c_char) as i32))
                    && ((cb as i32) <= (('Z' as c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (((ca as u8) as i32) - ((cb as u8) as i32));
                }
                if ((ca as i32) == (('\0' as c_char) as i32)) {
                    return (0);
                }
            }
            i.postfix_inc();
        }
    }
    return (0);
}
pub unsafe fn stub_isspace_32(mut c: c_char) -> i32 {
    return ((((((((c as i32) == ((' ' as c_char) as i32))
        || ((c as i32) == (('\t' as c_char) as i32)))
        || ((c as i32) == (('\n' as c_char) as i32)))
        || ((c as i32) == (('\r' as c_char) as i32)))
        || ((c as i32) == (('\x0c' as c_char) as i32)))
        || ((c as i32) == (('\x0b' as c_char) as i32))) as i32);
}
pub unsafe fn stub_strtrim_33(mut s: *mut c_char) -> *mut c_char {
    if !(!(s).is_null()) {
        return (s);
    }
    let mut start: *mut c_char = s;
    'loop_: while ((*start) != 0) && ((unsafe { stub_isspace_32((*start)) }) != 0) {
        start.postfix_inc();
    }
    let mut end: *mut c_char = start;
    'loop_: while ((*end) != 0) {
        end.postfix_inc();
    }
    'loop_: while ((end) > (start))
        && ((unsafe { stub_isspace_32((*end.offset((-1_i32) as isize))) }) != 0)
    {
        end.postfix_dec();
    }
    let mut len: i32 =
        ((((end as usize - start as usize) / ::std::mem::size_of::<c_char>()) as i64) as i32);
    if ((start) != (s)) {
        {
            let mut __tmp_0 = { (s as *mut c_void) };
            let mut __tmp_1 = { (start as *const c_void) };
            let mut __tmp_2 = { (len as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
    }
    (*s.offset((len) as isize)) = ('\0' as c_char);
    return (s);
}
pub unsafe fn WWGetPrivateProfileString_26(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut retbuffer: *mut c_char,
    mut retlen: i32,
    mut profile: *mut c_char,
) -> *mut c_char {
    let mut workptr: *mut c_char = std::ptr::null_mut();
    let mut altworkptr: *mut c_char = std::ptr::null_mut();
    let mut sec: [c_char; 50] = [(0 as c_char); 50];
    let mut retval: *mut c_char = std::ptr::null_mut();
    let mut next: *mut c_char = std::ptr::null_mut();
    let mut c: c_char = (0 as c_char);
    let mut c2: c_char = (0 as c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { cnc_strncpy(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as c_char);
        orig_retbuf = retbuffer;
    }
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (retbuffer);
    }
    (unsafe {
        cnc_sprintf(
            sec.as_mut_ptr(),
            c"[%s]".as_ptr(),
            Box::new([CrtArg::Str(section)]),
        )
    });
    (unsafe { stub_strupr_30(sec.as_mut_ptr()) });
    len = ((cnc_strlen((sec.as_mut_ptr()).cast_const())) as i32);
    retval = profile;
    workptr = profile;
    'loop_: while true {
        workptr = (unsafe { cnc_strchr(workptr, (('[' as c_char) as i32)) });
        if !(!(workptr).is_null()) {
            return std::ptr::null_mut();
        }
        if ((workptr) == (profile)) {
            c = ('\n' as c_char);
        } else {
            c = (*(workptr.offset(-((1) as isize))));
        }
        if ((unsafe {
            stub_memicmp_31((workptr).cast_const(), (sec.as_mut_ptr()).cast_const(), len)
        }) == (0))
            && ((c as i32) == (('\n' as c_char) as i32))
        {
            workptr = (workptr).wrapping_add(len as usize);
            'loop__5: while ((unsafe { stub_isspace_32((*workptr)) }) != 0) {
                workptr.postfix_inc();
            }
            if ((((workptr as usize - profile as usize) / ::std::mem::size_of::<c_char>())
                as i64)
                > (4_i64))
            {
                if (((*(workptr.offset(-((1) as isize)))) as i32)
                    == (('\n' as c_char) as i32))
                    && (((*(workptr.offset(-((3) as isize)))) as i32)
                        == (('\n' as c_char) as i32))
                {
                    workptr = (workptr).wrapping_sub((2 as i32) as usize);
                }
            }
            next = (unsafe { cnc_strchr(workptr, (('[' as c_char) as i32)) });
            'loop__6: while true {
                if !(next).is_null() {
                    c = (*(next.offset(-((1) as isize))));
                    if ((c as i32) == (('\n' as c_char) as i32)) {
                        if (((*(next.offset(-((1) as isize)))) as i32)
                            == (('\n' as c_char) as i32))
                            && (((*(next.offset(-((3) as isize)))) as i32)
                                == (('\n' as c_char) as i32))
                        {
                            next = (next).wrapping_sub((2 as i32) as usize);
                        }
                        break;
                    }
                    next = (unsafe {
                        cnc_strchr(next.offset((1) as isize), (('[' as c_char) as i32))
                    });
                } else {
                    next = workptr
                        .offset((cnc_strlen((workptr).cast_const())) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((cnc_strlen(entry)) as i32);
                'loop__7: while true {
                    workptr = (unsafe { cnc_strchr(workptr, ((*entry) as i32)) });
                    if (!(!(workptr).is_null())) || ((workptr) >= (next)) {
                        return std::ptr::null_mut();
                    }
                    c = (*(workptr.offset(-((1) as isize))));
                    c2 = (*(workptr.offset((entrylen) as isize)));
                    if (((unsafe { stub_memicmp_31((workptr).cast_const(), entry, entrylen) })
                        == (0))
                        && ((c as i32) == (('\n' as c_char) as i32)))
                        && (((c2 as i32) == (('=' as c_char) as i32))
                            || ((unsafe { stub_isspace_32(c2) }) != 0))
                    {
                        retval = workptr;
                        workptr = (workptr).wrapping_add(entrylen as usize);
                        workptr = (unsafe { cnc_strchr(workptr, (('=' as c_char) as i32)) });
                        if !(workptr).is_null() {
                            altworkptr =
                                (unsafe { cnc_strchr(workptr, (('\r' as c_char) as i32)) });
                        }
                        if ((workptr).is_null()) || ((altworkptr) < (workptr)) {
                            return (retval);
                        }
                        workptr.postfix_inc();
                        'loop__8: while ((unsafe { stub_isspace_32((*workptr)) }) != 0) {
                            if ((workptr) >= (altworkptr)) {
                                return (retval);
                            }
                            workptr.postfix_inc();
                        }
                        len = ((((altworkptr as usize - workptr as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as i32);
                        if ((len) > ((retlen) - (1))) {
                            len = ((retlen) - (1));
                        }
                        if !(retbuffer).is_null() {
                            {
                                let mut __tmp_3 = { (retbuffer as *mut c_void) };
                                let mut __tmp_4 = { (workptr as *const c_void) };
                                let mut __tmp_5 = { (len as usize) };
                                if __tmp_5 != 0 {
                                    ::std::ptr::copy(__tmp_4, __tmp_3, __tmp_5)
                                }
                                __tmp_3
                            };
                            (*(retbuffer.offset((len) as isize))) = ('\0' as c_char);
                            (unsafe { stub_strtrim_33(retbuffer) });
                        }
                        return (retval);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop__9: while (!(workptr).is_null()) && ((workptr) < (next)) {
                        altworkptr =
                            (unsafe { cnc_strchr(workptr, (('=' as c_char) as i32)) });
                        if (!(altworkptr).is_null()) && ((altworkptr) < (next)) {
                            let mut length: i32 = ((((altworkptr as usize - workptr as usize)
                                / ::std::mem::size_of::<c_char>())
                                as i64) as i32);
                            if ((((((retbuffer as usize - orig_retbuf as usize)
                                / ::std::mem::size_of::<c_char>())
                                as i64)
                                + (length as i64))
                                + (3_i64))
                                < (retlen as i64))
                            {
                                {
                                    let mut __tmp_6 = { (retbuffer as *mut c_void) };
                                    let mut __tmp_7 = { (workptr as *const c_void) };
                                    let mut __tmp_8 = { (length as usize) };
                                    if __tmp_8 != 0 {
                                        ::std::ptr::copy(__tmp_7, __tmp_6, __tmp_8)
                                    }
                                    __tmp_6
                                };
                                (*(retbuffer.offset((length) as isize))) = ('\0' as c_char);
                                (unsafe { stub_strtrim_33(retbuffer) });
                                retbuffer = (retbuffer).wrapping_add(
                                    (cnc_strlen((retbuffer).cast_const())).wrapping_add(1_usize)
                                        as usize,
                                );
                            } else {
                                break;
                            }
                            workptr =
                                (unsafe { cnc_strchr(altworkptr, (('\n' as c_char) as i32)) });
                            if !(!(workptr).is_null()) {
                                break;
                            }
                            workptr.postfix_inc();
                        } else {
                            break;
                        }
                    }
                    (*retbuffer.postfix_inc()) = ('\0' as c_char);
                    (*retbuffer.postfix_inc()) = ('\0' as c_char);
                }
                break;
            }
        } else {
            workptr.postfix_inc();
        };
    }
    return (retval);
}
pub unsafe fn WWWritePrivateProfileString_28(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut string: *const c_char,
    mut profile: *mut c_char,
) -> bool {
    let mut buffer: [c_char; 250] = [(0 as c_char); 250];
    let mut offset: *mut c_char = std::ptr::null_mut();
    let mut next: *mut c_char = std::ptr::null_mut();
    let mut c: c_char = (0 as c_char);
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_26(
            section,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if (!(!(offset).is_null())) && (!(entry).is_null()) {
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"\r\n[%s]\r\n".as_ptr(),
                Box::new([CrtArg::Str(section)]),
            )
        });
        (unsafe { template_strcat_12(profile, (buffer.as_mut_ptr()).cast_const()) });
    }
    if (!(offset).is_null()) && (!(!(entry).is_null())) {
        next = (unsafe { cnc_strchr(offset, (('[' as c_char) as i32)) });
        'loop_: while true {
            if !(next).is_null() {
                c = (*(next.offset(-((1) as isize))));
                if ((c as i32) == (('\n' as c_char) as i32)) {
                    if (((*(next.offset(-((1) as isize)))) as i32)
                        == (('\n' as c_char) as i32))
                        && (((*(next.offset(-((3) as isize)))) as i32)
                            == (('\n' as c_char) as i32))
                    {
                        next = (next).wrapping_sub((2 as i32) as usize);
                    }
                    break;
                }
                next = (unsafe {
                    cnc_strchr(next.offset((1) as isize), (('[' as c_char) as i32))
                });
            } else {
                next = offset.offset((cnc_strlen((offset).cast_const())) as isize);
                break;
            };
        }
        (unsafe { cnc_strcpy(offset, (next).cast_const()) });
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_26(
            section,
            entry,
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if !(offset).is_null() {
        let mut eol: i32 = (unsafe { template_strcspn_13((offset).cast_const(), c"\n".as_ptr()) });
        if (eol != 0) {
            (unsafe {
                let ___dest: *mut c_char = offset;
                let ___src: *const c_char =
                    (offset.offset((eol) as isize).offset((1) as isize)).cast_const();
                cnc_strcpy(___dest, ___src)
            });
        }
    } else {
        offset = (unsafe {
            WWGetPrivateProfileString_26(
                section,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                0,
                profile,
            )
        });
    }
    if (!(entry).is_null()) && (!(string).is_null()) {
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([CrtArg::Str(entry), CrtArg::Str(string)]),
            )
        });
        {
            let mut __tmp_9 = {
                (offset.offset((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as isize)
                    as *mut c_void)
            };
            let mut __tmp_10 = { (offset as *const c_void) };
            let mut __tmp_11 = { (cnc_strlen((offset).cast_const())).wrapping_add(1_usize) };
            if __tmp_11 != 0 {
                ::std::ptr::copy(__tmp_10, __tmp_9, __tmp_11)
            }
            __tmp_9
        };
        {
            let mut __tmp_12 = { (offset as *mut c_void) };
            let mut __tmp_13 = { (buffer.as_mut_ptr() as *const c_void) };
            let mut __tmp_14 = { cnc_strlen((buffer.as_mut_ptr()).cast_const()) };
            if __tmp_14 != 0 {
                ::std::ptr::copy(__tmp_13, __tmp_12, __tmp_14)
            }
            __tmp_12
        };
    }
    return (true);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateIconSetData_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateIconSetData_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateIconSetData_14_SyncCell<T> {}
unsafe impl<T> Send for TemplateIconSetData_14_SyncCell<T> {}

unsafe fn __static_init_TemplateIconSetData_14() -> TemplateIconSetData_14_SyncCell<IconSetStub> {
    TemplateIconSetData_14_SyncCell(unsafe {
        IconSetStub {
            Map: 4,
            Bytes: [0_u8; 256],
        }

    })
}

/// The static, initialised exactly once.
pub static TemplateIconSetData_14: std::sync::OnceLock<TemplateIconSetData_14_SyncCell<IconSetStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateIconSetData_14_get() -> &'static IconSetStub {
    &TemplateIconSetData_14.get_or_init(|| unsafe { __static_init_TemplateIconSetData_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateIconSetData_14_get_mut() -> &'static mut IconSetStub {
    let cell = TemplateIconSetData_14.get_or_init(|| unsafe { __static_init_TemplateIconSetData_14() });
    &mut (*(cell as *const TemplateIconSetData_14_SyncCell<IconSetStub> as *mut TemplateIconSetData_14_SyncCell<IconSetStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTypeRecords_16_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTypeRecords_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTypeRecords_16_SyncCell<T> {}
unsafe impl<T> Send for TemplateTypeRecords_16_SyncCell<T> {}

unsafe fn __static_init_TemplateTypeRecords_16() -> TemplateTypeRecords_16_SyncCell<[TemplateTypeClass; 32]> {
    TemplateTypeRecords_16_SyncCell(unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TemplateTypeRecords_16: std::sync::OnceLock<TemplateTypeRecords_16_SyncCell<[TemplateTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypeRecords_16_get() -> &'static [TemplateTypeClass; 32] {
    &TemplateTypeRecords_16.get_or_init(|| unsafe { __static_init_TemplateTypeRecords_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypeRecords_16_get_mut() -> &'static mut [TemplateTypeClass; 32] {
    let cell = TemplateTypeRecords_16.get_or_init(|| unsafe { __static_init_TemplateTypeRecords_16() });
    &mut (*(cell as *const TemplateTypeRecords_16_SyncCell<[TemplateTypeClass; 32]> as *mut TemplateTypeRecords_16_SyncCell<[TemplateTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateStrtokState_9_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateStrtokState_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateStrtokState_9_SyncCell<T> {}
unsafe impl<T> Send for TemplateStrtokState_9_SyncCell<T> {}

unsafe fn __static_init_TemplateStrtokState_9() -> TemplateStrtokState_9_SyncCell<*mut c_char> {
    TemplateStrtokState_9_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static TemplateStrtokState_9: std::sync::OnceLock<TemplateStrtokState_9_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateStrtokState_9_get() -> &'static *mut c_char {
    &TemplateStrtokState_9.get_or_init(|| unsafe { __static_init_TemplateStrtokState_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateStrtokState_9_get_mut() -> &'static mut *mut c_char {
    let cell = TemplateStrtokState_9.get_or_init(|| unsafe { __static_init_TemplateStrtokState_9() });
    &mut (*(cell as *const TemplateStrtokState_9_SyncCell<*mut c_char> as *mut TemplateStrtokState_9_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTypesReady_37_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTypesReady_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTypesReady_37_SyncCell<T> {}
unsafe impl<T> Send for TemplateTypesReady_37_SyncCell<T> {}

unsafe fn __static_init_TemplateTypesReady_37() -> TemplateTypesReady_37_SyncCell<bool> {
    TemplateTypesReady_37_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static TemplateTypesReady_37: std::sync::OnceLock<TemplateTypesReady_37_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypesReady_37_get() -> &'static bool {
    &TemplateTypesReady_37.get_or_init(|| unsafe { __static_init_TemplateTypesReady_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypesReady_37_get_mut() -> &'static mut bool {
    let cell = TemplateTypesReady_37.get_or_init(|| unsafe { __static_init_TemplateTypesReady_37() });
    &mut (*(cell as *const TemplateTypesReady_37_SyncCell<bool> as *mut TemplateTypesReady_37_SyncCell<bool>)).0
}
pub unsafe fn Template_Type_Pool_Init_38() {
    if (*TemplateTypesReady_37_get_mut()) {
        return;
    }
    (*TemplateTypesReady_37_get_mut()) = true;
    let mut names: [*const c_char; 32] = [
        c"CLEAR1".as_ptr(),
        c"WATER".as_ptr(),
        c"WATER2".as_ptr(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
    ];
    let mut width: [i32; 32] = [
        1, 1, 1, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
        0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
        0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
    ];
    let mut height: [i32; 32] = [
        1, 1, 1, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
        0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
        0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
    ];
    let mut land: [LandType; 32] = [
        LandType_LAND_CLEAR,
        LandType_LAND_WATER,
        LandType_LAND_WATER,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                let t: *mut TemplateTypeClass =
                    &mut (*TemplateTypeRecords_16_get_mut())
                        [(i) as usize];
                (*t).Type = ((i) as TemplateType);
                (*t).Width = (width[(i) as usize] as u8);
                (*t).Height = (height[(i) as usize] as u8);
                (*t).Land = land[(i) as usize];
                (*t).ImageData = ((&raw mut (*TemplateIconSetData_14_get_mut()) as *mut IconSetStub) as *const c_void);
                if ((i) < (3)) {
                    (unsafe { ObjectTypeClass::Set_Name(&raw mut (*t) as *mut ObjectTypeClass, names[(i) as usize]) });
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn stub_streq_nocase_39(mut a: *const c_char, mut b: *const c_char) -> bool {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return ((a) == (b));
    }
    {
        let mut i: i32 = 0;
        'loop_: while true {
            'for_body: {
                let mut ca: c_char = (*a.offset((i) as isize));
                let mut cb: c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as c_char) as i32))
                    && ((ca as i32) <= (('Z' as c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((cb as i32) >= (('A' as c_char) as i32))
                    && ((cb as i32) <= (('Z' as c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (false);
                }
                if ((ca as i32) == (('\0' as c_char) as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
impl TemplateTypeClass {
    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 { coord }
    pub unsafe fn Get_Image_Data(&self) -> *const c_void { self.ImageData }
pub unsafe fn From_Name(mut name: *const c_char) -> TemplateType {
        (unsafe { Template_Type_Pool_Init_38() });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (32)) {
                'for_body: {
                    if (unsafe {
                        stub_streq_nocase_39(
                            ((*TemplateTypeRecords_16_get_mut())[(i) as usize]
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )
                    }) {
                        return ((i) as TemplateType);
                    }
                }
                i.postfix_inc();
            }
        }
        return (TemplateType_TEMPLATE_NONE);
    }
pub unsafe fn As_Reference(mut type_: TemplateType) -> *const TemplateTypeClass {
        (unsafe { Template_Type_Pool_Init_38() });
        let mut index: i32 = (type_ as i32);
        if ((index) < (0)) || ((index) >= (32)) {
            index = 0;
        }
        return &((*TemplateTypeRecords_16_get_mut())
            [(index) as usize]);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_17_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_17_SyncCell<T> {}
unsafe impl<T> Send for GameActive_17_SyncCell<T> {}

unsafe fn __static_init_GameActive_17() -> GameActive_17_SyncCell<bool> {
    GameActive_17_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameActive_17: std::sync::OnceLock<GameActive_17_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_17_get() -> &'static bool {
    &GameActive_17.get_or_init(|| unsafe { __static_init_GameActive_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_17_get_mut() -> &'static mut bool {
    let cell = GameActive_17.get_or_init(|| unsafe { __static_init_GameActive_17() });
    &mut (*(cell as *const GameActive_17_SyncCell<bool> as *mut GameActive_17_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_18_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_18_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_18_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_18() -> ScenarioInit_18_SyncCell<i32> {
    ScenarioInit_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_18: std::sync::OnceLock<ScenarioInit_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_18_get() -> &'static i32 {
    &ScenarioInit_18.get_or_init(|| unsafe { __static_init_ScenarioInit_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_18_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_18.get_or_init(|| unsafe { __static_init_ScenarioInit_18() });
    &mut (*(cell as *const ScenarioInit_18_SyncCell<i32> as *mut ScenarioInit_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShapeBufferSize_19_SyncCell<T>(T);
impl<T> std::ops::Deref for ShapeBufferSize_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShapeBufferSize_19_SyncCell<T> {}
unsafe impl<T> Send for ShapeBufferSize_19_SyncCell<T> {}

unsafe fn __static_init_ShapeBufferSize_19() -> ShapeBufferSize_19_SyncCell<i32> {
    ShapeBufferSize_19_SyncCell(unsafe {  65536
    })
}

/// The static, initialised exactly once.
pub static ShapeBufferSize_19: std::sync::OnceLock<ShapeBufferSize_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShapeBufferSize_19_get() -> &'static i32 {
    &ShapeBufferSize_19.get_or_init(|| unsafe { __static_init_ShapeBufferSize_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShapeBufferSize_19_get_mut() -> &'static mut i32 {
    let cell = ShapeBufferSize_19.get_or_init(|| unsafe { __static_init_ShapeBufferSize_19() });
    &mut (*(cell as *const ShapeBufferSize_19_SyncCell<i32> as *mut ShapeBufferSize_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Templates_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Templates_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Templates_22_SyncCell<T> {}
unsafe impl<T> Send for Templates_22_SyncCell<T> {}

unsafe fn __static_init_Templates_22() -> Templates_22_SyncCell<TemplateHeapClass> {
    Templates_22_SyncCell(unsafe {
        {
            let mut __v: TemplateHeapClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Templates_22: std::sync::OnceLock<Templates_22_SyncCell<TemplateHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Templates_22_get() -> &'static TemplateHeapClass {
    &Templates_22.get_or_init(|| unsafe { __static_init_Templates_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Templates_22_get_mut() -> &'static mut TemplateHeapClass {
    let cell = Templates_22.get_or_init(|| unsafe { __static_init_Templates_22() });
    &mut (*(cell as *const Templates_22_SyncCell<TemplateHeapClass> as *mut Templates_22_SyncCell<TemplateHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_20_SyncCell<T> {}
unsafe impl<T> Send for Map_20_SyncCell<T> {}

unsafe fn __static_init_Map_20() -> Map_20_SyncCell<MapClass> {
    Map_20_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_20: std::sync::OnceLock<Map_20_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_20_get() -> &'static MapClass {
    &Map_20.get_or_init(|| unsafe { __static_init_Map_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_20_get_mut() -> &'static mut MapClass {
    let cell = Map_20.get_or_init(|| unsafe { __static_init_Map_20() });
    &mut (*(cell as *const Map_20_SyncCell<MapClass> as *mut Map_20_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplatePool_40_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplatePool_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplatePool_40_SyncCell<T> {}
unsafe impl<T> Send for TemplatePool_40_SyncCell<T> {}

unsafe fn __static_init_TemplatePool_40() -> TemplatePool_40_SyncCell<[u8; 22528]> {
    TemplatePool_40_SyncCell(unsafe {  [0_u8; 22528]
    })
}

/// The static, initialised exactly once.
pub static TemplatePool_40: std::sync::OnceLock<TemplatePool_40_SyncCell<[u8; 22528]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplatePool_40_get() -> &'static [u8; 22528] {
    &TemplatePool_40.get_or_init(|| unsafe { __static_init_TemplatePool_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplatePool_40_get_mut() -> &'static mut [u8; 22528] {
    let cell = TemplatePool_40.get_or_init(|| unsafe { __static_init_TemplatePool_40() });
    &mut (*(cell as *const TemplatePool_40_SyncCell<[u8; 22528]> as *mut TemplatePool_40_SyncCell<[u8; 22528]>)).0
}
pub unsafe fn CNC_Template_Delete_This_25(mut object: *mut TemplateClass) {
    if !object.is_null() {
        if *GameActive_17_get_mut() {
            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));
        }
        TemplateClass::operator_delete((object as *mut c_void));
    }
}

pub unsafe fn CNC_TemplateCpp_Pool_Init_41() {
    (unsafe {
        TemplateHeapClass::Set_Heap(
            &raw mut (*Templates_22_get_mut()),
            ((*TemplatePool_40_get_mut()).as_mut_ptr()
                as *mut c_void),
            256,
            (::std::mem::size_of::<TemplateClass>() as i32),
        )
    });
}
pub unsafe fn CNC_TemplateCpp_Pool_Slot_42(mut index: i32) -> *mut c_void {
    if ((index) < (0)) || ((index) >= (256)) {
        return std::ptr::null_mut();
    }
    return (((*TemplatePool_40_get_mut())
        .as_mut_ptr()
        .offset(
            (((index as usize) as u64)
                .wrapping_mul((::std::mem::size_of::<TemplateClass>() as u64)))
                as isize,
        )) as *mut c_void);
}

pub unsafe fn __cpp2rust_init_globals() {
    *VTable_23_get();
    *TemplateIconSetData_14_get();
    *TemplateTypeRecords_16_get();
    *TemplateStrtokState_9_get();
    *TemplateTypesReady_37_get();
    *GameActive_17_get();
    *ScenarioInit_18_get();
    *ShapeBufferSize_19_get();
    *Templates_22_get();
    *Map_20_get();
    *TemplatePool_40_get();
}

pub unsafe fn template_map_mut() -> &'static mut MapClass { Map_20_get_mut() }
pub unsafe fn template_pool_mut() -> &'static mut TemplateHeapClass { Templates_22_get_mut() }
pub unsafe fn template_types_mut() -> &'static mut [TemplateTypeClass; 32] { TemplateTypeRecords_16_get_mut() }
pub unsafe fn template_game_active_mut() -> &'static mut bool { GameActive_17_get_mut() }
pub unsafe fn template_scenario_init_mut() -> &'static mut i32 { ScenarioInit_18_get_mut() }
pub unsafe fn template_shape_buffer_size_mut() -> &'static mut i32 { ShapeBufferSize_19_get_mut() }
pub unsafe fn template_strtok_state_mut() -> &'static mut *mut c_char { TemplateStrtokState_9_get_mut() }
pub unsafe fn template_types_ready_mut() -> &'static mut bool { TemplateTypesReady_37_get_mut() }

