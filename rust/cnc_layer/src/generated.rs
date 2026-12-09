#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Coord: u32,
}
impl ObjectClass {
    pub unsafe fn operator_lt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { (*this).Sort_Y() }) < (unsafe { (*object).Sort_Y() })) as i32);
    }
    pub unsafe fn operator_gt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { (*this).Sort_Y() }) > (unsafe { (*object).Sort_Y() })) as i32);
    }
}
impl ObjectClass {
    /* `OBJECT.CPP:612-619`: the shipped body is `assert(this != 0);
    ** assert(IsActive); return(Coord);`. The asserts are test-time assertions,
    ** not arithmetic; the returned coordinate is the closure's input. */
    pub unsafe fn Sort_Y(&self) -> u32 {
        return self.Coord;
    }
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
#[derive(Clone)]
pub struct DynamicVectorClass {
    Vector: *mut *mut ObjectClass,
    VectorMax: u32,
    IsAllocated: u32,
    ActiveCount: i32,
    GrowthStep: i32,
}
impl DynamicVectorClass {
pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *const *mut ObjectClass) {
        (&raw mut (*this).Vector).write(std::ptr::null_mut());
        (&raw mut (*this).VectorMax).write(size);
        (&raw mut (*this).IsAllocated).write((false as u32));
        (&raw mut (*this).ActiveCount).write(0_i32);
        (&raw mut (*this).GrowthStep).write(0_i32);
        if (size != 0) {
            if !(array).is_null() {
                (*this).Vector = array as *mut *mut ObjectClass;
            } else {
                (*this).Vector = Box::leak(
                    (0..(size as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                )
                .as_mut_ptr();
                (*this).IsAllocated = (true as u32);
            }
        }
        (*this).GrowthStep = 10;
        (*this).ActiveCount = 0;
    }
pub unsafe fn operator_index_3(this: *mut Self, mut index: u32) -> *mut *mut ObjectClass {
        return &mut (*(*this).Vector.offset((index) as isize));
    }
pub unsafe fn operator_index_4(this: *const Self, mut index: u32) -> *const *mut ObjectClass {
        return &(*(*this).Vector.offset((index) as isize));
    }
pub unsafe fn Length(this: *const Self) -> u32 {
        return (*this).VectorMax;
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Set_Growth_Step(this: *mut Self, mut step: i32) -> i32 {
        return ({
            (*this).GrowthStep = step;
            (*this).GrowthStep
        });
    }
pub unsafe fn Growth_Step(this: *mut Self) -> i32 {
        return (*this).GrowthStep;
    }
unsafe fn Clear(&mut self) {
        if (!(self.Vector).is_null()) && (self.IsAllocated != 0) {
{
                let __p = self.Vector;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        (self.VectorMax as usize),
                    )))
                }
            };
            self.Vector = std::ptr::null_mut();
        }
        self.IsAllocated = (false as u32);
        self.VectorMax = 0_u32;
        self.ActiveCount = 0;
    }
unsafe fn Resize(&mut self, newsize: u32, array: *const *mut ObjectClass) -> i32 {
        if (newsize != 0) {
            let mut newptr: *mut *mut ObjectClass = std::ptr::null_mut();
            if !(!(array).is_null()) {
                newptr = Box::leak(
                    (0..(newsize as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                )
                .as_mut_ptr();
            } else {
                newptr = array as *mut *mut ObjectClass;
            }
            if !(!(newptr).is_null()) {
                return ((false) as i32);
            }
            if !(self.Vector).is_null() {
                let copycount: i32 = (if ((newsize) < (self.VectorMax)) {
                    newsize
                } else {
                    self.VectorMax
                } as i32);
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (copycount)) {
                        'for_body: {
                            (*newptr.offset((index) as isize)) =
                                (*self.Vector.offset((index) as isize));
                        }
                        index.postfix_inc();
                    }
                }
                if (self.IsAllocated != 0) {
{
                let __p = self.Vector;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        (self.VectorMax as usize),
                    )))
                }
            };
                    self.Vector = std::ptr::null_mut();
                }
            }
            self.Vector = newptr;
            self.VectorMax = newsize;
            self.IsAllocated = (((!(self.Vector).is_null()) && (!(!(array).is_null()))) as u32);
        } else {
            (unsafe { self.Clear() });
        }
        if ((unsafe { DynamicVectorClass::Length((self as *mut DynamicVectorClass).cast_const()) })
            < (self.ActiveCount as u32))
        {
            self.ActiveCount = ((unsafe {
                DynamicVectorClass::Length((self as *mut DynamicVectorClass).cast_const())
            }) as i32);
        }
        return ((true) as i32);
    }
pub unsafe fn Add(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount)
            >= ((unsafe { DynamicVectorClass::Length((this).cast_const()) }) as i32))
        {
            if (((*this).IsAllocated != 0) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 =
                        (unsafe { DynamicVectorClass::Length((this).cast_const()) })
                            .wrapping_add(((*this).GrowthStep as u32));
                    (*this).Resize(_newsize, std::ptr::null())
                }) != 0)
                {
                    return ((false) as i32);
                }
            } else {
                return ((false) as i32);
            }
        }
        (*(unsafe {
            let _index: u32 = ((*this).ActiveCount.postfix_inc() as u32);
            DynamicVectorClass::operator_index_3(&raw mut (*this), _index)
        })) = (*object);
        return ((true) as i32);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LayerClass {
    Vector: *mut *mut ObjectClass,
    VectorMax: u32,
    IsAllocated: u32,
    ActiveCount: i32,
    GrowthStep: i32,
}
impl LayerClass {
pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut sort: bool) -> bool {
        if sort {
            return ((unsafe { LayerClass::Sorted_Add(this, object) }) != 0);
        }
        return ((unsafe {
            let mut _object: *mut ObjectClass = (object as *mut ObjectClass);
            LayerClass::Add(this, &mut _object)
        }) != 0);
    }
