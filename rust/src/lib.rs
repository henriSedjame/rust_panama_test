use std::ffi::{c_char, CStr, CString};

#[repr(C)]
pub struct Person {
    name : *const c_char,
}

#[unsafe(no_mangle)]
pub extern "C" fn hello(p: Person) -> *mut c_char {
    let c_str = unsafe {
        CStr::from_ptr(p.name)
    };
    CString::new(format!("Hello {}", c_str.to_string_lossy())).unwrap().into_raw()
}

#[unsafe(no_mangle)]
pub extern "C" fn build_person(name: *const c_char) -> Person {
   Person { name }
}
