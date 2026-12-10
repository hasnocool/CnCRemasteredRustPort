use std::ffi::{c_char, c_void};
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub Id: i32,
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
pub struct ObjectClass {
    pub IsActive: bool,
    pub TargetValue: i64,
    pub Id: i32,
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {
    pub ID: i16,
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 6],
    pub CTFFlag: *mut AnimClass,
    pub FlagDestroyCount: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VectorClass_CellClass_ {
    pub Data: *mut CellClass,
    pub Count_: i32,
    pub Capacity_: i32,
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
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GScreenClass {}
impl GScreenClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl Default for GScreenClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GScreenClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i64,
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
        (&raw mut (*this).TotalValue).write(0_i64);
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
pub unsafe fn Code_Pointers(this: *mut Self) {
        let mut cell: i16 = 0_i16;
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((128) * (128))) {
            'for_body: {
                (unsafe {
                    CellClass::Flag_Destroy(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_3((&raw mut (*this) as *mut MapClass), (cell as i32))
                        })),
                    )
                });
            }
            cell.postfix_inc();
        }
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_3((&raw mut (*this) as *mut MapClass), (0_i16 as i32)) }))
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
pub unsafe fn Decode_Pointers(this: *mut Self) {
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_3((&raw mut (*this) as *mut MapClass), (0_i16 as i32)) }))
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i64,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub SaveLoadPadding: [u8; 1024],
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
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).PendingObjectPtr).is_null() {
            (*this).PendingObjectPtr = ((unsafe {
                ObjectClass::As_Target(&raw const (*((*this).PendingObjectPtr).cast_const()))
            }) as *mut ObjectClass);
        }
        {
            let mut __tmp_1 = { ((*this).CursorShapeSave.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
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
        (unsafe { MapClass::Code_Pointers(this as *mut MapClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).PendingObjectPtr).is_null() {
            (*this).PendingObjectPtr =
                (unsafe { As_Object(((*this).PendingObjectPtr as i64), false) });
            ();
        }
        if !((*this).CursorSize).is_null() {
            (*this).CursorSize = ((*this).CursorShapeSave.as_mut_ptr()).cast_const();
        }
        (unsafe { MapClass::Decode_Pointers(this as *mut MapClass) });
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i64,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub SaveLoadPadding: [u8; 1024],
    pub PendingObjectPtr: *mut ObjectClass,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
}
impl MouseClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        let mut theater: TheaterType = (0 as c_char);
        if (((unsafe {
            let _dest: *mut c_void =
                ((&mut theater as *mut TheaterType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<TheaterType>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        }) as usize)
            != (::std::mem::size_of::<TheaterType>()))
        {
            return (false);
        }
        (*LastTheater_get_mut()) = TheaterType_THEATER_NONE;
        (unsafe { Reset_Theater_Shapes() });
        (unsafe { DisplayClass::Init_Theater(this as *mut DisplayClass, theater) });
        (unsafe {
            TerrainTypeClass::Init((*Scen_get_mut()).Theater)
        });
        (unsafe {
            TemplateTypeClass::Init(
                (*Scen_get_mut()).Theater,
            )
        });
        (unsafe {
            OverlayTypeClass::Init((*Scen_get_mut()).Theater)
        });
        (unsafe {
            UnitTypeClass::Init((*Scen_get_mut()).Theater)
        });
        (unsafe {
            InfantryTypeClass::Init(
                (*Scen_get_mut()).Theater,
            )
        });
        (unsafe {
            BuildingTypeClass::Init(
                (*Scen_get_mut()).Theater,
            )
        });
        (unsafe {
            BulletTypeClass::Init((*Scen_get_mut()).Theater)
        });
        (unsafe {
            AnimTypeClass::Init((*Scen_get_mut()).Theater)
        });
        (unsafe {
            AircraftTypeClass::Init(
                (*Scen_get_mut()).Theater,
            )
        });
        (unsafe {
            VesselTypeClass::Init((*Scen_get_mut()).Theater)
        });
        (unsafe {
            SmudgeTypeClass::Init((*Scen_get_mut()).Theater)
        });
        (unsafe { MapClass::Free_Cells(this as *mut MapClass) });
        (unsafe {
            let _dest: *mut c_void = (this as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<MouseClass>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        });
        VectorClass_CellClass_::construct_1(
            &raw mut (*(this as *mut MapClass)).Array, std::ptr::null());
        (unsafe { MapClass::Alloc_Cells(this as *mut MapClass) });
        (unsafe { MapClass::Init_Cells(this as *mut MapClass) });
        let mut count: i32 = 0_i32;
        if (((unsafe {
            let _dest: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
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
                        let _dest: *mut c_void =
                            ((&mut cell as *mut i16) as *mut c_void);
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
                                MapClass::operator_index_3((&raw mut (*this) as *mut MapClass), (cell as i32))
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
        (*LastTheater_get_mut()) =
            (*Scen_get_mut()).Theater;
        return (true);
    }
pub unsafe fn Save(this: *const Self, file: *mut Pipe) -> bool {
        let mut theater: TheaterType =
            (*Scen_get_mut()).Theater;
        (unsafe {
            let _source: *const c_void =
                ((&mut theater as *mut TheaterType) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<TheaterType>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        (unsafe {
            let _source: *const c_void = (this as *const c_void);
            let _size: i32 = (::std::mem::size_of::<MouseClass>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        let mut count: i32 = 0;
        let mut cellptr: *const CellClass =
            (&(*(unsafe { MapClass::operator_index_4((&raw const (*this) as *const MapClass), (0_i16 as i32)) }))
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
            let _source: *const c_void =
                ((&mut count as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        cellptr = (&(*(unsafe { MapClass::operator_index_4((&raw const (*this) as *const MapClass), (0_i16 as i32)) }))
            as *const CellClass);
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    if (unsafe { CellClass::Should_Save(&raw const (*cellptr)) }) {
                        (unsafe {
                            let _source: *const c_void =
                                ((&mut cell as *mut i16) as *const c_void);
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
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {}
impl CellClass {
pub unsafe fn Should_Save(this: *const Self) -> bool {
        return (({
            let mut sa = core::slice::from_raw_parts(
                ((&raw const (*_identity_cell_3_get_mut())
                    as *const CellClass) as *const c_void) as *const u8,
                ::std::mem::size_of::<CellClass>(),
            );
            let mut sb = core::slice::from_raw_parts(
                (this as *const c_void) as *const u8,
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
pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        (unsafe {
            let _dest: *mut c_void = (this as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<CellClass>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        });
        return (true);
    }
pub unsafe fn Save(this: *const Self, file: *mut Pipe) -> bool {
        (unsafe {
            let _source: *const c_void = (this as *const c_void);
            let _size: i32 = (::std::mem::size_of::<CellClass>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        return (true);
    }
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
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !(((*this).OccupierPtr).is_null()) {
            (*this).OccupierPtr = (unsafe { As_Object(((*this).OccupierPtr as i64), false) });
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
                            As_Object(((*this).Overlapper[(index) as usize] as i64), false)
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _identity_cell_3_SyncCell<T>(T);
impl<T> std::ops::Deref for _identity_cell_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _identity_cell_3_SyncCell<T> {}
unsafe impl<T> Send for _identity_cell_3_SyncCell<T> {}

unsafe fn __static_init__identity_cell_3() -> _identity_cell_3_SyncCell<CellClass> {
    _identity_cell_3_SyncCell(unsafe { 
    {
        let mut __v: CellClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _identity_cell_3: std::sync::OnceLock<_identity_cell_3_SyncCell<CellClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _identity_cell_3_get() -> &'static CellClass {
    &_identity_cell_3.get_or_init(|| unsafe { __static_init__identity_cell_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _identity_cell_3_get_mut() -> &'static mut CellClass {
    let cell = _identity_cell_3.get_or_init(|| unsafe { __static_init__identity_cell_3() });
    &mut (*(cell as *const _identity_cell_3_SyncCell<CellClass> as *mut _identity_cell_3_SyncCell<CellClass>)).0
}

pub unsafe fn __cpp2rust_init_globals() {}

// Stable globals (patch_iomap_output).
pub static mut Scen: ScenarioClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Scen_get_mut() -> &'static mut ScenarioClass { &mut *&raw mut Scen }
pub static mut LastTheater: TheaterType = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn LastTheater_get_mut() -> &'static mut TheaterType { &mut *&raw mut LastTheater }
