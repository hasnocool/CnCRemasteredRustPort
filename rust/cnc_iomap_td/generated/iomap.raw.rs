extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type SmudgeType = i32;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 1;
pub type TemplateType = u32;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 128;
pub type OverlayType = i32;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimClass {
    pub Id: i32,
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub TargetValue: i32,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TargetValue).write(0);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub IsActive: bool,
    pub TargetValue: i32,
    pub Id: i32,
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).TargetValue).write(0);
        (&raw mut (*this).Id).write(0);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            FileClass {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
                Pos: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_0 {
    pub Composite: u8,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct CellClass {
    pub Smudge: SmudgeType,
    pub TType: TemplateType,
    pub Overlay: OverlayType,
    pub IsMapped: u32,
    pub IsVisible: u32,
    pub IsTrigger: u32,
    pub IsMappedByPlayerMask: u32,
    pub IsVisibleByPlayerMask: u32,
    pub Flag: anon_0,
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 3],
    pub CTFFlag: *mut AnimClass,
    pub FlagDestroyCount: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct VectorClass_CellClass_ {
    Data: *mut CellClass,
    Count_: i32,
    Capacity_: i32,
}
impl VectorClass_CellClass_ {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Capacity_).write(0);
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        return &mut (*(*this).Data.offset((index) as isize));
    }
    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        return &(*(*this).Data.offset((index) as isize));
    }
}
impl DefaultConstructibleUnsafe for VectorClass_CellClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Capacity_).write(0);
    }
}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = <VectorClass_CellClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct GScreenClass {}
impl GScreenClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for GScreenClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for GScreenClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GScreenClass = <GScreenClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct MapClass {
    pub Array: VectorClass_CellClass_,
}
impl MapClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        VectorClass_CellClass_::construct_1(&raw mut (*this).Array, x);
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, cell)
        }));
    }
    pub unsafe fn operator_index_4(this: *const Self, mut cell: i32) -> *const CellClass {
        return &(*(unsafe {
            VectorClass_CellClass_::operator_index_7(&raw const (*this).Array, cell)
        }));
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Array);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct DisplayClass {
    pub Theater: TheaterType,
    pub PendingObjectPtr: *mut ObjectClass,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
}
impl DisplayClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Theater).write((0 as libc::c_char));
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
    }
}
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theater).write(TheaterType_THEATER_NONE);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).CursorShapeSave[(i) as usize] = 0_i16;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = <DisplayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct RadarClass {}
impl RadarClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for RadarClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for RadarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadarClass = <RadarClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct PowerClass {}
impl PowerClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for PowerClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for PowerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass = <PowerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SidebarClass_StripClass {
    pub StubPad: i32,
}
impl DefaultConstructibleUnsafe for SidebarClass_StripClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StubPad).write(0);
    }
}
impl Default for SidebarClass_StripClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass_StripClass = <SidebarClass_StripClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct SidebarClass {
    pub Column: [SidebarClass_StripClass; 2],
}
impl SidebarClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass = <SidebarClass_StripClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl DefaultConstructibleUnsafe for SidebarClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass = <SidebarClass_StripClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for SidebarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass = <SidebarClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct TabClass {}
impl TabClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for TabClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for TabClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TabClass = <TabClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct HelpClass {}
impl HelpClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for HelpClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for HelpClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HelpClass = <HelpClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ScrollClass {}
impl ScrollClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for ScrollClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for ScrollClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScrollClass = <ScrollClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct MouseClass {}
impl MouseClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TerrainTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TemplateTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct UnitTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct InfantryTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BulletTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AnimTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SmudgeTypeClass {}
impl CellClass {
    pub unsafe fn Should_Save(this: *const Self) -> bool {
        return (((((((((((((((*this).Smudge as i32)
            != (SmudgeType_SMUDGE_NONE as i32))
            || (((*this).TType as i32) != (((255) as TemplateType) as i32)))
            || (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)))
            || ((*this).IsMapped != 0))
            || ((*this).IsVisible != 0))
            || ((*this).IsMappedByPlayerMask != 0))
            || ((*this).IsVisibleByPlayerMask != 0))
            || ((*this).IsTrigger != 0))
            || ((*this).Flag.Composite != 0))
            || (!((*this).OccupierPtr).is_null()))
            || (!((*this).Overlapper[(0) as usize]).is_null()))
            || (!((*this).Overlapper[(1) as usize]).is_null()))
            || (!((*this).Overlapper[(2) as usize]).is_null()));
    }
}
impl CellClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let mut rc: i32 = 0_i32;
        let mut trig: *mut TriggerClass = std::ptr::null_mut();
        rc = ((unsafe {
            Read_Object_4(
                (this as *mut ::libc::c_void),
                (::std::mem::size_of::<CellClass>() as i32),
                file,
                false,
            )
        }) as i32);
        if (rc != 0) {
            if ((*this).IsTrigger != 0) {
                if (((unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut trig as *mut *mut TriggerClass) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<*mut TriggerClass>() as i32);
                    FileClass::Read(&raw mut (*file), _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<*mut TriggerClass>()))
                {
                    return (false);
                }
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_1))
                    .offset((unsafe { CellClass::Cell_Number((this).cast_const()) }) as isize)) =
                    trig;
            }
        }
        return ((rc) != 0);
    }
}
impl CellClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut rc: i32 = 0_i32;
        let mut trig: *mut TriggerClass = std::ptr::null_mut();
        rc = ((unsafe {
            Write_Object_5(
                (this as *mut ::libc::c_void),
                (::std::mem::size_of::<CellClass>() as i32),
                file,
            )
        }) as i32);
        if (rc != 0) {
            if ((*this).IsTrigger != 0) {
                trig = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_1))
                    .offset((unsafe { CellClass::Cell_Number((this).cast_const()) }) as isize));
                if (((unsafe {
                    let _buffer: *const ::libc::c_void =
                        ((&mut trig as *mut *mut TriggerClass) as *const ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<*mut TriggerClass>() as i32);
                    FileClass::Write(&raw mut (*file), _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<*mut TriggerClass>()))
                {
                    return (false);
                }
            }
        }
        return ((rc) != 0);
    }
}
impl CellClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !(unsafe { CellClass::Cell_Occupier((this).cast_const()) }).is_null() {
            (*this).OccupierPtr = ((unsafe {
                ObjectClass::As_Target(&raw const (*((*this).OccupierPtr).cast_const()))
            }) as *mut ObjectClass);
        }
        if !((*this).Overlapper[(0) as usize]).is_null() {
            (*this).Overlapper[(0) as usize] = ((unsafe {
                ObjectClass::As_Target(
                    &raw const (*((*this).Overlapper[(0) as usize]).cast_const()),
                )
            }) as *mut ObjectClass);
        }
        if !((*this).Overlapper[(1) as usize]).is_null() {
            (*this).Overlapper[(1) as usize] = ((unsafe {
                ObjectClass::As_Target(
                    &raw const (*((*this).Overlapper[(1) as usize]).cast_const()),
                )
            }) as *mut ObjectClass);
        }
        if !((*this).Overlapper[(2) as usize]).is_null() {
            (*this).Overlapper[(2) as usize] = ((unsafe {
                ObjectClass::As_Target(
                    &raw const (*((*this).Overlapper[(2) as usize]).cast_const()),
                )
            }) as *mut ObjectClass);
        }
        if ((*this).IsTrigger != 0) {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_1))
                .offset((unsafe { CellClass::Cell_Number((this).cast_const()) }) as isize)) = ((unsafe {
                TriggerClass::As_Target(
                    &raw const (*(*(*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CellTriggers_1,
                    ))
                    .offset((unsafe { CellClass::Cell_Number((this).cast_const()) }) as isize))
                    .cast_const()),
                )
            })
                as *mut TriggerClass);
        }
        ();
    }
}
impl CellClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        let mut bad: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        if !((*this).OccupierPtr).is_null() {
            (*this).OccupierPtr = (unsafe { As_Object_6(((*this).OccupierPtr as i32), false) });
            ();
            let mut optr: *mut ObjectClass =
                (unsafe { CellClass::Cell_Occupier((this).cast_const()) });
            if (((*optr).IsActive as i32) == (false as i32)) {
                let mut cell0: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                        0,
                    )
                })) as *mut CellClass);
                let mut cell_number: i32 = ((((this as usize - cell0 as usize)
                    / ::std::mem::size_of::<CellClass>())
                    as i64) as i32);
                (unsafe {
                    sprintf_7(
                        bad.as_mut_ptr(),
                        c"Found bad cell occupier in cell %d".as_ptr(),
                        Box::new([(cell_number).into()]),
                    )
                });
                (unsafe { GlyphX_Debug_Print_8((bad.as_mut_ptr()).cast_const()) });
                (*this).OccupierPtr = std::ptr::null_mut();
            }
        }
        if !((*this).Overlapper[(0) as usize]).is_null() {
            (*this).Overlapper[(0) as usize] =
                (unsafe { As_Object_6(((*this).Overlapper[(0) as usize] as i32), false) });
            ();
        }
        if !((*this).Overlapper[(1) as usize]).is_null() {
            (*this).Overlapper[(1) as usize] =
                (unsafe { As_Object_6(((*this).Overlapper[(1) as usize] as i32), false) });
            ();
        }
        if !((*this).Overlapper[(2) as usize]).is_null() {
            (*this).Overlapper[(2) as usize] =
                (unsafe { As_Object_6(((*this).Overlapper[(2) as usize] as i32), false) });
            ();
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) <= (2)) {
                'for_body: {
                    if !((*this).Overlapper[(i) as usize]).is_null() {
                        let mut optr: *mut ObjectClass = (*this).Overlapper[(i) as usize];
                        if (((*optr).IsActive as i32) == (false as i32)) {
                            let mut cell0: *mut CellClass = (&mut (*(unsafe {
                                MapClass::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_2,
                                    )),
                                    0,
                                )
                            }))
                                as *mut CellClass);
                            let mut cell_number: i32 = ((((this as usize - cell0 as usize)
                                / ::std::mem::size_of::<CellClass>())
                                as i64)
                                as i32);
                            (unsafe {
                                sprintf_7(
                                    bad.as_mut_ptr(),
                                    c"Found bad cell overlapper in slot %d of cell %d".as_ptr(),
                                    Box::new([(i).into(), (cell_number).into()]),
                                )
                            });
                            (unsafe { GlyphX_Debug_Print_8((bad.as_mut_ptr()).cast_const()) });
                            (*this).Overlapper[(i) as usize] = std::ptr::null_mut();
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        if ((*this).IsTrigger != 0) {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_1))
                .offset((unsafe { CellClass::Cell_Number((this).cast_const()) }) as isize)) = (unsafe {
                As_Trigger_9(
                    ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_1))
                        .offset((unsafe { CellClass::Cell_Number((this).cast_const()) }) as isize))
                        as i32),
                    false,
                )
            });
            (&((*(*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_1))
                .offset((unsafe { CellClass::Cell_Number((this).cast_const()) }) as isize))
                as *mut ::libc::c_void));
        }
        (*this).CTFFlag = std::ptr::null_mut();
    }
}
impl MouseClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let mut count: u32 = 0_u32;
        let mut cell: i16 = 0_i16;
        let mut index: i32 = 0_i32;
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut (*this).Theater as *mut TheaterType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<TheaterType>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<TheaterType>()))
        {
            return (false);
        }
        if (((*this).Theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_3)) as i32))
        {
            (unsafe { Reset_Theater_Shapes_10() });
        }
        (unsafe {
            let _theater: TheaterType = (*this).Theater;
            DisplayClass::Init_Theater(this, _theater)
        });
        (unsafe { TerrainTypeClass::Init((*this).Theater) });
        (unsafe { TemplateTypeClass::Init((*this).Theater) });
        (unsafe { OverlayTypeClass::Init((*this).Theater) });
        (unsafe { UnitTypeClass::Init((*this).Theater) });
        (unsafe { InfantryTypeClass::Init((*this).Theater) });
        (unsafe { BuildingTypeClass::Init((*this).Theater) });
        (unsafe { BulletTypeClass::Init((*this).Theater) });
        (unsafe { AnimTypeClass::Init((*this).Theater) });
        (unsafe { AircraftTypeClass::Init((*this).Theater) });
        (unsafe { SmudgeTypeClass::Init((*this).Theater) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_3)) = (*this).Theater;
        (unsafe { MapClass::Free_Cells(this) });
        if !(unsafe {
            Read_Object_4(
                (this as *mut ::libc::c_void),
                (::std::mem::size_of::<MouseClass>() as i32),
                file,
                true,
            )
        }) {
            return (false);
        }
        (unsafe { MapClass::Alloc_Cells(this) });
        (unsafe { MapClass::Init_Cells(this) });
        if (((unsafe {
            let _buffer: *mut ::libc::c_void = ((&mut count as *mut u32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            return (false);
        }
        index = 0;
        'loop_: while ((index) < (count as i32)) {
            'for_body: {
                if (((unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut cell as *mut i16) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<i16>() as i32);
                    FileClass::Read(&raw mut (*file), _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<i16>()))
                {
                    return (false);
                }
                if !(unsafe {
                    CellClass::Load(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_3(&raw mut (*this), (cell as i32))
                        })),
                        file,
                    )
                }) {
                    return (false);
                }
            }
            index.postfix_inc();
        }
        return (true);
    }
}
impl MouseClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut count: u32 = 0_u32;
        let mut pos: i32 = 0_i32;
        if (((unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut (*this).Theater as *mut TheaterType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<TheaterType>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<TheaterType>()))
        {
            return (false);
        }
        if !(unsafe {
            Write_Object_5(
                (this as *mut ::libc::c_void),
                (::std::mem::size_of::<MouseClass>() as i32),
                file,
            )
        }) {
            return (false);
        }
        pos = (unsafe { FileClass::Seek(&raw mut (*file), 0, ::libc::SEEK_CUR) });
        if (((unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut count as *mut u32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            return (false);
        }
        count = 0_u32;
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((64) * (64))) {
                'for_body: {
                    if (unsafe {
                        CellClass::Should_Save(
                            &raw const (*(unsafe {
                                MapClass::operator_index_3(&raw mut (*this), (cell as i32))
                            })),
                        )
                    }) {
                        if (((unsafe {
                            let _buffer: *const ::libc::c_void =
                                ((&mut cell as *mut i16) as *const ::libc::c_void);
                            let _size: i32 = (::std::mem::size_of::<i16>() as i32);
                            FileClass::Write(&raw mut (*file), _buffer, _size)
                        }) as usize)
                            != (::std::mem::size_of::<i16>()))
                        {
                            return (false);
                        }
                        count.postfix_inc();
                        if !(unsafe {
                            CellClass::Save(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_3(&raw mut (*this), (cell as i32))
                                })),
                                file,
                            )
                        }) {
                            return (false);
                        }
                    }
                }
                cell.postfix_inc();
            }
        }
        (unsafe { FileClass::Seek(&raw mut (*file), pos, ::libc::SEEK_SET) });
        if (((unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut count as *mut u32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            return (false);
        }
        (unsafe { FileClass::Seek(&raw mut (*file), 0, ::libc::SEEK_END) });
        return (true);
    }
}
impl MouseClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { ScrollClass::Code_Pointers(this) });
    }
}
impl MouseClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { ScrollClass::Decode_Pointers(this) });
    }
}
impl ScrollClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { HelpClass::Code_Pointers(this) });
    }
}
impl ScrollClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { HelpClass::Decode_Pointers(this) });
    }
}
impl HelpClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { TabClass::Code_Pointers(this) });
    }
}
impl HelpClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { TabClass::Decode_Pointers(this) });
    }
}
impl TabClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { SidebarClass::Code_Pointers(this) });
    }
}
impl TabClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { SidebarClass::Decode_Pointers(this) });
    }
}
impl PowerClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { RadarClass::Code_Pointers(this) });
    }
}
impl PowerClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { RadarClass::Decode_Pointers(this) });
    }
}
impl SidebarClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (unsafe {
                        SidebarClass_StripClass::Code_Pointers(
                            &raw mut (*this).Column[(i) as usize],
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        (unsafe { PowerClass::Code_Pointers(this) });
    }
}
impl SidebarClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (unsafe {
                        SidebarClass_StripClass::Decode_Pointers(
                            &raw mut (*this).Column[(i) as usize],
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        (unsafe { PowerClass::Decode_Pointers(this) });
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl SidebarClass_StripClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl RadarClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { DisplayClass::Code_Pointers(this) });
    }
}
impl RadarClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { DisplayClass::Decode_Pointers(this) });
    }
}
impl DisplayClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).PendingObjectPtr).is_null() {
            (*this).PendingObjectPtr = ((unsafe {
                ObjectClass::As_Target(&raw const (*((*this).PendingObjectPtr).cast_const()))
            }) as *mut ObjectClass);
        }
        {
            let mut __tmp_0 = { ((*this).CursorShapeSave.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i16; 256]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        if (!((*this).CursorSize).is_null())
            && (((*this).CursorSize) != (((*this).CursorShapeSave.as_mut_ptr()).cast_const()))
        {
            let mut save_buffer_element_size: i32 = (((::std::mem::size_of::<[i16; 256]>()
                as usize)
                .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                as i32);
            let mut index: i32 = 0;
            'loop_: while ((index) < ((save_buffer_element_size) - (2)))
                && (((*(*this).CursorSize.offset((index) as isize)) as i32) != (32767))
            {
                (*this).CursorShapeSave[(index) as usize] =
                    (*(*this).CursorSize.offset((index) as isize));
                index.postfix_inc();
            }
            (*this).CursorShapeSave[(index) as usize] = 32767_i16;
        }
        (unsafe { MapClass::Code_Pointers(this) });
    }
}
impl DisplayClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).PendingObjectPtr).is_null() {
            (*this).PendingObjectPtr =
                (unsafe { As_Object_6(((*this).PendingObjectPtr as i32), false) });
            ();
        }
        if !((*this).CursorSize).is_null() {
            (*this).CursorSize = ((*this).CursorShapeSave.as_mut_ptr()).cast_const();
        }
        (unsafe { MapClass::Decode_Pointers(this) });
    }
}
impl MapClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        let mut cell: i16 = 0_i16;
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((64) * (64))) {
            'for_body: {
                (unsafe {
                    CellClass::Flag_Destroy(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_3(&raw mut (*this), (cell as i32))
                        })),
                    )
                });
            }
            cell.postfix_inc();
        }
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((64) * (64))) {
            'for_body: {
                (unsafe {
                    CellClass::Code_Pointers(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_3(&raw mut (*this), (cell as i32))
                        })),
                    )
                });
            }
            cell.postfix_inc();
        }
        (unsafe { GScreenClass::Code_Pointers(this) });
    }
}
impl MapClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        let mut cell: i16 = 0_i16;
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((64) * (64))) {
            'for_body: {
                (unsafe {
                    CellClass::Decode_Pointers(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_3(&raw mut (*this), (cell as i32))
                        })),
                    )
                });
            }
            cell.postfix_inc();
        }
        (unsafe { GScreenClass::Decode_Pointers(this) });
    }
}
impl GScreenClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl GScreenClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CellClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("FileClass::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
