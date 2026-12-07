mod patch;

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

const CALL_RVA: usize = 0x0375_8453;
const LOOKUP_RVA: usize = 0x004f_fe10;
const CALL_BYTES: [u8; 5] = [0xe8, 0xb8, 0x79, 0xda, 0xfc];
const LOOKUP_BYTES: [u8; 16] = [
    0x56, 0x48, 0x83, 0xec, 0x20, 0x89, 0xc8, 0xf7, 0xd0, 0xa9, 0xff, 0xff, 0x3f, 0x00, 0x0f, 0x84,
];

type Lookup = unsafe extern "system" fn(u32, u32) -> *const c_void;
type Proxies = HashMap<(u32, usize), Box<ProxyTextEntry>>;

struct Subtitles {
    lookup: Lookup,
    arena: Vec<u8>,
    offsets: HashMap<u32, u32>,
    proxies: Mutex<Proxies>,
    first_hit: AtomicBool,
}

static SUBTITLES: OnceLock<Subtitles> = OnceLock::new();

pub fn install(title_hash: &str, base: usize) {
    let Some(dir) = std::env::var_os("LARP_NATIVE_SUBTITLES") else {
        return;
    };
    if title_hash != "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93" {
        tracing::warn!("subtitles: unsupported title build");
        return;
    }
    let dir = Path::new(&dir);
    let cfg = patch::Config::load_or_default(dir);
    if !cfg.enabled {
        return;
    }
    let (arena, offsets, files) = patch::load_all_tsv_arena(dir, cfg.safe_font);
    if files == 0 || offsets.is_empty() {
        tracing::warn!("subtitles: no translations found");
        return;
    }
    let at = base + LOOKUP_RVA;
    if unsafe { std::slice::from_raw_parts(at as *const u8, LOOKUP_BYTES.len()) } != LOOKUP_BYTES {
        tracing::warn!("subtitles: title text lookup did not match");
        return;
    }
    let entries = offsets.len();
    let lookup = unsafe { std::mem::transmute::<usize, Lookup>(at) };
    if SUBTITLES
        .set(Subtitles {
            lookup,
            arena,
            offsets,
            proxies: Mutex::default(),
            first_hit: AtomicBool::new(false),
        })
        .is_err()
    {
        return;
    }
    match unsafe {
        larp_loader::call_site(
            base + CALL_RVA,
            &CALL_BYTES,
            find_subtitle as *const () as usize,
        )
    } {
        Ok(()) => tracing::info!(entries, files, "subtitles: native Turkish dialogue loaded"),
        Err(e) => tracing::warn!(error = ?e, "subtitles: title call site did not match"),
    }
}

unsafe extern "system" fn find_subtitle(bank: u32, hash: u32) -> *const c_void {
    let Some(state) = SUBTITLES.get() else {
        return std::ptr::null();
    };
    let original = unsafe { (state.lookup)(bank, hash) };
    if original.is_null() {
        return original;
    }
    let Some(&offset) = state.offsets.get(&hash) else {
        return original;
    };
    let mut proxies = state.proxies.lock().unwrap_or_else(|e| e.into_inner());
    let entry = proxies.entry((hash, original as usize)).or_insert_with(|| {
        Box::new(ProxyTextEntry {
            vtable: &PROXY_VTABLE,
            orig: original,
            tr_ptr: unsafe { state.arena.as_ptr().add(offset as usize) },
        })
    });
    (&**entry as *const ProxyTextEntry).cast()
}

#[repr(C)]
struct ProxyVtable {
    slot0: unsafe extern "system" fn(*const ProxyTextEntry, u64) -> u64,
    slot1_get_text: unsafe extern "system" fn(*const ProxyTextEntry, u8, *mut u8) -> u8,
    slot2: unsafe extern "system" fn(*const ProxyTextEntry) -> u64,
    slot3: unsafe extern "system" fn(*const ProxyTextEntry) -> u64,
    slot4: unsafe extern "system" fn(*const ProxyTextEntry) -> u64,
    slot5: unsafe extern "system" fn(*const ProxyTextEntry) -> u64,
    slot6: unsafe extern "system" fn(*const ProxyTextEntry, u64, u64, u64) -> u64,
    slot7: unsafe extern "system" fn(*const ProxyTextEntry, u64, u64, u64) -> u64,
}

