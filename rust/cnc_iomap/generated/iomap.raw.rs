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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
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
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            Pipe {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            Straw {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
                Pos: 0_i32,
            }
        }
    }
}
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct CellClass {
    pub ID: i16,
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 6],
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
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub SaveLoadPadding: [u8; 1024],
}
impl MapClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).TotalValue).write(0_i32);
        VectorClass_CellClass_::construct_1(&raw mut (*this).Array, x);
        (&raw mut (*this).XSize).write(0_i32);
        (&raw mut (*this).YSize).write(0_i32);
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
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
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TotalValue).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Array);
        (&raw mut (*this).XSize).write(0);
        (&raw mut (*this).YSize).write(0);
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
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
    pub PendingObjectPtr: *mut ObjectClass,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
}
impl DisplayClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
    }
}
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theater).write(TheaterType_THEATER_NONE);
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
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
pub struct VesselTypeClass {}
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
        return (({
            let sa = core::slice::from_raw_parts(
                ((&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _identity_cell_3))
                    as *const CellClass) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<CellClass>(),
            );
            let sb = core::slice::from_raw_parts(
                (this as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<CellClass>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) != (0));
    }
}
static mut _identity_cell_3: std::cell::LazyCell<CellClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: CellClass = <CellClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl CellClass {
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        (unsafe {
            let _dest: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<CellClass>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        });
        return (true);
    }
}
impl CellClass {
    pub unsafe fn Save(this: *const Self, file: *mut Pipe) -> bool {
        (unsafe {
            let _source: *const ::libc::c_void = (this as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<CellClass>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        return (true);
    }
}
impl CellClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((unsafe { CellClass::Cell_Occupier((this).cast_const()) }).is_null()) {
            (*this).OccupierPtr = ((unsafe {
                ObjectClass::As_Target(&raw const (*((*this).OccupierPtr).cast_const()))
            }) as *mut ObjectClass);
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[*mut ObjectClass; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
            {
                'for_body: {
                    if (!(((*this).Overlapper[(index) as usize]).is_null()))
                        && ((*(*this).Overlapper[(index) as usize]).IsActive)
                    {
                        (*this).Overlapper[(index) as usize] = ((unsafe {
                            ObjectClass::As_Target(
                                &raw const (*((*this).Overlapper[(index) as usize]).cast_const()),
                            )
                        })
                            as *mut ObjectClass);
                    } else {
                        (*this).Overlapper[(index) as usize] = std::ptr::null_mut();
                    }
                }
                index.postfix_inc();
            }
        }
        ();
    }
}
impl CellClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !(((*this).OccupierPtr).is_null()) {
            (*this).OccupierPtr = (unsafe { As_Object_4(((*this).OccupierPtr as i32), false) });
            ();
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[*mut ObjectClass; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
            {
                'for_body: {
                    if !(((*this).Overlapper[(index) as usize]).is_null()) {
                        (*this).Overlapper[(index) as usize] = (unsafe {
                            As_Object_4(((*this).Overlapper[(index) as usize] as i32), false)
                        });
                        ();
                    }
                }
                index.postfix_inc();
            }
        }
        (*this).CTFFlag = std::ptr::null_mut();
    }
}
impl MouseClass {
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        let mut theater: TheaterType = (0 as libc::c_char);
        if (((unsafe {
            let _dest: *mut ::libc::c_void =
                ((&mut theater as *mut TheaterType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<TheaterType>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        }) as usize)
            != (::std::mem::size_of::<TheaterType>()))
        {
            return (false);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_2)) = TheaterType_THEATER_NONE;
        (unsafe { Reset_Theater_Shapes_5() });
        (unsafe { DisplayClass::Init_Theater(this, theater) });
        (unsafe {
            TerrainTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater)
        });
        (unsafe {
            TemplateTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater,
            )
        });
        (unsafe {
            OverlayTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater)
        });
        (unsafe {
            UnitTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater)
        });
        (unsafe {
            InfantryTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater,
            )
        });
        (unsafe {
            BuildingTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater,
            )
        });
        (unsafe {
            BulletTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater)
        });
        (unsafe {
            AnimTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater)
        });
        (unsafe {
            AircraftTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater,
            )
        });
        (unsafe {
            VesselTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater)
        });
        (unsafe {
            SmudgeTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater)
        });
        (unsafe { MapClass::Free_Cells(this) });
        (unsafe {
            let _dest: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<MouseClass>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        });
        {
            let __p: *mut MouseClass = Box::leak(Box::new(<MouseClass>::zero_init()));
            {
                let mut __tmp_0: NoInitClass = <NoInitClass>::default();
                MouseClass::construct_1(__p, &mut __tmp_0)
            };
            __p
        };
        (unsafe { MapClass::Alloc_Cells(this) });
        (unsafe { MapClass::Init_Cells(this) });
        let mut count: i32 = 0_i32;
        if (((unsafe {
            let _dest: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    let mut cell: i16 = 0_i16;
                    if (((unsafe {
                        let _dest: *mut ::libc::c_void =
                            ((&mut cell as *mut i16) as *mut ::libc::c_void);
                        let _size: i32 = (::std::mem::size_of::<i16>() as i32);
                        Straw::Get(&raw mut (*file), _dest, _size)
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
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_2)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater;
        return (true);
    }
}
impl MouseClass {
    pub unsafe fn Save(this: *const Self, file: *mut Pipe) -> bool {
        let mut theater: TheaterType =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_1)).Theater;
        (unsafe {
            let _source: *const ::libc::c_void =
                ((&mut theater as *mut TheaterType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<TheaterType>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        (unsafe {
            let _source: *const ::libc::c_void = (this as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<MouseClass>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        let mut count: i32 = 0;
        let mut cellptr: *const CellClass =
            (&(*(unsafe { MapClass::operator_index_4(&raw const (*this), (0_i16 as i32)) }))
                as *const CellClass);
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    if (unsafe { CellClass::Should_Save(&raw const (*cellptr)) }) {
                        count.postfix_inc();
                    }
                    cellptr.postfix_inc();
                }
                cell.postfix_inc();
            }
        }
        (unsafe {
            let _source: *const ::libc::c_void =
                ((&mut count as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        cellptr = (&(*(unsafe { MapClass::operator_index_4(&raw const (*this), (0_i16 as i32)) }))
            as *const CellClass);
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    if (unsafe { CellClass::Should_Save(&raw const (*cellptr)) }) {
                        (unsafe {
                            let _source: *const ::libc::c_void =
                                ((&mut cell as *mut i16) as *const ::libc::c_void);
                            let _size: i32 = (::std::mem::size_of::<i16>() as i32);
                            Pipe::Put(&raw mut (*file), _source, _size)
                        });
                        (unsafe { CellClass::Save(&raw const (*cellptr), file) });
                        count.postfix_dec();
                    }
                    cellptr.postfix_inc();
                }
                cell.postfix_inc();
            }
        }
        if ((count) != (0)) {
            return (false);
        }
        return (true);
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
            let mut __tmp_1 = { ((*this).CursorShapeSave.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i16; 256]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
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
                (unsafe { As_Object_4(((*this).PendingObjectPtr as i32), false) });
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
        'loop_: while ((cell as i32) < ((128) * (128))) {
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
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_3(&raw mut (*this), (0_i16 as i32)) }))
                as *mut CellClass);
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((128) * (128))) {
            'for_body: {
                (unsafe { CellClass::Code_Pointers(&raw mut (*cellptr)) });
                cellptr.postfix_inc();
            }
            cell.postfix_inc();
        }
    }
}
impl MapClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_3(&raw mut (*this), (0_i16 as i32)) }))
                as *mut CellClass);
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    (unsafe { CellClass::Decode_Pointers(&raw mut (*cellptr)) });
                    cellptr.postfix_inc();
                }
                cell.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CellClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("Pipe::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("Straw::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
