use std::ffi::c_int;

unsafe extern "C" {
    fn abs(value: c_int) -> c_int;
}

fn checked_c_abs(value: c_int) -> Option<c_int> {
    if value == c_int::MIN {
        return None;
    }

    // SAFETY: Deklarasi cocok dengan `int abs(int)` di C. Setelah MIN
    // ditolak, nilai absolutnya dapat ditampung oleh c_int.
    let absolute_value: c_int = unsafe { abs(value) };
    Some(absolute_value)
}

fn main() {
    let input: c_int = -7;
    let minimum: c_int = c_int::MIN;
    let input_result = checked_c_abs(input);
    println!("{input}: {input_result:?}");

    let minimum_result = checked_c_abs(minimum);
    println!("MIN: {minimum_result:?}");
}
