//! Single-threaded C ABI for hosts that run the rules in their own process.
use crate::{Config, Engine, Event};
use serde_json::json;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

pub struct Rules {
    engine: Engine,
    reply: CString,
}

/// The caller supplies a live NUL-terminated JSON configuration. A null return
/// indicates an invalid config. Release a successful handle exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn emo_rules_v1_open(config: *const c_char) -> *mut Rules {
    if config.is_null() {
        return ptr::null_mut();
    }
    let data = unsafe { CStr::from_ptr(config) };
    let Ok(cfg) = serde_json::from_slice::<Config>(data.to_bytes()) else {
        return ptr::null_mut();
    };
    let Ok(engine) = Engine::new(cfg) else {
        return ptr::null_mut();
    };
    Box::into_raw(Box::new(Rules {
        engine,
        reply: CString::default(),
    }))
}

/// Pass a live, exclusively owned handle and a NUL-terminated event. Copy the
/// returned JSON before the next call or close. The library owns the buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn emo_rules_v1_event(
    handle: *mut Rules,
    event: *const c_char,
) -> *const c_char {
    if handle.is_null() || event.is_null() {
        return ptr::null();
    }
    let rules = unsafe { &mut *handle };
    let data = unsafe { CStr::from_ptr(event) };
    let reply = match serde_json::from_slice::<Event>(data.to_bytes()) {
        Ok(e) => match rules.engine.handle(&e) {
            Ok(actions) => json!({"seq":e.seq,"actions":actions}),
            Err(error) => json!({"seq":e.seq,"error":error}),
        },
        Err(error) => json!({"seq":0,"error":error.to_string()}),
    };
    rules.reply = CString::new(reply.to_string()).expect("serialized JSON escapes NUL");
    rules.reply.as_ptr()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn emo_rules_v1_close(handle: *mut Rules) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
