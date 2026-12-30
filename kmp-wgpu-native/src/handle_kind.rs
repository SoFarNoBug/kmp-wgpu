//! Distinguish Present Session vs headless Device handles without unsafe casts.

use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleKind {
    Offscreen,
    Present,
}

static KINDS: Mutex<Option<HashMap<u64, HandleKind>>> = Mutex::new(None);

fn with_map<R>(f: impl FnOnce(&mut HashMap<u64, HandleKind>) -> R) -> R {
    let mut guard = KINDS.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Some(HashMap::new());
    }
    f(guard.as_mut().unwrap())
}

pub fn register(handle: u64, kind: HandleKind) {
    if handle == 0 {
        return;
    }
    with_map(|m| {
        m.insert(handle, kind);
    });
}

pub fn unregister(handle: u64) {
    if handle == 0 {
        return;
    }
    with_map(|m| {
        m.remove(&handle);
    });
}

pub fn kind_of(handle: u64) -> Option<HandleKind> {
    if handle == 0 {
        return None;
    }
    with_map(|m| m.get(&handle).copied())
}
