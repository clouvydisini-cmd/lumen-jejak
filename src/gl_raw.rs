//! Panggilan GL langsung untuk membersihkan depth buffer sebelum menggambar 3D.
//! Macroquad tidak membersihkan depth buffer di antara frame, sehingga di beberapa
//! perangkat (buffer awal bernilai 0) semua gambar 3D gagal uji depth.

use std::ffi::c_void;
use std::sync::OnceLock;

extern "C" {
    fn dlopen(filename: *const u8, flag: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const u8) -> *mut c_void;
}

struct Gl {
    clear: unsafe extern "C" fn(u32),
    clear_depth: unsafe extern "C" fn(f32),
    depth_mask: unsafe extern "C" fn(u8),
}

unsafe impl Send for Gl {}
unsafe impl Sync for Gl {}

static GL: OnceLock<Option<Gl>> = OnceLock::new();

const GL_DEPTH_BUFFER_BIT: u32 = 0x0000_0100;

fn load() -> Option<Gl> {
    unsafe {
        #[cfg(target_os = "android")]
        let lib: &[u8] = b"libGLESv2.so\0";
        #[cfg(not(target_os = "android"))]
        let lib: &[u8] = b"libGL.so.1\0";
        let handle = dlopen(lib.as_ptr(), 2);
        if handle.is_null() {
            return None;
        }
        let clear = dlsym(handle, b"glClear\0".as_ptr());
        let clear_depth = dlsym(handle, b"glClearDepthf\0".as_ptr());
        let depth_mask = dlsym(handle, b"glDepthMask\0".as_ptr());
        if clear.is_null() || clear_depth.is_null() || depth_mask.is_null() {
            return None;
        }
        Some(Gl {
            clear: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(u32)>(clear),
            clear_depth: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(f32)>(clear_depth),
            depth_mask: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(u8)>(depth_mask),
        })
    }
}

/// Kosongkan depth buffer ke 1.0. Panggil saat konteks GL aktif dan sebelum 3D digambar.
pub fn clear_depth() {
    if let Some(gl) = GL.get_or_init(load) {
        unsafe {
            (gl.depth_mask)(1);
            (gl.clear_depth)(1.0);
            (gl.clear)(GL_DEPTH_BUFFER_BIT);
        }
    }
}
