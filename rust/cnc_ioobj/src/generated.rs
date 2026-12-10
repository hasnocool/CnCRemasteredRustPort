use std::ffi::{c_void};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Straw {
    pub Data: *const u8,
    pub Len: i32,
    pub Pos: i32,
}
impl Straw {
pub unsafe fn construct_1(this: *mut Self, mut data: *const u8, mut len: i32) {
        (&raw mut (*this).Data).write(data);
        (&raw mut (*this).Len).write(len);
        (&raw mut (*this).Pos).write(0);
    }
pub unsafe fn Get(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> i32 {
        if ((((*this).Pos) + (len)) > ((*this).Len)) {
            return 0;
        }
        {
            let mut __tmp_0 =
                { ((*this).Data.offset(((*this).Pos) as isize) as *const c_void) };
            let mut __tmp_1 = { (len as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_0, buf, __tmp_1)
            }
            buf
        };
        (*this).Pos += len;
        return len;
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {
    pub Data: *mut u8,
    pub Cap: i32,
    pub Len: i32,
}
impl Pipe {
pub unsafe fn construct_1(this: *mut Self, mut data: *mut u8, mut cap: i32) {
        (&raw mut (*this).Data).write(data);
        (&raw mut (*this).Cap).write(cap);
        (&raw mut (*this).Len).write(0);
    }
pub unsafe fn Put(this: *mut Self, mut buf: *const c_void, mut len: i32) -> i32 {
        if ((((*this).Len) + (len)) > ((*this).Cap)) {
            return 0;
        }
        {
            let mut __tmp_2 =
                { ((*this).Data.offset(((*this).Len) as isize) as *mut c_void) };
            let mut __tmp_3 = { (len as usize) };
            if __tmp_3 != 0 {
                ::std::ptr::copy_nonoverlapping(buf, __tmp_2, __tmp_3)
            }
            __tmp_2
        };
        (*this).Len += len;
        return len;
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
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
#[derive(Copy, Clone)]
pub struct MissionClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
}
impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RadioClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Radio: *mut RadioClass,
}
impl Default for RadioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadioClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CargoClass {
    pub CargoHold: *mut FootClass,
}
impl Default for CargoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CargoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FootClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Payback: *mut TechnoClass,
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamClass {
    pub Member: *mut FootClass,
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub Id: i32,
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamMemberClass {
    pub Class: *mut TechnoTypeClass,
    pub Quantity: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub ClassCount: i32,
    pub Members: [TeamMemberClass; 5],
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TActionClass {
    pub CodeCalls: i32,
    pub DecodeCalls: i32,
}
impl Default for TActionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TActionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub Action1: TActionClass,
    pub Action2: TActionClass,
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: i32,
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub ActLike: i32,
    pub RemapColor: i32,
    pub Credits: i32,
    pub InitCalls: i32,
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FactoryClass {
    pub Object: *mut TechnoClass,
    pub House: *mut HouseClass,
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TimerStub {
    pub StopCalls: i32,
    pub StartCalls: i32,
}
impl Default for TimerStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreClass {
    pub RealTime: TimerStub,
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub ItemCount: i32,
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegObjects_0_SyncCell<T>(T);
impl<T> std::ops::Deref for RegObjects_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegObjects_0_SyncCell<T> {}
unsafe impl<T> Send for RegObjects_0_SyncCell<T> {}

unsafe fn __static_init_RegObjects_0() -> RegObjects_0_SyncCell<[*mut ObjectClass; 128]> {
    RegObjects_0_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegObjects_0: std::sync::OnceLock<RegObjects_0_SyncCell<[*mut ObjectClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegObjects_0_get() -> &'static [*mut ObjectClass; 128] {
    &RegObjects_0.get_or_init(|| unsafe { __static_init_RegObjects_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegObjects_0_get_mut() -> &'static mut [*mut ObjectClass; 128] {
    let cell = RegObjects_0.get_or_init(|| unsafe { __static_init_RegObjects_0() });
    &mut (*(cell as *const RegObjects_0_SyncCell<[*mut ObjectClass; 128]> as *mut RegObjects_0_SyncCell<[*mut ObjectClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegTechnos_1_SyncCell<T>(T);
impl<T> std::ops::Deref for RegTechnos_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegTechnos_1_SyncCell<T> {}
unsafe impl<T> Send for RegTechnos_1_SyncCell<T> {}

unsafe fn __static_init_RegTechnos_1() -> RegTechnos_1_SyncCell<[*mut TechnoClass; 128]> {
    RegTechnos_1_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegTechnos_1: std::sync::OnceLock<RegTechnos_1_SyncCell<[*mut TechnoClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegTechnos_1_get() -> &'static [*mut TechnoClass; 128] {
    &RegTechnos_1.get_or_init(|| unsafe { __static_init_RegTechnos_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegTechnos_1_get_mut() -> &'static mut [*mut TechnoClass; 128] {
    let cell = RegTechnos_1.get_or_init(|| unsafe { __static_init_RegTechnos_1() });
    &mut (*(cell as *const RegTechnos_1_SyncCell<[*mut TechnoClass; 128]> as *mut RegTechnos_1_SyncCell<[*mut TechnoClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegTypes_2_SyncCell<T>(T);
impl<T> std::ops::Deref for RegTypes_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegTypes_2_SyncCell<T> {}
unsafe impl<T> Send for RegTypes_2_SyncCell<T> {}

unsafe fn __static_init_RegTypes_2() -> RegTypes_2_SyncCell<[*mut TechnoTypeClass; 128]> {
    RegTypes_2_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegTypes_2: std::sync::OnceLock<RegTypes_2_SyncCell<[*mut TechnoTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegTypes_2_get() -> &'static [*mut TechnoTypeClass; 128] {
    &RegTypes_2.get_or_init(|| unsafe { __static_init_RegTypes_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegTypes_2_get_mut() -> &'static mut [*mut TechnoTypeClass; 128] {
    let cell = RegTypes_2.get_or_init(|| unsafe { __static_init_RegTypes_2() });
    &mut (*(cell as *const RegTypes_2_SyncCell<[*mut TechnoTypeClass; 128]> as *mut RegTypes_2_SyncCell<[*mut TechnoTypeClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegHouses_3_SyncCell<T>(T);
impl<T> std::ops::Deref for RegHouses_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegHouses_3_SyncCell<T> {}
unsafe impl<T> Send for RegHouses_3_SyncCell<T> {}

unsafe fn __static_init_RegHouses_3() -> RegHouses_3_SyncCell<[*mut HouseClass; 16]> {
    RegHouses_3_SyncCell(unsafe {  [std::ptr::null_mut(); 16] 
    })
}

/// The static, initialised exactly once.
pub static RegHouses_3: std::sync::OnceLock<RegHouses_3_SyncCell<[*mut HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegHouses_3_get() -> &'static [*mut HouseClass; 16] {
    &RegHouses_3.get_or_init(|| unsafe { __static_init_RegHouses_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegHouses_3_get_mut() -> &'static mut [*mut HouseClass; 16] {
    let cell = RegHouses_3.get_or_init(|| unsafe { __static_init_RegHouses_3() });
    &mut (*(cell as *const RegHouses_3_SyncCell<[*mut HouseClass; 16]> as *mut RegHouses_3_SyncCell<[*mut HouseClass; 16]>)).0
}

impl ObjectClass {
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next =
                ((unsafe { ObjectClass::As_Target(&raw const (*((*this).Next).cast_const())) })
                    as *mut ObjectClass);
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next = (unsafe { As_Object_5(((*this).Next as i32), false) });
            assert!(!(((*this).Next).is_null()));
        }
    }
}
impl TechnoTypeClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TActionClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        (*this).CodeCalls.postfix_inc();
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (*this).DecodeCalls.postfix_inc();
    }
}

impl HouseClass {
pub unsafe fn Init_Data(this: *mut Self, mut color: i32, mut house: i32, mut credits: i32) {
        (*this).RemapColor = color;
        (*this).ActLike = house;
        (*this).Credits = credits;
        (*this).InitCalls.postfix_inc();
    }
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        return (*RegHouses_3_get_mut())
            [((house) & (15)) as usize];
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe {
            let _color: i32 = (*this).RemapColor;
            let _house: i32 = (*this).ActLike;
            let _credits: i32 = (*this).Credits;
            HouseClass::Init_Data(this, _color, _house, _credits)
        });
    }
}

impl TimerStub {
pub unsafe fn Stop(this: *mut Self) {
        (*this).StopCalls.postfix_inc();
    }
pub unsafe fn Start(this: *mut Self) {
        (*this).StartCalls.postfix_inc();
    }
}

impl LayerClass {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(index) as usize];
    }
pub unsafe fn operator_index_4(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
pub unsafe fn Add(this: *mut Self, mut ptr: *mut ObjectClass) {
        if (((*this).ItemCount) < (64)) {
            (*this).Items[((*this).ItemCount.postfix_inc()) as usize] = ptr;
        }
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        let mut count: i32 = 0_i32;
        if (((unsafe {
            let _buf: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _buf, _len)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        (unsafe { LayerClass::Clear(this) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
                    if (((unsafe {
                        Straw::Get(
                            &raw mut (*file),
                            ((&mut ptr as *mut *mut ObjectClass) as *mut c_void),
                            (::std::mem::size_of::<*mut ObjectClass>() as i32),
                        )
                    }) as usize)
                        != (::std::mem::size_of::<*mut ObjectClass>()))
                    {
                        return (false);
                    }
                    (unsafe { LayerClass::Add(this, ptr) });
                }
                index.postfix_inc();
            }
        }
        return (true);
    }
pub unsafe fn Save(this: *const Self, file: *mut Pipe) -> bool {
        let mut count: i32 = (unsafe { LayerClass::Count(this) });
        (unsafe {
            let _buf: *const c_void = ((&mut count as *mut i32) as *const c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _buf, _len)
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    let mut ptr: *mut ObjectClass =
                        (unsafe { LayerClass::operator_index_4(&raw const (*this), index) });
                    (unsafe {
                        Pipe::Put(
                            &raw mut (*file),
                            ((&mut ptr as *mut *mut ObjectClass) as *const c_void),
                            (::std::mem::size_of::<*mut ObjectClass>() as i32),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
        return (true);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { LayerClass::Count((this).cast_const()) })) {
                'for_body: {
                    let mut obj: *mut ObjectClass =
                        (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) }));
                    assert!(!((obj).is_null()));
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) })) =
                        ((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                            as *mut ObjectClass);
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { LayerClass::Count((this).cast_const()) })) {
                'for_body: {
                    let mut target: i32 =
                        ((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) }))
                            as i32);
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) })) =
                        (unsafe { As_Object_5(target, false) });
                    assert!(
                        !((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index,) }))
                            .is_null())
                    );
                }
                index.postfix_inc();
            }
        }
    }
}

pub unsafe fn As_Techno_4(mut target: i32, mut _a1: bool) -> *mut TechnoClass {
    return (*RegTechnos_1_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Object_5(mut target: i32, mut _a1: bool) -> *mut ObjectClass {
    return (*RegObjects_0_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_TechnoType_6(mut target: i32) -> *mut TechnoTypeClass {
    return (*RegTypes_2_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn CNC_IOObj_RegisterObject_7(mut ptr: *mut ObjectClass) {
    if !(ptr).is_null() {
        (*RegObjects_0_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTechno_8(mut ptr: *mut TechnoClass) {
    if !(ptr).is_null() {
        (*RegObjects_0_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr as *mut ObjectClass;
        (*RegTechnos_1_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterFoot_9(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (unsafe { CNC_IOObj_RegisterTechno_8(ptr as *mut TechnoClass) });
    }
}
pub unsafe fn CNC_IOObj_RegisterTechnoType_10(mut ptr: *mut TechnoTypeClass) {
    if !(ptr).is_null() {
        (*RegTypes_2_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterHouse_11(mut index: i32, mut ptr: *mut HouseClass) {
    (*RegHouses_3_get_mut())[((index) & (15)) as usize] = ptr;
}
pub unsafe fn CNC_IOObj_HouseIndex_12(mut ptr: *mut HouseClass) -> i32 {
    if !(!(ptr).is_null()) {
        return -1_i32;
    }
    let mut v: usize = (ptr as usize);
    if ((v) < (16_usize)) {
        return (v as i32);
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                if (((*RegHouses_3_get_mut())[(i) as usize])
                    == (ptr))
                {
                    return i;
                }
            }
            i.postfix_inc();
        }
    }
    return -2_i32;
}
impl TeamTypeClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (*this).Members[(i) as usize].Class = ((unsafe {
                        TechnoTypeClass::As_Target(
                            &raw const (*((*this).Members[(i) as usize].Class).cast_const()),
                        )
                    })
                        as *mut TechnoTypeClass);
                    assert!(!(((*this).Members[(i) as usize].Class).is_null()));
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (*this).Members[(i) as usize].Class =
                        (unsafe { As_TechnoType_6(((*this).Members[(i) as usize].Class as i32)) });
                    assert!(!(((*this).Members[(i) as usize].Class).is_null()));
                }
                i.postfix_inc();
            }
        }
    }
}

impl TeamClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Member).is_null() {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member) as *const ObjectClass) })
                as *mut FootClass);
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Member).is_null() {
            (*this).Member =
                ((unsafe { As_Techno_4(((*this).Member as i32), false) }) as *mut FootClass);
            assert!(!(((*this).Member).is_null()));
        }
    }
}

impl TriggerTypeClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { TActionClass::Code_Pointers(&raw mut (*this).Action1) });
        (unsafe { TActionClass::Code_Pointers(&raw mut (*this).Action2) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { TActionClass::Decode_Pointers(&raw mut (*this).Action1) });
        (unsafe { TActionClass::Decode_Pointers(&raw mut (*this).Action2) });
    }
}

impl BulletClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Payback).is_null() {
            (*this).Payback = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Payback) as *const ObjectClass) })
                as *mut TechnoClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Payback).is_null() {
            (*this).Payback = (unsafe { As_Techno_4(((*this).Payback as i32), false) });
            assert!(!(((*this).Payback).is_null()));
        }
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
    }
}