#[repr(C)]
struct ProxyTextEntry {
    vtable: *const ProxyVtable,
    orig: *const c_void,
    tr_ptr: *const u8,
}

// SAFETY: `vtable` points to a static Sync table, `orig` is passed through by the title, and `tr_ptr` points into
// `PatchState::_arena` which is immutable for the entire process lifetime inside `OnceLock`.
unsafe impl Send for ProxyTextEntry {}
unsafe impl Sync for ProxyTextEntry {}

static PROXY_VTABLE: ProxyVtable = ProxyVtable {
    slot0: proxy_slot0,
    slot1_get_text: proxy_slot1_get_text,
    slot2: proxy_slot2,
    slot3: proxy_slot3,
    slot4: proxy_slot4,
    slot5: proxy_slot5,
    slot6: proxy_slot6,
    slot7: proxy_slot7,
};

unsafe fn orig_vtable_fn(orig: *const c_void, slot: usize) -> usize {
    // SAFETY: `orig` is a valid C++ object with a vtable pointer at offset 0.
    unsafe {
        let vt = *(orig as *const *const usize);
        *vt.add(slot)
    }
}

unsafe extern "system" fn proxy_slot0(this: *const ProxyTextEntry, a1: u64) -> u64 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void, u64) -> u64 =
            std::mem::transmute(orig_vtable_fn(orig, 0));
        f(orig, a1)
    }
}

unsafe extern "system" fn proxy_slot1_get_text(
    this: *const ProxyTextEntry,
    variant: u8,
    out_buf: *mut u8,
) -> u8 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() || out_buf.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void, u8, *mut u8) -> u8 =
            std::mem::transmute(orig_vtable_fn(orig, 1));
        let ok = f(orig, variant, out_buf);
        if ok != 0 && !(*this).tr_ptr.is_null() {
            // Both `0x0C3F3E0` and `0x375D280` read the null-terminated UTF-8 string at `out_buf + 0x18`.
            *(out_buf.add(0x18) as *mut *const u8) = (*this).tr_ptr;
            if let Some(state) = SUBTITLES.get()
                && !state.first_hit.swap(true, Ordering::Relaxed)
            {
                tracing::info!("subtitles: first Turkish dialogue returned to the title");
            }
        }
        ok
    }
}

unsafe extern "system" fn proxy_slot2(this: *const ProxyTextEntry) -> u64 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void) -> u64 =
            std::mem::transmute(orig_vtable_fn(orig, 2));
        f(orig)
    }
}

unsafe extern "system" fn proxy_slot3(this: *const ProxyTextEntry) -> u64 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void) -> u64 =
            std::mem::transmute(orig_vtable_fn(orig, 3));
        f(orig)
    }
}

unsafe extern "system" fn proxy_slot4(this: *const ProxyTextEntry) -> u64 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void) -> u64 =
            std::mem::transmute(orig_vtable_fn(orig, 4));
        f(orig)
    }
}

unsafe extern "system" fn proxy_slot5(this: *const ProxyTextEntry) -> u64 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void) -> u64 =
            std::mem::transmute(orig_vtable_fn(orig, 5));
        f(orig)
    }
}

unsafe extern "system" fn proxy_slot6(
    this: *const ProxyTextEntry,
    a1: u64,
    a2: u64,
    a3: u64,
) -> u64 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void, u64, u64, u64) -> u64 =
            std::mem::transmute(orig_vtable_fn(orig, 6));
        f(orig, a1, a2, a3)
    }
}

unsafe extern "system" fn proxy_slot7(
    this: *const ProxyTextEntry,
    a1: u64,
    a2: u64,
    a3: u64,
) -> u64 {
    unsafe {
        let orig = (*this).orig;
        if orig.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*const c_void, u64, u64, u64) -> u64 =
            std::mem::transmute(orig_vtable_fn(orig, 7));
        f(orig, a1, a2, a3)
    }
}