pub unsafe fn Sort(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((unsafe { LayerClass::Count(this) }) - (1))) {
                'for_body: {
                    if ((unsafe {
                        let mut _object: *const ObjectClass = &(*(*(unsafe {
                            LayerClass::operator_index_3(&raw mut (*this), (index as u32))
                        })));
                        ObjectClass::operator_lt(
                            &raw const (*(*(unsafe {
                                LayerClass::operator_index_3(
                                    &raw mut (*this),
                                    (((index) + (1)) as u32),
                                )
                            }))),
                            _object,
                        )
                    }) != 0)
                    {
                        let mut temp: *mut ObjectClass = std::ptr::null_mut();
                        temp = (*(unsafe {
                            LayerClass::operator_index_3(
                                &raw mut (*this),
                                (((index) + (1)) as u32),
                            )
                        }));
                        (*(unsafe {
                            LayerClass::operator_index_3(
                                &raw mut (*this),
                                (((index) + (1)) as u32),
                            )
                        })) = (*(unsafe {
                            LayerClass::operator_index_3(&raw mut (*this), (index as u32))
                        }));
                        (*(unsafe {
                            LayerClass::operator_index_3(&raw mut (*this), (index as u32))
                        })) = temp;
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Sorted_Add(this: *mut Self, object: *const ObjectClass) -> i32 {
        if (((*this).ActiveCount as u32) >= (unsafe { LayerClass::Length(this) })) {
            if (((*this).IsAllocated != 0) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 = (unsafe { LayerClass::Length(this) })
                        .wrapping_add(((*this).GrowthStep as u32));
                    (*this).Resize(_newsize, std::ptr::null())
                }) != 0)
                {
                    return ((false) as i32);
                }
            } else {
                return ((false) as i32);
            }
        }
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index) < ((*this).ActiveCount)) {
            'for_body: {
                if ((unsafe {
                    ObjectClass::operator_gt(
                        &raw const (*(*(unsafe {
                            LayerClass::operator_index_3(&raw mut (*this), (index as u32))
                        }))),
                        &(*object),
                    )
                }) != 0)
                {
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        {
            let mut i: i32 = (((*this).ActiveCount) - (1));
            'loop_: while ((i) >= (index)) {
                'for_body: {
                    (*(unsafe {
                        LayerClass::operator_index_3(&raw mut (*this), (((i) + (1)) as u32))
                    })) = (*(unsafe {
                        LayerClass::operator_index_3(&raw mut (*this), (i as u32))
                    }));
                }
                i.postfix_dec();
            }
        }
        (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), (index as u32)) })) =
            (object as *mut ObjectClass);
        (*this).ActiveCount.postfix_inc();
        return ((true) as i32);
    }
pub unsafe fn Init(&mut self) {
        (unsafe { self.Clear() });
    }
pub unsafe fn One_Time(&mut self) {}
}

impl LayerClass {
    /* The shipped `LayerClass` derives `DynamicVectorClass<ObjectClass *>`; a
    ** `LayerClass *` is a `DynamicVectorClass *` in the shipped layout (the
    ** base is a prefix), so these wrappers are the implicit base conversion
    ** the compiler performed before the base was flattened. */
    pub unsafe fn construct(this: *mut Self, size: u32) {
        DynamicVectorClass::construct(this as *mut DynamicVectorClass, size, std::ptr::null());
    }
    pub unsafe fn Clear(&mut self) {
        DynamicVectorClass::Clear(&mut *(self as *mut LayerClass as *mut DynamicVectorClass));
    }
    unsafe fn Resize(
        &mut self,
        newsize: u32,
        array: *const *mut ObjectClass,
    ) -> i32 {
        DynamicVectorClass::Resize(
            &mut *(self as *mut LayerClass as *mut DynamicVectorClass),
            newsize,
            array,
        )
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        DynamicVectorClass::Add(this as *mut DynamicVectorClass, object)
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        DynamicVectorClass::Count(this as *const DynamicVectorClass)
    }
    pub unsafe fn Length(this: *const Self) -> u32 {
        DynamicVectorClass::Length(this as *const DynamicVectorClass)
    }
    pub unsafe fn operator_index_3(this: *mut Self, index: u32) -> *mut *mut ObjectClass {
        DynamicVectorClass::operator_index_3(this as *mut DynamicVectorClass, index)
    }
    /* The element at `index`, for the C ABI: the shipped vector stores
    ** `ObjectClass *`, and this returns that pointer. */
    pub unsafe fn object_at(this: *const Self, index: u32) -> *const ObjectClass {
        *DynamicVectorClass::operator_index_4(this as *const DynamicVectorClass, index)
    }
    /* `VECTOR.H:162`: `Set_Growth_Step(int step) {return(GrowthStep = step);}`. */
    pub unsafe fn Set_Growth_Step(this: *mut Self, step: i32) -> i32 {
        let vec = this as *mut DynamicVectorClass;
        (*vec).GrowthStep = step;
        return (*vec).GrowthStep;
    }
    pub unsafe fn Growth_Step(this: *const Self) -> i32 {
        return (*(this as *const DynamicVectorClass)).GrowthStep;
    }
    pub unsafe fn VectorMax(this: *const Self) -> u32 {
        return (*(this as *const DynamicVectorClass)).VectorMax;
    }
    pub unsafe fn ActiveCount(this: *const Self) -> i32 {
        return (*(this as *const DynamicVectorClass)).ActiveCount;
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
