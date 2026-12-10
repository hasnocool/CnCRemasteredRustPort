use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileClass {
    pub Data: *mut u8,
    pub Cap: i32,
    pub Len: i32,
    pub Pos: i32,
}
impl FileClass {
pub unsafe fn construct_1(this: *mut Self, mut data: *mut u8, mut cap: i32) {
        (&raw mut (*this).Data).write(data);
        (&raw mut (*this).Cap).write(cap);
        (&raw mut (*this).Len).write(0);
        (&raw mut (*this).Pos).write(0);
    }
pub unsafe fn Read(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> i32 {
        if (!(!((*this).Data).is_null())) || ((len) <= (0)) {
            return (0);
        }
        let mut avail: i32 = (((*this).Cap) - ((*this).Pos));
        let mut n: i32 = if ((len) < (avail)) { len } else { avail };
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_0 =
                    { ((*this).Data.offset(((*this).Pos) as isize) as *const c_void) };
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buf, __tmp_1)
                }
                buf
            };
        }
        (*this).Pos += n;
        if (((*this).Pos) > ((*this).Len)) {
            (*this).Len = (*this).Pos;
        }
        return (n);
    }
pub unsafe fn Write(this: *mut Self, mut buf: *const c_void, mut len: i32) -> i32 {
        if (!(!((*this).Data).is_null())) || ((len) <= (0)) {
            return (0);
        }
        let mut avail: i32 = (((*this).Cap) - ((*this).Pos));
        let mut n: i32 = if ((len) < (avail)) { len } else { avail };
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_2 =
                    { ((*this).Data.offset(((*this).Pos) as isize) as *mut c_void) };
                let mut __tmp_3 = { (n as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(buf, __tmp_2, __tmp_3)
                }
                __tmp_2
            };
        }
        (*this).Pos += n;
        if (((*this).Pos) > ((*this).Len)) {
            (*this).Len = (*this).Pos;
        }
        return (n);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StageClass {}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FlasherClass {}
