use std::slice;

fn split_at_mut_checked<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = slice.len();
    if mid > len {
        return None;
    }

    let left_len = mid;
    let right_len = len - mid;
    let start = slice.as_mut_ptr();

    // SAFETY: Pinjaman eksklusif `slice` memberi pointer non-null dan selaras
    // ke `len` elemen terinisialisasi. Karena `mid <= len`, `start.add(mid)`
    // tetap di dalam slice atau tepat di ujungnya. Pointer tetap non-null dan
    // selaras untuk slice kosong, termasuk slice kanan saat `mid == len`.
    // Rentang setengah terbuka `0..mid` dan `mid..len` tidak tumpang tindih.
    // Untuk tipe ukuran nol, kedua pointer boleh sama karena tidak ada byte
    // yang dicakup oleh kedua rentang.
    unsafe {
        let right_start = start.add(mid);
        let left = slice::from_raw_parts_mut(start, left_len);
        let right = slice::from_raw_parts_mut(right_start, right_len);
        Some((left, right))
    }
}

fn main() {
    let mut values = [1, 2, 3, 4];
    let split_result = split_at_mut_checked(&mut values, 2);
    let (left, right) = split_result.expect("2 is in bounds");
    left[0] = 10;
    right[1] = 40;
    println!("{values:?}");

    let out_of_bounds_index = 5;
    let out_of_bounds_result = split_at_mut_checked(&mut values, out_of_bounds_index);
    if out_of_bounds_result.is_none() {
        println!("out of bounds: rejected");
    }
}
