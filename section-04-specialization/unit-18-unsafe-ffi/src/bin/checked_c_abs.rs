use std::ffi::c_int;

unsafe extern "C" {
    fn abs(value: c_int) -> c_int;
}

fn checked_c_abs(value: c_int) -> Option<c_int> {
    if value == c_int::MIN {
        return None;
    }

    // SAFETY: The declaration matches C's `int abs(int)`. Excluding MIN
    // guarantees that the absolute value is representable as a C int.
    Some(unsafe { abs(value) })
}

fn main() {
    println!("-7: {:?}", checked_c_abs(-7));
    println!("MIN: {:?}", checked_c_abs(c_int::MIN));
}
