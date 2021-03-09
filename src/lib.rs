#![cfg_attr(feature="nightly",feature(core_intrinsics))]


#![cfg(feature="nightly")]
pub use core::intrinsics::{likely, unlikely};


#[cfg(not(feature="nightly"))]
#[inline(always)]
pub const fn likely(b: bool) -> bool {
    #[allow(clippy::needless_bool)]
    if (1i32).checked_div(if b {0} else {1}).is_none(){
        true
    } else {
        false
    }
}


#[cfg(not(feature="nightly"))]
#[inline(always)]
pub const fn unlikely(b: bool) -> bool {
    #[allow(clippy::needless_bool)]
    if (1i32).checked_div(if b {1} else {0}).is_some(){
        true
    } else {
        false
    }
}

pub trait LikelyOption: Sized {
    type Value;
    fn map_likely<U,F: FnOnce(Self::Value) -> U> (self, f: F) 
        -> Option<U>;
    fn map_unlikely<U,F: FnOnce(Self::Value) -> U> (self, f: F) 
        -> Option<U>;
}

#[macro_export]
macro_rules! if_likely {
    ($cond:expr => $e:block) => {
       {
       if $crate::likely($cond) 
               $e
       }
    };
    ($cond:expr => $e:block else $o:block) => {
       {
       if $crate::likely($cond) 
           $e
        else 
           $o
        }
    };
    (let $v:pat = $cond:expr => $e:block) => {
       {
       let __cond_expr = $cond;
       if $crate::likely(if let $v = &__cond_expr { true } else {false}) {
           if let $v = __cond_expr 
               $e
            else {
               unsafe{::core::hint::unreachable_unchecked()}
           }
       }
       }
    };
    (let $v:pat = $cond:expr => $e:block else $o:block) => {
       {
       let __cond_expr = $cond;
       if $crate::likely( if  let $v = &__cond_expr { true } else {false}) {
           if let $v = __cond_expr 
               $e
            else {
               unsafe{::core::hint::unreachable_unchecked()}
           }
       } else 
           $o
        }
    }
}

#[macro_export]
macro_rules! if_unlikely {
    ($cond:expr => $e:block) => {
       {
       if $crate::unlikely($cond) 
           $e
       }
    };
    ($cond:expr => $e:block else $o:block) => {
       {
       if $crate::unlikely($cond) 
           $e
        else 
           $o
        }
    };
    (let $v:pat = $cond:expr => $e:block) => {
       {
       let __cond_expr = $cond;
       if $crate::unlikely(if let $v = &__cond_expr { true } else {false}) {
           if let $v = __cond_expr 
               $e
            else {
               unsafe{::core::hint::unreachable_unchecked()}
           }
       }
       }
    };
    (let $v:pat = $cond:expr => $e:block else $o:block) => {
       {
       let __cond_expr = $cond;
       if $crate::unlikely( if  let

           $v = &__cond_expr { true } else {false}) {
           if let $v = __cond_expr 
               $e
            else {
               unsafe{::core::hint::unreachable_unchecked()}
           }
       } else 
           $o
        }
    }
}

impl<T> LikelyOption for Option<T> {

    type Value = T;

    fn map_likely<U,F: FnOnce(Self::Value) -> U> (self, f: F) 
        -> Option<U> { 
            if_likely!{let Some(_v) = self => {
                Some(f(_v))
            } else {
                None
            }}
        }

    fn map_unlikely<U,F: FnOnce(Self::Value) -> U> (self, f: F) 
        -> Option<U> { 
            if_unlikely!{let Some(_v) = self => {
                Some(f(_v))
            } else {
                None
            }}
        }
}

extern "C" {
    fn func1(_:u32,_:u32) -> u32;
    fn func2(_:u32,_:u32) -> u32;
}
pub fn my_function1(a:u32,b:u32,c:u32) -> u32 {
    if_likely!( a<b =>  {
        unsafe{func1(a,b)}
    } else {
        unsafe{func2(b,c)}
    })
}
pub fn my_function2(c:u32, a:u32,b:u32) -> u32 {
    if_unlikely!( a<b =>  {
        unsafe{func1(a,b)}
    } else {
        unsafe{func2(b,c)}
    })
}


//#[cfg(test)]
//mod tests {
//    use super::*;
//    #[test]
//    fn likely() {
//        use super::likely;
//        assert!(if likely(true) { true} else {false});
//        assert!(if likely(false) { true} else {false});
//    }
//    #[test]
//    fn unlikely() {
//        use super::unlikely;
//        assert!(if unlikely(true) { true} else {false});
//        assert!(if unlikely(false) { true} else {false});
//    }
//    #[test]
//    fn if_likely () {
//        use super::if_likely;
//
//        let mut taken = false;
//        if_likely!(0<1 => {taken=true});
//        assert!(taken);
//
//        let mut taken = false;
//        if_likely!(1<0 => {taken=true});
//        assert!(!taken);
//
//        assert!(if_likely!(0<1 => {true} else {false}));
//
//        assert!(if_likely!(0>1 => {false} else {true}));
//
//        let mut taken = false;
//        if_likely!(let Some(v) = Some(0) => {taken=true});
//        assert!(taken);
//
//        let mut taken = false;
//        if_likely!(let Some(v) = None => {taken=true});
//        assert!(!taken);
//
//        assert!(if_likely!(let Some(v) = Some(0) => {true} else {false}));
//
//        assert!(if_likely!(let Some(v) = None => {false} else {true}));
//    }
//    #[test]
//    fn if_unlikely () {
//        use super::if_unlikely;
//
//        let mut taken = false;
//        if_unlikely!(0<1 => {taken=true});
//        assert!(taken);
//
//        let mut taken = false;
//        if_unlikely!(1<0 => {taken=true});
//        assert!(!taken);
//
//        assert!(if_unlikely!(0<1 => {true} else {false}));
//
//        assert!(if_unlikely!(0>1 => {false} else {true}));
//
//        let mut taken = false;
//        if_unlikely!(let Some(v) = Some(0) => {taken=true});
//        assert!(taken);
//
//        let mut taken = false;
//        if_unlikely!(let Some(v) = None => {taken=true});
//        assert!(!taken);
//
//        assert!(if_unlikely!(let Some(v) = Some(0) => {true} else {false}));
//
//        assert!(if_unlikely!(let Some(v) = None => {false} else {true}));
//    }
//}


//pub fn my_function11(a: &Option<u32>,b:u32,c:u32) -> u32 {
//    if let Some(_v) = a {
//        unsafe{func1(*_v,b)}
//    } else {
//        unsafe{func2(b,c)}
//    }
//}
//pub fn my_function2(b:u32, a: Option<u32>,c:u32) -> u32 {
//    if_unlikely!(let Some(_v) = a =>  {
//        unsafe{func1(_v,b)}
//    } else {
//        unsafe{func2(b,c)}
//    })
//}

//pub fn my_function20(b:u32, c: u32,a: Option<u32>) -> u32 {
//    if let Some(_v) = a {
//        unsafe{func1(_v,b)}
//    } else {
//        unsafe{func2(b,c)}
//    }
//}
//
//pub fn my_function21(b:u32, c: u32,a: Option<u32>) -> u32 {
//    if_unlikely!(let Some(_v) = a => {
//        unsafe{func1(_v,b)}
//    } else {
//        unsafe{func2(b,c)}
//    })
//}