impl Default for FlasherClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlasherClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DoorClass {}
impl Default for DoorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DoorClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FlyClass {}
impl Default for FlyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlyClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FuseClass {}
impl Default for FuseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FuseClass = std::mem::zeroed();
                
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
    pub Trigger: *mut TriggerClass,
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
    pub Trigger: *mut TriggerClass,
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
    pub Trigger: *mut TriggerClass,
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
pub struct TechnoClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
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
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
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
pub struct DriveClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
    pub Class: *mut UnitTypeClass,
}
impl Default for DriveClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DriveClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TurretClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
    pub Class: *mut UnitTypeClass,
}
impl Default for TurretClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TurretClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TarComClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
    pub Class: *mut UnitTypeClass,
}
impl Default for TarComClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TarComClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
    pub Class: *mut UnitTypeClass,
    pub TiberiumUnloadRefinery: *mut BuildingClass,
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
pub struct InfantryClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
    pub Class: *mut InfantryTypeClass,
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
pub struct AircraftClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
    pub Class: *mut AircraftTypeClass,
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
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub House: *mut HouseClass,
    pub Class: *mut BuildingTypeClass,
    pub Factory: *mut FactoryClass,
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
pub struct BulletClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Class: *mut BulletTypeClass,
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
pub struct AnimClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Class: *mut AnimTypeClass,
    pub Object: *mut ObjectClass,
    pub VirtualAnim: *mut AnimClass,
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
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Class: *mut OverlayTypeClass,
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
#[derive(Copy, Clone)]
pub struct SmudgeClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Class: *mut SmudgeTypeClass,
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Class: *mut TemplateTypeClass,
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Class: *mut TerrainTypeClass,
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = std::mem::zeroed();
                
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
pub struct FactoryListClass {
    pub Pool: [*mut FactoryClass; 64],
}
impl Default for FactoryListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamClass {
    pub Id: i32,
    pub Class: *mut TeamTypeClass,
    pub House: *mut HouseClass,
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
    pub Type: i32,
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
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub Id: i32,
    pub ClassCount: i32,
    pub Class: [*mut TechnoTypeClass; 5],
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
pub struct TriggerClass {
    pub Id: i32,
    pub Team: *mut TeamTypeClass,
    pub House: i32,
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerListStub {
    pub Items: [*mut TriggerClass; 64],
    pub Count: i32,
}
impl Default for TriggerListStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerListStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    pub Id: i32,
    pub Type: i32,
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
#[derive(Copy, Clone)]
pub struct TerrainTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();
                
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
struct RegObjects_2_SyncCell<T>(T);
impl<T> std::ops::Deref for RegObjects_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegObjects_2_SyncCell<T> {}
unsafe impl<T> Send for RegObjects_2_SyncCell<T> {}

unsafe fn __static_init_RegObjects_2() -> RegObjects_2_SyncCell<[*mut ObjectClass; 128]> {
    RegObjects_2_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegObjects_2: std::sync::OnceLock<RegObjects_2_SyncCell<[*mut ObjectClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegObjects_2_get() -> &'static [*mut ObjectClass; 128] {
    &RegObjects_2.get_or_init(|| unsafe { __static_init_RegObjects_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegObjects_2_get_mut() -> &'static mut [*mut ObjectClass; 128] {
    let cell = RegObjects_2.get_or_init(|| unsafe { __static_init_RegObjects_2() });
    &mut (*(cell as *const RegObjects_2_SyncCell<[*mut ObjectClass; 128]> as *mut RegObjects_2_SyncCell<[*mut ObjectClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegTechnos_3_SyncCell<T>(T);
impl<T> std::ops::Deref for RegTechnos_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegTechnos_3_SyncCell<T> {}
unsafe impl<T> Send for RegTechnos_3_SyncCell<T> {}

unsafe fn __static_init_RegTechnos_3() -> RegTechnos_3_SyncCell<[*mut TechnoClass; 128]> {
    RegTechnos_3_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegTechnos_3: std::sync::OnceLock<RegTechnos_3_SyncCell<[*mut TechnoClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegTechnos_3_get() -> &'static [*mut TechnoClass; 128] {
    &RegTechnos_3.get_or_init(|| unsafe { __static_init_RegTechnos_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegTechnos_3_get_mut() -> &'static mut [*mut TechnoClass; 128] {
    let cell = RegTechnos_3.get_or_init(|| unsafe { __static_init_RegTechnos_3() });
    &mut (*(cell as *const RegTechnos_3_SyncCell<[*mut TechnoClass; 128]> as *mut RegTechnos_3_SyncCell<[*mut TechnoClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegInfantry_4_SyncCell<T>(T);
impl<T> std::ops::Deref for RegInfantry_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegInfantry_4_SyncCell<T> {}
unsafe impl<T> Send for RegInfantry_4_SyncCell<T> {}

unsafe fn __static_init_RegInfantry_4() -> RegInfantry_4_SyncCell<[*mut FootClass; 128]> {
    RegInfantry_4_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegInfantry_4: std::sync::OnceLock<RegInfantry_4_SyncCell<[*mut FootClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegInfantry_4_get() -> &'static [*mut FootClass; 128] {
    &RegInfantry_4.get_or_init(|| unsafe { __static_init_RegInfantry_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegInfantry_4_get_mut() -> &'static mut [*mut FootClass; 128] {
    let cell = RegInfantry_4.get_or_init(|| unsafe { __static_init_RegInfantry_4() });
    &mut (*(cell as *const RegInfantry_4_SyncCell<[*mut FootClass; 128]> as *mut RegInfantry_4_SyncCell<[*mut FootClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegUnits_5_SyncCell<T>(T);
impl<T> std::ops::Deref for RegUnits_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegUnits_5_SyncCell<T> {}
unsafe impl<T> Send for RegUnits_5_SyncCell<T> {}

unsafe fn __static_init_RegUnits_5() -> RegUnits_5_SyncCell<[*mut FootClass; 128]> {
    RegUnits_5_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegUnits_5: std::sync::OnceLock<RegUnits_5_SyncCell<[*mut FootClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegUnits_5_get() -> &'static [*mut FootClass; 128] {
    &RegUnits_5.get_or_init(|| unsafe { __static_init_RegUnits_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegUnits_5_get_mut() -> &'static mut [*mut FootClass; 128] {
    let cell = RegUnits_5.get_or_init(|| unsafe { __static_init_RegUnits_5() });
    &mut (*(cell as *const RegUnits_5_SyncCell<[*mut FootClass; 128]> as *mut RegUnits_5_SyncCell<[*mut FootClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegAircraft_6_SyncCell<T>(T);
impl<T> std::ops::Deref for RegAircraft_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegAircraft_6_SyncCell<T> {}
unsafe impl<T> Send for RegAircraft_6_SyncCell<T> {}

unsafe fn __static_init_RegAircraft_6() -> RegAircraft_6_SyncCell<[*mut FootClass; 128]> {
    RegAircraft_6_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegAircraft_6: std::sync::OnceLock<RegAircraft_6_SyncCell<[*mut FootClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegAircraft_6_get() -> &'static [*mut FootClass; 128] {
    &RegAircraft_6.get_or_init(|| unsafe { __static_init_RegAircraft_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegAircraft_6_get_mut() -> &'static mut [*mut FootClass; 128] {
    let cell = RegAircraft_6.get_or_init(|| unsafe { __static_init_RegAircraft_6() });
    &mut (*(cell as *const RegAircraft_6_SyncCell<[*mut FootClass; 128]> as *mut RegAircraft_6_SyncCell<[*mut FootClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegBuildings_7_SyncCell<T>(T);
impl<T> std::ops::Deref for RegBuildings_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegBuildings_7_SyncCell<T> {}
unsafe impl<T> Send for RegBuildings_7_SyncCell<T> {}

unsafe fn __static_init_RegBuildings_7() -> RegBuildings_7_SyncCell<[*mut BuildingClass; 128]> {
    RegBuildings_7_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegBuildings_7: std::sync::OnceLock<RegBuildings_7_SyncCell<[*mut BuildingClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegBuildings_7_get() -> &'static [*mut BuildingClass; 128] {
    &RegBuildings_7.get_or_init(|| unsafe { __static_init_RegBuildings_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegBuildings_7_get_mut() -> &'static mut [*mut BuildingClass; 128] {
    let cell = RegBuildings_7.get_or_init(|| unsafe { __static_init_RegBuildings_7() });
    &mut (*(cell as *const RegBuildings_7_SyncCell<[*mut BuildingClass; 128]> as *mut RegBuildings_7_SyncCell<[*mut BuildingClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegAnims_8_SyncCell<T>(T);
impl<T> std::ops::Deref for RegAnims_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegAnims_8_SyncCell<T> {}
unsafe impl<T> Send for RegAnims_8_SyncCell<T> {}

unsafe fn __static_init_RegAnims_8() -> RegAnims_8_SyncCell<[*mut AnimClass; 128]> {
    RegAnims_8_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegAnims_8: std::sync::OnceLock<RegAnims_8_SyncCell<[*mut AnimClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegAnims_8_get() -> &'static [*mut AnimClass; 128] {
    &RegAnims_8.get_or_init(|| unsafe { __static_init_RegAnims_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegAnims_8_get_mut() -> &'static mut [*mut AnimClass; 128] {
    let cell = RegAnims_8.get_or_init(|| unsafe { __static_init_RegAnims_8() });
    &mut (*(cell as *const RegAnims_8_SyncCell<[*mut AnimClass; 128]> as *mut RegAnims_8_SyncCell<[*mut AnimClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegTeams_9_SyncCell<T>(T);
impl<T> std::ops::Deref for RegTeams_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegTeams_9_SyncCell<T> {}
unsafe impl<T> Send for RegTeams_9_SyncCell<T> {}

unsafe fn __static_init_RegTeams_9() -> RegTeams_9_SyncCell<[*mut TeamClass; 128]> {
    RegTeams_9_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegTeams_9: std::sync::OnceLock<RegTeams_9_SyncCell<[*mut TeamClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegTeams_9_get() -> &'static [*mut TeamClass; 128] {
    &RegTeams_9.get_or_init(|| unsafe { __static_init_RegTeams_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegTeams_9_get_mut() -> &'static mut [*mut TeamClass; 128] {
    let cell = RegTeams_9.get_or_init(|| unsafe { __static_init_RegTeams_9() });
    &mut (*(cell as *const RegTeams_9_SyncCell<[*mut TeamClass; 128]> as *mut RegTeams_9_SyncCell<[*mut TeamClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegTeamTypes_10_SyncCell<T>(T);
impl<T> std::ops::Deref for RegTeamTypes_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegTeamTypes_10_SyncCell<T> {}
unsafe impl<T> Send for RegTeamTypes_10_SyncCell<T> {}

unsafe fn __static_init_RegTeamTypes_10() -> RegTeamTypes_10_SyncCell<[*mut TeamTypeClass; 128]> {
    RegTeamTypes_10_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegTeamTypes_10: std::sync::OnceLock<RegTeamTypes_10_SyncCell<[*mut TeamTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegTeamTypes_10_get() -> &'static [*mut TeamTypeClass; 128] {
    &RegTeamTypes_10.get_or_init(|| unsafe { __static_init_RegTeamTypes_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegTeamTypes_10_get_mut() -> &'static mut [*mut TeamTypeClass; 128] {
    let cell = RegTeamTypes_10.get_or_init(|| unsafe { __static_init_RegTeamTypes_10() });
    &mut (*(cell as *const RegTeamTypes_10_SyncCell<[*mut TeamTypeClass; 128]> as *mut RegTeamTypes_10_SyncCell<[*mut TeamTypeClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegTriggers_11_SyncCell<T>(T);
impl<T> std::ops::Deref for RegTriggers_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegTriggers_11_SyncCell<T> {}
unsafe impl<T> Send for RegTriggers_11_SyncCell<T> {}

unsafe fn __static_init_RegTriggers_11() -> RegTriggers_11_SyncCell<[*mut TriggerClass; 128]> {
    RegTriggers_11_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegTriggers_11: std::sync::OnceLock<RegTriggers_11_SyncCell<[*mut TriggerClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegTriggers_11_get() -> &'static [*mut TriggerClass; 128] {
    &RegTriggers_11.get_or_init(|| unsafe { __static_init_RegTriggers_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegTriggers_11_get_mut() -> &'static mut [*mut TriggerClass; 128] {
    let cell = RegTriggers_11.get_or_init(|| unsafe { __static_init_RegTriggers_11() });
    &mut (*(cell as *const RegTriggers_11_SyncCell<[*mut TriggerClass; 128]> as *mut RegTriggers_11_SyncCell<[*mut TriggerClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegTypes_12_SyncCell<T>(T);
impl<T> std::ops::Deref for RegTypes_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegTypes_12_SyncCell<T> {}
unsafe impl<T> Send for RegTypes_12_SyncCell<T> {}

unsafe fn __static_init_RegTypes_12() -> RegTypes_12_SyncCell<[*mut TechnoTypeClass; 128]> {
    RegTypes_12_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static RegTypes_12: std::sync::OnceLock<RegTypes_12_SyncCell<[*mut TechnoTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegTypes_12_get() -> &'static [*mut TechnoTypeClass; 128] {
    &RegTypes_12.get_or_init(|| unsafe { __static_init_RegTypes_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegTypes_12_get_mut() -> &'static mut [*mut TechnoTypeClass; 128] {
    let cell = RegTypes_12.get_or_init(|| unsafe { __static_init_RegTypes_12() });
    &mut (*(cell as *const RegTypes_12_SyncCell<[*mut TechnoTypeClass; 128]> as *mut RegTypes_12_SyncCell<[*mut TechnoTypeClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegHouses_13_SyncCell<T>(T);
impl<T> std::ops::Deref for RegHouses_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegHouses_13_SyncCell<T> {}
unsafe impl<T> Send for RegHouses_13_SyncCell<T> {}

unsafe fn __static_init_RegHouses_13() -> RegHouses_13_SyncCell<[*mut HouseClass; 16]> {
    RegHouses_13_SyncCell(unsafe {  [std::ptr::null_mut(); 16] 
    })
}

/// The static, initialised exactly once.
pub static RegHouses_13: std::sync::OnceLock<RegHouses_13_SyncCell<[*mut HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegHouses_13_get() -> &'static [*mut HouseClass; 16] {
    &RegHouses_13.get_or_init(|| unsafe { __static_init_RegHouses_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegHouses_13_get_mut() -> &'static mut [*mut HouseClass; 16] {
    let cell = RegHouses_13.get_or_init(|| unsafe { __static_init_RegHouses_13() });
    &mut (*(cell as *const RegHouses_13_SyncCell<[*mut HouseClass; 16]> as *mut RegHouses_13_SyncCell<[*mut HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegKinds_14_SyncCell<T>(T);
impl<T> std::ops::Deref for RegKinds_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegKinds_14_SyncCell<T> {}
unsafe impl<T> Send for RegKinds_14_SyncCell<T> {}

unsafe fn __static_init_RegKinds_14() -> RegKinds_14_SyncCell<[i32; 128]> {
    RegKinds_14_SyncCell(unsafe {  [0_i32; 128] 
    })
}

/// The static, initialised exactly once.
pub static RegKinds_14: std::sync::OnceLock<RegKinds_14_SyncCell<[i32; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegKinds_14_get() -> &'static [i32; 128] {
    &RegKinds_14.get_or_init(|| unsafe { __static_init_RegKinds_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegKinds_14_get_mut() -> &'static mut [i32; 128] {
    let cell = RegKinds_14.get_or_init(|| unsafe { __static_init_RegKinds_14() });
    &mut (*(cell as *const RegKinds_14_SyncCell<[i32; 128]> as *mut RegKinds_14_SyncCell<[i32; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CheckPtrCalls_15_SyncCell<T>(T);
impl<T> std::ops::Deref for CheckPtrCalls_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CheckPtrCalls_15_SyncCell<T> {}
unsafe impl<T> Send for CheckPtrCalls_15_SyncCell<T> {}

unsafe fn __static_init_CheckPtrCalls_15() -> CheckPtrCalls_15_SyncCell<i32> {
    CheckPtrCalls_15_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CheckPtrCalls_15: std::sync::OnceLock<CheckPtrCalls_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CheckPtrCalls_15_get() -> &'static i32 {
    &CheckPtrCalls_15.get_or_init(|| unsafe { __static_init_CheckPtrCalls_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CheckPtrCalls_15_get_mut() -> &'static mut i32 {
    let cell = CheckPtrCalls_15.get_or_init(|| unsafe { __static_init_CheckPtrCalls_15() });
    &mut (*(cell as *const CheckPtrCalls_15_SyncCell<i32> as *mut CheckPtrCalls_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_0_SyncCell<T> {}
unsafe impl<T> Send for Factories_0_SyncCell<T> {}

unsafe fn __static_init_Factories_0() -> Factories_0_SyncCell<FactoryListClass> {
    Factories_0_SyncCell(unsafe { 
        {
            let mut __v: FactoryListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Factories_0: std::sync::OnceLock<Factories_0_SyncCell<FactoryListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_0_get() -> &'static FactoryListClass {
    &Factories_0.get_or_init(|| unsafe { __static_init_Factories_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_0_get_mut() -> &'static mut FactoryListClass {
    let cell = Factories_0.get_or_init(|| unsafe { __static_init_Factories_0() });
    &mut (*(cell as *const Factories_0_SyncCell<FactoryListClass> as *mut Factories_0_SyncCell<FactoryListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTriggers_1_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTriggers_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTriggers_1_SyncCell<T> {}
unsafe impl<T> Send for HouseTriggers_1_SyncCell<T> {}

unsafe fn __static_init_HouseTriggers_1() -> HouseTriggers_1_SyncCell<[TriggerListStub; 16]> {
    HouseTriggers_1_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TriggerListStub = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTriggers_1: std::sync::OnceLock<HouseTriggers_1_SyncCell<[TriggerListStub; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_1_get() -> &'static [TriggerListStub; 16] {
    &HouseTriggers_1.get_or_init(|| unsafe { __static_init_HouseTriggers_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_1_get_mut() -> &'static mut [TriggerListStub; 16] {
    let cell = HouseTriggers_1.get_or_init(|| unsafe { __static_init_HouseTriggers_1() });
    &mut (*(cell as *const HouseTriggers_1_SyncCell<[TriggerListStub; 16]> as *mut HouseTriggers_1_SyncCell<[TriggerListStub; 16]>)).0
}

pub unsafe fn Read_Object_16(
    mut ptr: *mut c_void,
    mut class_size: i32,
    file: *mut FileClass,
    mut has_vtable: bool,
) -> bool {
    return ((unsafe { FileClass::Read(&raw mut (*file), ptr, class_size) }) == (class_size));
}
pub unsafe fn Write_Object_17(
    mut ptr: *mut c_void,
    mut class_size: i32,
    file: *mut FileClass,
) -> bool {
    return ((unsafe { FileClass::Write(&raw mut (*file), (ptr), class_size) })
        == (class_size));
}
pub unsafe fn Check_Ptr_18(
    mut ptr: *mut c_void,
    mut file: *const c_char,
    mut line: i32,
) {
    (*CheckPtrCalls_15_get_mut()).postfix_inc();
}
pub unsafe fn CNC_IOObj_CheckPtrCount_19() -> i32 {
    return (*CheckPtrCalls_15_get_mut());
}
impl StageClass {
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
}

impl ObjectClass {
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next =
                ((unsafe { ObjectClass::As_Target(&raw const (*((*this).Next))) })
                    as *mut ObjectClass);
        }
        if !((*this).Trigger).is_null() {
            (*this).Trigger =
                ((unsafe { TriggerClass::As_Target(&raw const (*((*this).Trigger))) })
                    as *mut TriggerClass);
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next = (unsafe { As_Object_32(((*this).Next as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Next as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2700,
                )
            });
        }
        if !((*this).Trigger).is_null() {
            (*this).Trigger = (unsafe { As_Trigger_43(((*this).Trigger as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Trigger as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2705,
                )
            });
        }
    }
}
impl HouseClass {
pub unsafe fn Init_Data(this: *mut Self, mut color: i32, mut house: i32, mut credits: i32) {
        (*this).InitCalls.postfix_inc();
    }
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        return (*RegHouses_13_get_mut())
            [((house) & (15)) as usize];
    }
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut HouseClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<HouseClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<HouseClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).House as *mut HouseTypeClass);
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            HouseTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut HouseTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                1938,
            )
        });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypePool_20_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypePool_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypePool_20_SyncCell<T> {}
unsafe impl<T> Send for HouseTypePool_20_SyncCell<T> {}

unsafe fn __static_init_HouseTypePool_20() -> HouseTypePool_20_SyncCell<[HouseTypeClass; 16]> {
    HouseTypePool_20_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypePool_20: std::sync::OnceLock<HouseTypePool_20_SyncCell<[HouseTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypePool_20_get() -> &'static [HouseTypeClass; 16] {
    &HouseTypePool_20.get_or_init(|| unsafe { __static_init_HouseTypePool_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypePool_20_get_mut() -> &'static mut [HouseTypeClass; 16] {
    let cell = HouseTypePool_20.get_or_init(|| unsafe { __static_init_HouseTypePool_20() });
    &mut (*(cell as *const HouseTypePool_20_SyncCell<[HouseTypeClass; 16]> as *mut HouseTypePool_20_SyncCell<[HouseTypeClass; 16]>)).0
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: i32) -> *mut HouseTypeClass {
        let mut idx: i32 = ((house as i32) & (15));
        (*HouseTypePool_20_get_mut())[(idx) as usize].House =
            house;
        return &mut ((*HouseTypePool_20_get_mut())
            [(idx) as usize]);
    }
}
impl FactoryListClass {
pub unsafe fn ID(this: *mut Self, mut ptr: *mut FactoryClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    if (((*this).Pool[(i) as usize]) == (ptr)) {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
pub unsafe fn Raw_Ptr(this: *mut Self, mut id: i32) -> *mut FactoryClass {
        if ((id) < (0)) || ((id) >= (64)) {
            return std::ptr::null_mut();
        }
        return ((*this).Pool[(id) as usize]);
    }
}

impl TeamClass {
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TeamClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        let mut cls: *const TeamTypeClass = std::ptr::null();
        cls = ((*this).Class);
        ((*this).Class) =
            ((unsafe { TeamTypeClass::As_Target(&raw const (*cls)) }) as *mut TeamTypeClass);
        ((*this).House) = ((*(*(*this).House).Class).House as *mut HouseClass);
        if !((*this).Member).is_null() {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member) as *const ObjectClass) })
                as *mut FootClass);
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe { As_TeamType_36(((*this).Class as i32)) });
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                341,
            )
        });
        ((*this).House) = (unsafe {
            HouseClass::As_Pointer((*((&mut (*this).House as *mut *mut HouseClass) as *mut i32)))
        });
        (unsafe {
            Check_Ptr_18(
                ((*this).House as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                343,
            )
        });
        if !((*this).Member).is_null() {
            'switch: {
                match { (unsafe { Target_Kind_44(((*this).Member as i32)) }) } {
                    __v if __v == 1 => {
                        (*this).Member =
                            (unsafe { As_Infantry_38(((*this).Member as i32), false) });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (*this).Member = (unsafe { As_Unit_39(((*this).Member as i32), false) });
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        (*this).Member =
                            (unsafe { As_Aircraft_40(((*this).Member as i32), false) });
                        break 'switch;
                    }
                    _ => {
                        (*this).Member = std::ptr::null_mut();
                        break 'switch;
                    }
                }
            };
            (unsafe {
                Check_Ptr_18(
                    ((*this).Member as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    367,
                )
            });
        }
    }
}
impl TechnoTypeClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TeamTypeClass {
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TeamTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamTypeClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamTypeClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (*this).Class[(i) as usize] =
                        ((unsafe { TechnoType_To_Target_34((*this).Class[(i) as usize]) })
                            as *mut TechnoTypeClass);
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
                    (*this).Class[(i) as usize] =
                        (unsafe { Target_To_TechnoType_35(((*this).Class[(i) as usize] as i32)) });
                    (unsafe {
                        Check_Ptr_18(
                            ((*this).Class[(i) as usize] as *mut c_void),
                            c"ioobj_td.cpp".as_ptr(),
                            233,
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl TriggerClass {
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TriggerClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        let mut rc: i32 = ((unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TriggerClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        }) as i32);
        if (rc != 0) {
            if (((*this).House) != (-1_i32)) {
                (unsafe {
                    let _ptr: *mut TriggerClass = this;
                    TriggerListStub::Add(
                        &raw mut (*HouseTriggers_1_get_mut())
                            [((*this).House) as usize],
                        _ptr,
                    )
                });
            }
        }
        return ((rc) != 0);
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TriggerClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team =
                ((unsafe { TeamTypeClass::As_Target(&raw const (*((*this).Team))) })
                    as *mut TeamTypeClass);
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team = (unsafe { As_TeamType_36(((*this).Team as i32)) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Team as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    472,
                )
            });
        }
    }
}
impl TriggerListStub {
    pub unsafe fn Add(this: *mut Self, mut ptr: *mut TriggerClass) {
        if (((*this).Count) < (64)) {
            (*this).Items[((*this).Count.postfix_inc()) as usize] = ptr;
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftTypeClassPool_21_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftTypeClassPool_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftTypeClassPool_21_SyncCell<T> {}
unsafe impl<T> Send for AircraftTypeClassPool_21_SyncCell<T> {}

unsafe fn __static_init_AircraftTypeClassPool_21() -> AircraftTypeClassPool_21_SyncCell<[AircraftTypeClass; 128]> {
    AircraftTypeClassPool_21_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static AircraftTypeClassPool_21: std::sync::OnceLock<AircraftTypeClassPool_21_SyncCell<[AircraftTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypeClassPool_21_get() -> &'static [AircraftTypeClass; 128] {
    &AircraftTypeClassPool_21.get_or_init(|| unsafe { __static_init_AircraftTypeClassPool_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypeClassPool_21_get_mut() -> &'static mut [AircraftTypeClass; 128] {
    let cell = AircraftTypeClassPool_21.get_or_init(|| unsafe { __static_init_AircraftTypeClassPool_21() });
    &mut (*(cell as *const AircraftTypeClassPool_21_SyncCell<[AircraftTypeClass; 128]> as *mut AircraftTypeClassPool_21_SyncCell<[AircraftTypeClass; 128]>)).0
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut AircraftTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*AircraftTypeClassPool_21_get_mut())
            [(idx) as usize]
            .Id = (type_ as i32);
        (*AircraftTypeClassPool_21_get_mut())
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*AircraftTypeClassPool_21_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypeClassPool_22_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypeClassPool_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypeClassPool_22_SyncCell<T> {}
unsafe impl<T> Send for AnimTypeClassPool_22_SyncCell<T> {}

unsafe fn __static_init_AnimTypeClassPool_22() -> AnimTypeClassPool_22_SyncCell<[AnimTypeClass; 128]> {
    AnimTypeClassPool_22_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: AnimTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static AnimTypeClassPool_22: std::sync::OnceLock<AnimTypeClassPool_22_SyncCell<[AnimTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeClassPool_22_get() -> &'static [AnimTypeClass; 128] {
    &AnimTypeClassPool_22.get_or_init(|| unsafe { __static_init_AnimTypeClassPool_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeClassPool_22_get_mut() -> &'static mut [AnimTypeClass; 128] {
    let cell = AnimTypeClassPool_22.get_or_init(|| unsafe { __static_init_AnimTypeClassPool_22() });
    &mut (*(cell as *const AnimTypeClassPool_22_SyncCell<[AnimTypeClass; 128]> as *mut AnimTypeClassPool_22_SyncCell<[AnimTypeClass; 128]>)).0
}
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut AnimTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*AnimTypeClassPool_22_get_mut())[(idx) as usize].Id =
            (type_ as i32);
        (*AnimTypeClassPool_22_get_mut())[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*AnimTypeClassPool_22_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildingTypeClassPool_23_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildingTypeClassPool_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildingTypeClassPool_23_SyncCell<T> {}
unsafe impl<T> Send for BuildingTypeClassPool_23_SyncCell<T> {}

unsafe fn __static_init_BuildingTypeClassPool_23() -> BuildingTypeClassPool_23_SyncCell<[BuildingTypeClass; 128]> {
    BuildingTypeClassPool_23_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static BuildingTypeClassPool_23: std::sync::OnceLock<BuildingTypeClassPool_23_SyncCell<[BuildingTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypeClassPool_23_get() -> &'static [BuildingTypeClass; 128] {
    &BuildingTypeClassPool_23.get_or_init(|| unsafe { __static_init_BuildingTypeClassPool_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypeClassPool_23_get_mut() -> &'static mut [BuildingTypeClass; 128] {
    let cell = BuildingTypeClassPool_23.get_or_init(|| unsafe { __static_init_BuildingTypeClassPool_23() });
    &mut (*(cell as *const BuildingTypeClassPool_23_SyncCell<[BuildingTypeClass; 128]> as *mut BuildingTypeClassPool_23_SyncCell<[BuildingTypeClass; 128]>)).0
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*BuildingTypeClassPool_23_get_mut())
            [(idx) as usize]
            .Id = (type_ as i32);
        (*BuildingTypeClassPool_23_get_mut())
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*BuildingTypeClassPool_23_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTypeClassPool_24_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypeClassPool_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypeClassPool_24_SyncCell<T> {}
unsafe impl<T> Send for BulletTypeClassPool_24_SyncCell<T> {}

unsafe fn __static_init_BulletTypeClassPool_24() -> BulletTypeClassPool_24_SyncCell<[BulletTypeClass; 128]> {
    BulletTypeClassPool_24_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: BulletTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static BulletTypeClassPool_24: std::sync::OnceLock<BulletTypeClassPool_24_SyncCell<[BulletTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypeClassPool_24_get() -> &'static [BulletTypeClass; 128] {
    &BulletTypeClassPool_24.get_or_init(|| unsafe { __static_init_BulletTypeClassPool_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypeClassPool_24_get_mut() -> &'static mut [BulletTypeClass; 128] {
    let cell = BulletTypeClassPool_24.get_or_init(|| unsafe { __static_init_BulletTypeClassPool_24() });
    &mut (*(cell as *const BulletTypeClassPool_24_SyncCell<[BulletTypeClass; 128]> as *mut BulletTypeClassPool_24_SyncCell<[BulletTypeClass; 128]>)).0
}
impl BulletTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BulletTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*BulletTypeClassPool_24_get_mut())[(idx) as usize]
            .Id = (type_ as i32);
        (*BulletTypeClassPool_24_get_mut())[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*BulletTypeClassPool_24_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTypeClassPool_25_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTypeClassPool_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTypeClassPool_25_SyncCell<T> {}
unsafe impl<T> Send for InfantryTypeClassPool_25_SyncCell<T> {}

unsafe fn __static_init_InfantryTypeClassPool_25() -> InfantryTypeClassPool_25_SyncCell<[InfantryTypeClass; 128]> {
    InfantryTypeClassPool_25_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static InfantryTypeClassPool_25: std::sync::OnceLock<InfantryTypeClassPool_25_SyncCell<[InfantryTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypeClassPool_25_get() -> &'static [InfantryTypeClass; 128] {
    &InfantryTypeClassPool_25.get_or_init(|| unsafe { __static_init_InfantryTypeClassPool_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypeClassPool_25_get_mut() -> &'static mut [InfantryTypeClass; 128] {
    let cell = InfantryTypeClassPool_25.get_or_init(|| unsafe { __static_init_InfantryTypeClassPool_25() });
    &mut (*(cell as *const InfantryTypeClassPool_25_SyncCell<[InfantryTypeClass; 128]> as *mut InfantryTypeClassPool_25_SyncCell<[InfantryTypeClass; 128]>)).0
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut InfantryTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*InfantryTypeClassPool_25_get_mut())
            [(idx) as usize]
            .Id = (type_ as i32);
        (*InfantryTypeClassPool_25_get_mut())
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*InfantryTypeClassPool_25_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypeClassPool_26_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypeClassPool_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypeClassPool_26_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypeClassPool_26_SyncCell<T> {}

unsafe fn __static_init_OverlayTypeClassPool_26() -> OverlayTypeClassPool_26_SyncCell<[OverlayTypeClass; 128]> {
    OverlayTypeClassPool_26_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTypeClassPool_26: std::sync::OnceLock<OverlayTypeClassPool_26_SyncCell<[OverlayTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeClassPool_26_get() -> &'static [OverlayTypeClass; 128] {
    &OverlayTypeClassPool_26.get_or_init(|| unsafe { __static_init_OverlayTypeClassPool_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeClassPool_26_get_mut() -> &'static mut [OverlayTypeClass; 128] {
    let cell = OverlayTypeClassPool_26.get_or_init(|| unsafe { __static_init_OverlayTypeClassPool_26() });
    &mut (*(cell as *const OverlayTypeClassPool_26_SyncCell<[OverlayTypeClass; 128]> as *mut OverlayTypeClassPool_26_SyncCell<[OverlayTypeClass; 128]>)).0
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut OverlayTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*OverlayTypeClassPool_26_get_mut())[(idx) as usize]
            .Id = (type_ as i32);
        (*OverlayTypeClassPool_26_get_mut())[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*OverlayTypeClassPool_26_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTypeClassPool_27_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTypeClassPool_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTypeClassPool_27_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTypeClassPool_27_SyncCell<T> {}

unsafe fn __static_init_SmudgeTypeClassPool_27() -> SmudgeTypeClassPool_27_SyncCell<[SmudgeTypeClass; 128]> {
    SmudgeTypeClassPool_27_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeTypeClassPool_27: std::sync::OnceLock<SmudgeTypeClassPool_27_SyncCell<[SmudgeTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypeClassPool_27_get() -> &'static [SmudgeTypeClass; 128] {
    &SmudgeTypeClassPool_27.get_or_init(|| unsafe { __static_init_SmudgeTypeClassPool_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypeClassPool_27_get_mut() -> &'static mut [SmudgeTypeClass; 128] {
    let cell = SmudgeTypeClassPool_27.get_or_init(|| unsafe { __static_init_SmudgeTypeClassPool_27() });
    &mut (*(cell as *const SmudgeTypeClassPool_27_SyncCell<[SmudgeTypeClass; 128]> as *mut SmudgeTypeClassPool_27_SyncCell<[SmudgeTypeClass; 128]>)).0
}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut SmudgeTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*SmudgeTypeClassPool_27_get_mut())[(idx) as usize]
            .Id = (type_ as i32);
        (*SmudgeTypeClassPool_27_get_mut())[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*SmudgeTypeClassPool_27_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTypeClassPool_28_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTypeClassPool_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTypeClassPool_28_SyncCell<T> {}
unsafe impl<T> Send for TemplateTypeClassPool_28_SyncCell<T> {}

unsafe fn __static_init_TemplateTypeClassPool_28() -> TemplateTypeClassPool_28_SyncCell<[TemplateTypeClass; 128]> {
    TemplateTypeClassPool_28_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTypeClassPool_28: std::sync::OnceLock<TemplateTypeClassPool_28_SyncCell<[TemplateTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypeClassPool_28_get() -> &'static [TemplateTypeClass; 128] {
    &TemplateTypeClassPool_28.get_or_init(|| unsafe { __static_init_TemplateTypeClassPool_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypeClassPool_28_get_mut() -> &'static mut [TemplateTypeClass; 128] {
    let cell = TemplateTypeClassPool_28.get_or_init(|| unsafe { __static_init_TemplateTypeClassPool_28() });
    &mut (*(cell as *const TemplateTypeClassPool_28_SyncCell<[TemplateTypeClass; 128]> as *mut TemplateTypeClassPool_28_SyncCell<[TemplateTypeClass; 128]>)).0
}
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut TemplateTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*TemplateTypeClassPool_28_get_mut())
            [(idx) as usize]
            .Id = (type_ as i32);
        (*TemplateTypeClassPool_28_get_mut())
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*TemplateTypeClassPool_28_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTypeClassPool_29_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTypeClassPool_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTypeClassPool_29_SyncCell<T> {}
unsafe impl<T> Send for TerrainTypeClassPool_29_SyncCell<T> {}

unsafe fn __static_init_TerrainTypeClassPool_29() -> TerrainTypeClassPool_29_SyncCell<[TerrainTypeClass; 128]> {
    TerrainTypeClassPool_29_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTypeClassPool_29: std::sync::OnceLock<TerrainTypeClassPool_29_SyncCell<[TerrainTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypeClassPool_29_get() -> &'static [TerrainTypeClass; 128] {
    &TerrainTypeClassPool_29.get_or_init(|| unsafe { __static_init_TerrainTypeClassPool_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypeClassPool_29_get_mut() -> &'static mut [TerrainTypeClass; 128] {
    let cell = TerrainTypeClassPool_29.get_or_init(|| unsafe { __static_init_TerrainTypeClassPool_29() });
    &mut (*(cell as *const TerrainTypeClassPool_29_SyncCell<[TerrainTypeClass; 128]> as *mut TerrainTypeClassPool_29_SyncCell<[TerrainTypeClass; 128]>)).0
}
impl TerrainTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut TerrainTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*TerrainTypeClassPool_29_get_mut())[(idx) as usize]
            .Id = (type_ as i32);
        (*TerrainTypeClassPool_29_get_mut())[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*TerrainTypeClassPool_29_get_mut())
            [(idx) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTypeClassPool_30_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTypeClassPool_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTypeClassPool_30_SyncCell<T> {}
unsafe impl<T> Send for UnitTypeClassPool_30_SyncCell<T> {}

unsafe fn __static_init_UnitTypeClassPool_30() -> UnitTypeClassPool_30_SyncCell<[UnitTypeClass; 128]> {
    UnitTypeClassPool_30_SyncCell(unsafe { 
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static UnitTypeClassPool_30: std::sync::OnceLock<UnitTypeClassPool_30_SyncCell<[UnitTypeClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTypeClassPool_30_get() -> &'static [UnitTypeClass; 128] {
    &UnitTypeClassPool_30.get_or_init(|| unsafe { __static_init_UnitTypeClassPool_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTypeClassPool_30_get_mut() -> &'static mut [UnitTypeClass; 128] {
    let cell = UnitTypeClassPool_30.get_or_init(|| unsafe { __static_init_UnitTypeClassPool_30() });
    &mut (*(cell as *const UnitTypeClassPool_30_SyncCell<[UnitTypeClass; 128]> as *mut UnitTypeClassPool_30_SyncCell<[UnitTypeClass; 128]>)).0
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut UnitTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*UnitTypeClassPool_30_get_mut())[(idx) as usize].Id =
            (type_ as i32);
        (*UnitTypeClassPool_30_get_mut())[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*UnitTypeClassPool_30_get_mut())
            [(idx) as usize]);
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
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let mut count: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut ptr: *mut ObjectClass = std::ptr::null_mut();
        if (((unsafe {
            let _buf: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*file), _buf, _len)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        (unsafe { LayerClass::Clear(this) });
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                if (((unsafe {
                    FileClass::Read(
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
            i.postfix_inc();
        }
        return (true);
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut count: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut ptr: *mut ObjectClass = std::ptr::null_mut();
        count = (unsafe { LayerClass::Count((this)) });
        if (((unsafe {
            let _buf: *const c_void = ((&mut count as *mut i32) as *const c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*file), _buf, _len)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                ptr = (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }));
                if (((unsafe {
                    FileClass::Write(
                        &raw mut (*file),
                        ((&mut ptr as *mut *mut ObjectClass) as *const c_void),
                        (::std::mem::size_of::<*mut ObjectClass>() as i32),
                    )
                }) as usize)
                    != (::std::mem::size_of::<*mut ObjectClass>()))
                {
                    return (false);
                }
            }
            i.postfix_inc();
        }
        return (true);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (unsafe { LayerClass::Count((this)) })) {
                'for_body: {
                    obj = (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }));
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) })) =
                        ((unsafe { ObjectClass::As_Target(&raw const (*(obj))) })
                            as *mut ObjectClass);
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        let mut target: i32 = 0_i32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (unsafe { LayerClass::Count((this)) })) {
                'for_body: {
                    target = ((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }))
                        as i32)
                        .clone();
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) })) =
                        (unsafe { As_Object_32(target, false) });
                    (unsafe {
                        Check_Ptr_18(
                            ((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }))
                                as *mut c_void),
                            c"ioobj_td.cpp".as_ptr(),
                            1841,
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}

pub unsafe fn As_Techno_31(mut target: i32, mut _a1: bool) -> *mut TechnoClass {
    return (*RegTechnos_3_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Object_32(mut target: i32, mut _a1: bool) -> *mut ObjectClass {
    return (*RegObjects_2_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_TechnoType_33(mut target: i32) -> *mut TechnoTypeClass {
    return (*RegTypes_12_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn TechnoType_To_Target_34(mut ptr: *mut TechnoTypeClass) -> i32 {
    return if !(ptr).is_null() {
        (unsafe { TechnoTypeClass::As_Target(&raw const (*(ptr))) })
    } else {
        0
    };
}
pub unsafe fn Target_To_TechnoType_35(mut target: i32) -> *mut TechnoTypeClass {
    return (*RegTypes_12_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_TeamType_36(mut target: i32) -> *mut TeamTypeClass {
    return (*RegTeamTypes_10_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Team_37(mut target: i32, mut _a1: bool) -> *mut TeamClass {
    return (*RegTeams_9_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Infantry_38(mut target: i32, mut _a1: bool) -> *mut FootClass {
    return (*RegInfantry_4_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Unit_39(mut target: i32, mut _a1: bool) -> *mut FootClass {
    return (*RegUnits_5_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Aircraft_40(mut target: i32, mut _a1: bool) -> *mut FootClass {
    return (*RegAircraft_6_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Animation_41(mut target: i32, mut _a1: bool) -> *mut AnimClass {
    return (*RegAnims_8_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Building_42(mut target: i32, mut _a1: bool) -> *mut BuildingClass {
    return (*RegBuildings_7_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn As_Trigger_43(mut target: i32, mut _a1: bool) -> *mut TriggerClass {
    return (*RegTriggers_11_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn Target_Kind_44(mut target: i32) -> i32 {
    return (*RegKinds_14_get_mut())
        [((target) & (127)) as usize];
}
pub unsafe fn CNC_IOObj_RegisterObject_45(mut ptr: *mut ObjectClass) {
    if !(ptr).is_null() {
        (*RegObjects_2_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr as *mut ObjectClass;
    }
}
pub unsafe fn CNC_IOObj_RegisterTechno_46(mut ptr: *mut TechnoClass) {
    if !(ptr).is_null() {
        (*RegTechnos_3_get_mut())
            [(((*(ptr)).Id) & (127)) as usize] = ptr;
        (*RegObjects_2_get_mut())
            [(((*(ptr)).Id) & (127)) as usize] = ptr as *mut ObjectClass;
    }
}
pub unsafe fn CNC_IOObj_RegisterFoot_47(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (unsafe { CNC_IOObj_RegisterTechno_46(ptr as *mut TechnoClass) });
    }
}
pub unsafe fn CNC_IOObj_RegisterInfantry_48(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (*RegInfantry_4_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*RegKinds_14_get_mut())
            [(((*ptr).Id) & (127)) as usize] = 1;
        (unsafe { CNC_IOObj_RegisterFoot_47(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterUnit_49(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (*RegUnits_5_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*RegKinds_14_get_mut())
            [(((*ptr).Id) & (127)) as usize] = 2;
        (unsafe { CNC_IOObj_RegisterFoot_47(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterAircraft_50(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (*RegAircraft_6_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*RegKinds_14_get_mut())
            [(((*ptr).Id) & (127)) as usize] = 3;
        (unsafe { CNC_IOObj_RegisterFoot_47(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterBuilding_51(mut ptr: *mut BuildingClass) {
    if !(ptr).is_null() {
        (*RegBuildings_7_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*RegKinds_14_get_mut())
            [(((*ptr).Id) & (127)) as usize] = 4;
        (unsafe { CNC_IOObj_RegisterTechno_46(ptr as *mut TechnoClass) });
    }
}
pub unsafe fn CNC_IOObj_RegisterAnim_52(mut ptr: *mut AnimClass) {
    if !(ptr).is_null() {
        (*RegAnims_8_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*RegKinds_14_get_mut())
            [(((*ptr).Id) & (127)) as usize] = 5;
        (unsafe { CNC_IOObj_RegisterObject_45(ptr as *mut ObjectClass) });
    }
}
pub unsafe fn CNC_IOObj_RegisterTeam_53(mut ptr: *mut TeamClass) {
    if !(ptr).is_null() {
        (*RegTeams_9_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTeamType_54(mut ptr: *mut TeamTypeClass) {
    if !(ptr).is_null() {
        (*RegTeamTypes_10_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTrigger_55(mut ptr: *mut TriggerClass) {
    if !(ptr).is_null() {
        (*RegTriggers_11_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTechnoType_56(mut ptr: *mut TechnoTypeClass) {
    if !(ptr).is_null() {
        (*RegTypes_12_get_mut())
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterHouse_57(mut index: i32, mut ptr: *mut HouseClass) {
    (*RegHouses_13_get_mut())[((index) & (15)) as usize] = ptr;
}
pub unsafe fn CNC_IOObj_HouseIndex_58(mut ptr: *mut HouseClass) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                if (((*RegHouses_13_get_mut())[(i) as usize])
                    == (ptr))
                {
                    return (i);
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
pub unsafe fn CNC_IOObj_ResetRegistry_59() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (128)) {
            'for_body: {
                (*RegObjects_2_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegTechnos_3_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegInfantry_4_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegUnits_5_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegAircraft_6_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegBuildings_7_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegAnims_8_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegTeams_9_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegTeamTypes_10_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegTriggers_11_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegTypes_12_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*RegKinds_14_get_mut())[(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*RegHouses_13_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
                (*HouseTriggers_1_get_mut())[(i) as usize]
                    .Count = 0;
                {
                    let mut j: i32 = 0;
                    'loop__2: while ((j) < (64)) {
                        'for_body_2: {
                            (*HouseTriggers_1_get_mut())
                                [(i) as usize]
                                .Items[(j) as usize] = std::ptr::null_mut();
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*Factories_0_get_mut()).Pool[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*CheckPtrCalls_15_get_mut()) = 0;
}
pub unsafe fn CNC_IOObj_TriggerCount_60(mut house: i32) -> i32 {
    if ((house) < (0)) || ((house) >= (16)) {
        return (0);
    }
    return ((*HouseTriggers_1_get_mut())[(house) as usize]
        .Count);
}
pub unsafe fn CNC_IOObj_TriggerAt_61(mut house: i32, mut index: i32) -> *mut TriggerClass {
    if ((((house) < (0)) || ((house) >= (16))) || ((index) < (0)))
        || ((index)
            >= ((*HouseTriggers_1_get_mut())
                [(house) as usize]
                .Count))
    {
        return std::ptr::null_mut();
    }
    return ((*HouseTriggers_1_get_mut())[(house) as usize]
        .Items[(index) as usize]);
}
impl DoorClass {
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
}

impl AircraftClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<AircraftClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<AircraftClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut AircraftTypeClass);
        (unsafe { FootClass::Code_Pointers(this as *mut FootClass) });
        (unsafe { FlyClass::Code_Pointers(this as *mut FlyClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            AircraftTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut AircraftTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                575,
            )
        });
        (unsafe { FootClass::Decode_Pointers(this as *mut FootClass) });
        (unsafe { FlyClass::Decode_Pointers(this as *mut FlyClass) });
    }
}

impl AnimClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<AnimClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<AnimClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut AnimTypeClass);
        if !((*this).Object).is_null() {
            (*this).Object =
                ((unsafe { ObjectClass::As_Target(&raw const (*((*this).Object))) })
                    as *mut ObjectClass);
        }
        if !((*this).VirtualAnim).is_null() {
            (*this).VirtualAnim =
                ((unsafe { ObjectClass::As_Target(&raw const (*(*this).VirtualAnim) as *const ObjectClass) })
                    as *mut AnimClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
        (unsafe { StageClass::Code_Pointers(this as *mut StageClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            AnimTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut AnimTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                697,
            )
        });
        if !((*this).Object).is_null() {
            (*this).Object = (unsafe { As_Object_32(((*this).Object as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Object as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    704,
                )
            });
        }
        if !((*this).VirtualAnim).is_null() {
            (*this).VirtualAnim = (unsafe { As_Animation_41(((*this).VirtualAnim as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).VirtualAnim as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    712,
                )
            });
        }
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
        (unsafe { StageClass::Decode_Pointers(this as *mut StageClass) });
    }
}

impl BuildingClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<BuildingClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<BuildingClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut BuildingTypeClass);
        if !((*this).Factory).is_null() {
            (*this).Factory = (((unsafe {
                FactoryListClass::ID(
                    &raw mut (*Factories_0_get_mut()),
                    (*this).Factory,
                )
            }) + (1)) as *mut FactoryClass);
        }
        (unsafe { TechnoClass::Code_Pointers(this as *mut TechnoClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            BuildingTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut BuildingTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                829,
            )
        });
        if !((*this).Factory).is_null() {
            (*this).Factory = (unsafe {
                FactoryListClass::Raw_Ptr(
                    &raw mut (*Factories_0_get_mut()),
                    (((*this).Factory as i32) - (1)),
                )
            });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Factory as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    836,
                )
            });
        }
        (unsafe { TechnoClass::Decode_Pointers(this as *mut TechnoClass) });
    }
}

impl BulletClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<BulletClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<BulletClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut BulletTypeClass);
        if !((*this).Payback).is_null() {
            (*this).Payback = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Payback) as *const ObjectClass) })
                as *mut TechnoClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
        (unsafe { FlyClass::Code_Pointers(this as *mut FlyClass) });
        (unsafe { FuseClass::Code_Pointers(this as *mut FuseClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            BulletTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut BulletTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                951,
            )
        });
        if !((*this).Payback).is_null() {
            (*this).Payback = (unsafe { As_Techno_31(((*this).Payback as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Payback as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    958,
                )
            });
        }
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
        (unsafe { FlyClass::Decode_Pointers(this as *mut FlyClass) });
        (unsafe { FuseClass::Decode_Pointers(this as *mut FuseClass) });
    }
}

impl InfantryClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut InfantryClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<InfantryClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<InfantryClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut InfantryTypeClass);
        (unsafe { FootClass::Code_Pointers(this as *mut FootClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            InfantryTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut InfantryTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                1067,
            )
        });
        (unsafe { FootClass::Decode_Pointers(this as *mut FootClass) });
    }
}

impl OverlayClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut OverlayClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<OverlayClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<OverlayClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut OverlayTypeClass);
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            OverlayTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut OverlayTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                1173,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
    }
}

impl SmudgeClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<SmudgeClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<SmudgeClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut SmudgeTypeClass);
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            SmudgeTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut SmudgeTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                1279,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
    }
}

impl TemplateClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TemplateClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TemplateClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TemplateClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut TemplateTypeClass);
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            TemplateTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut TemplateTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                1385,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
    }
}

impl TerrainClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TerrainClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TerrainClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<TerrainClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut TerrainTypeClass);
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
        (unsafe { StageClass::Code_Pointers(this as *mut StageClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            TerrainTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut TerrainTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                1492,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
        (unsafe { StageClass::Decode_Pointers(this as *mut StageClass) });
    }
}

impl UnitClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<UnitClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<UnitClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).TiberiumUnloadRefinery).is_null() {
            (*this).TiberiumUnloadRefinery =
                ((unsafe { ObjectClass::As_Target(&raw const (*(*this).TiberiumUnloadRefinery) as *const ObjectClass) })
                    as *mut BuildingClass);
        }
        (unsafe { TarComClass::Code_Pointers(this as *mut TarComClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).TiberiumUnloadRefinery).is_null() {
            (*this).TiberiumUnloadRefinery =
                (unsafe { As_Building_42(((*this).TiberiumUnloadRefinery as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).TiberiumUnloadRefinery as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    1593,
                )
            });
        }
        (unsafe { TarComClass::Decode_Pointers(this as *mut TarComClass) });
    }
}

impl FactoryClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut FactoryClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<FactoryClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<FactoryClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Object) as *const ObjectClass) })
                as *mut TechnoClass);
        }
        ((*this).House) = ((*(*(*this).House).Class).House as *mut HouseClass);
        (unsafe { StageClass::Code_Pointers(this as *mut StageClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = (unsafe { As_Techno_31(((*this).Object as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Object as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    1693,
                )
            });
        }
        ((*this).House) = (unsafe {
            HouseClass::As_Pointer((*((&mut (*this).House as *mut *mut HouseClass) as *mut i32)))
        });
        (unsafe {
            Check_Ptr_18(
                ((*this).House as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                1697,
            )
        });
        (unsafe { StageClass::Decode_Pointers(this as *mut StageClass) });
    }
}

impl ScoreClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut ScoreClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
}

impl FlyClass {
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
}

impl FuseClass {
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
}

impl TarComClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { TurretClass::Code_Pointers(this as *mut TurretClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { TurretClass::Decode_Pointers(this as *mut TurretClass) });
    }
}

impl TurretClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { DriveClass::Code_Pointers(this as *mut DriveClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { DriveClass::Decode_Pointers(this as *mut DriveClass) });
    }
}

impl DriveClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut UnitTypeClass);
        (unsafe { FootClass::Code_Pointers(this as *mut FootClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            UnitTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut UnitTypeClass) as *mut i32)),
            )
        })
        ;
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                2275,
            )
        });
        (unsafe { FootClass::Decode_Pointers(this as *mut FootClass) });
    }
}

impl FootClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team =
                ((unsafe { TeamClass::As_Target(&raw const (*((*this).Team))) })
                    as *mut TeamClass);
        }
        if !((*this).Member).is_null() {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member) as *const ObjectClass) })
                as *mut FootClass);
        }
        (unsafe { TechnoClass::Code_Pointers(this as *mut TechnoClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team = (unsafe { As_Team_37(((*this).Team as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Team as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2339,
                )
            });
        }
        if !((*this).Member).is_null() {
            (*this).Member =
                ((unsafe { As_Techno_31(((*this).Member as i32), false) }) as *mut FootClass);
            (unsafe {
                Check_Ptr_18(
                    ((*this).Member as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2344,
                )
            });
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
        (unsafe { MissionClass::Code_Pointers(this as *mut MissionClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Radio).is_null() {
            (*this).Radio = (unsafe { As_Techno_31(((*this).Radio as i32), false) } as *mut RadioClass);
            (unsafe {
                Check_Ptr_18(
                    ((*this).Radio as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2409,
                )
            });
        }
        (unsafe { MissionClass::Decode_Pointers(this as *mut MissionClass) });
    }
}

impl TechnoClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).House) = (((*(*(*this).House).Class).House) as *mut HouseClass);
        (unsafe { FlasherClass::Code_Pointers(this as *mut FlasherClass) });
        (unsafe { StageClass::Code_Pointers(this as *mut StageClass) });
        (unsafe { CargoClass::Code_Pointers((this as *mut u8).add(32) as *mut CargoClass) });
        (unsafe { DoorClass::Code_Pointers(this as *mut DoorClass) });
        (unsafe { RadioClass::Code_Pointers(this as *mut RadioClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).House) = (unsafe {
            HouseClass::As_Pointer((*((&mut (*this).House as *mut *mut HouseClass) as *mut i32)))
        });
        (unsafe {
            Check_Ptr_18(
                ((*this).House as *mut c_void),
                c"ioobj_td.cpp".as_ptr(),
                2476,
            )
        });
        (unsafe { FlasherClass::Decode_Pointers(this as *mut FlasherClass) });
        (unsafe { StageClass::Decode_Pointers(this as *mut StageClass) });
        (unsafe { CargoClass::Decode_Pointers((this as *mut u8).add(32) as *mut CargoClass) });
        (unsafe { DoorClass::Decode_Pointers(this as *mut DoorClass) });
        (unsafe { RadioClass::Decode_Pointers(this as *mut RadioClass) });
    }
}

impl FlasherClass {
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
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
                ((unsafe { As_Techno_31(((*this).CargoHold as i32), false) }) as *mut FootClass);
            (unsafe {
                Check_Ptr_18(
                    ((*this).CargoHold as *mut c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2591,
                )
            });
        }
    }
}

impl MissionClass {
pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { ObjectClass::Code_Pointers(this as *mut ObjectClass) });
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { ObjectClass::Decode_Pointers(this as *mut ObjectClass) });
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *RegObjects_2_get();
    *RegTechnos_3_get();
    *RegInfantry_4_get();
    *RegUnits_5_get();
    *RegAircraft_6_get();
    *RegBuildings_7_get();
    *RegAnims_8_get();
    *RegTeams_9_get();
    *RegTeamTypes_10_get();
    *RegTriggers_11_get();
    *RegTypes_12_get();
    *RegHouses_13_get();
    *RegKinds_14_get();
    *CheckPtrCalls_15_get();
    *Factories_0_get();
    *HouseTriggers_1_get();
    *HouseTypePool_20_get();
    *AircraftTypeClassPool_21_get();
    *AnimTypeClassPool_22_get();
    *BuildingTypeClassPool_23_get();
    *BulletTypeClassPool_24_get();
    *InfantryTypeClassPool_25_get();
    *OverlayTypeClassPool_26_get();
    *SmudgeTypeClassPool_27_get();
    *TemplateTypeClassPool_28_get();
    *TerrainTypeClassPool_29_get();
    *UnitTypeClassPool_30_get();
}
