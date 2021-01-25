//! Smallest useful wasm module: a counter plus a
//! memory-backed string round trip.
//!
//! `wasm-pack build` with `--target web`; the JS
//! glue lands in pkg/.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub extern "C" fn make_counter() -> u64 {
    0
}

#[wasm_bindgen]
pub extern "C" fn bump(value: u64) -> u64 {
    value.wrapping_add(1)
}

/// String round trip. The wasm side only sees a
//! pointer + length into linear memory; this is
//! the marshalling pattern I settled on in 2021.
#[wasm_bindgen]
pub fn echo(ptr: i32, len: i32) -> i32 {
    if len <= 0 {
        return 0;
    }
    let src = unsafe {
        std::slice::from_raw_parts(
            ptr as *const u8,
            len as usize,
        )
    };
    let out = format!("echo:{}", std::str::from_utf8(src).unwrap_or("?"));
    let bytes = out.into_bytes();
    // caller allocates the destination buffer via
    //! wasm_bindgen::memory_grow; returns byte length
    let dst = unsafe {
        let mem = wasm_bindgen::memory_grow(0, 0);
        std::slice::from_raw_parts_mut(mem as *mut u8, bytes.len())
    };
    dst.copy_from_slice(&bytes);
    bytes.len() as i32
}