impl FactoryClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Object) as *const ObjectClass) })
                as *mut TechnoClass);
        }
        ((*this).House) = ((*(*(*this).House).Class).House as *mut HouseClass);
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = (unsafe { As_Techno_4(((*this).Object as i32), false) });
            assert!(!(((*this).Object).is_null()));
        }
        let mut house_ptr_val: u32 = (*((&mut (*this).House as *mut *mut HouseClass) as *mut u32));
        ((*this).House) = (unsafe { HouseClass::As_Pointer((house_ptr_val as i32)) });
        assert!(!(((*this).House).is_null()));
    }
}

impl ScoreClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { TimerStub::Stop(&raw mut (*this).RealTime) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { TimerStub::Start(&raw mut (*this).RealTime) });
    }
}

impl FootClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        if (!(((*this).Member).is_null())) && ((*(*this).Member).IsActive) {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member) as *const ObjectClass) })
                as *mut FootClass);
        } else {
            (*this).Member = std::ptr::null_mut();
        }
        (unsafe { TechnoClass::Code_Pointers(this as *mut TechnoClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if (((*this).Member as i32) != (0)) {
            (*this).Member =
                ((unsafe { As_Techno_4(((*this).Member as i32), false) }) as *mut FootClass);
            assert!(!(((*this).Member).is_null()));
        }
        (unsafe { TechnoClass::Decode_Pointers(this as *mut TechnoClass) });
    }
}

impl RadioClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Radio).is_null() {
            (*this).Radio = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Radio) as *const ObjectClass) })
                as *mut RadioClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Radio).is_null() {
            (*this).Radio = (unsafe { As_Techno_4(((*this).Radio as i32), false) } as *mut RadioClass);
            assert!(!(((*this).Radio).is_null()));
        }
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
    }
}

impl TechnoClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { CargoClass::Code_Pointers((this as *mut u8).add(24) as *mut CargoClass) });
        (unsafe { RadioClass::Code_Pointers(this as *mut RadioClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { CargoClass::Decode_Pointers((this as *mut u8).add(24) as *mut CargoClass) });
        (unsafe { RadioClass::Decode_Pointers(this as *mut RadioClass) });
    }
}

impl CargoClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).CargoHold).is_null() {
            (*this).CargoHold =
                ((unsafe { ObjectClass::As_Target(&raw const (*(*this).CargoHold) as *const ObjectClass) })
                    as *mut FootClass);
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).CargoHold).is_null() {
            (*this).CargoHold =
                ((unsafe { As_Techno_4(((*this).CargoHold as i32), false) }) as *mut FootClass);
            assert!(!(((*this).CargoHold).is_null()));
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *RegObjects_0_get();
    *RegTechnos_1_get();
    *RegTypes_2_get();
    *RegHouses_3_get();
}
