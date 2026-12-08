use std::slice;

fn split_at_mut_checked<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = slice.len();
    if mid > len {
        return None;
    }
    let ptr = slice.as_mut_ptr();

    // SAFETY: The exclusive input slice supplies a non-null, aligned pointer
    // to `len` initialized elements, even if len is zero. Since mid <= len,
    // ptr.add(mid) stays in bounds or one past the end. The returned borrows
    // cover disjoint ranges 0..mid and mid..len of that same slice. For a
    // zero-sized T the pointers can coincide, but neither range covers bytes.
    unsafe {
        Some((
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        ))
    }
}

fn main() {
    let mut values = [1, 2, 3, 4];
    let (left, right) = split_at_mut_checked(&mut values, 2).expect("2 is in bounds");
    left[0] = 10;
    right[1] = 40;
    println!("{values:?}");

    if split_at_mut_checked(&mut values, 5).is_none() {
        println!("out of bounds: rejected");
    }
}
