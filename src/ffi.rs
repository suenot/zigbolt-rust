//! Raw FFI declarations for libzigbolt.
//!
//! These map 1:1 to the C-ABI functions exported by the ZigBolt shared library.
//! Prefer the safe wrappers in the parent module instead of calling these directly.

use libc::{c_char, c_void};

/// C callback type for receiving messages during poll.
pub type FragmentHandlerFn =
    unsafe extern "C" fn(data: *const u8, len: u32, msg_type_id: i32);

extern "C" {
    // ── Transport ────────────────────────────────────────────────

    pub fn zigbolt_transport_create(
        term_length: u32,
        use_hugepages: u8,
        pre_fault: u8,
    ) -> *mut c_void;

    pub fn zigbolt_transport_destroy(handle: *mut c_void);

    // ── IPC Channel ──────────────────────────────────────────────

    pub fn zigbolt_ipc_create(
        name: *const c_char,
        term_length: u32,
    ) -> *mut c_void;

    pub fn zigbolt_ipc_open(
        name: *const c_char,
        term_length: u32,
    ) -> *mut c_void;

    pub fn zigbolt_ipc_destroy(handle: *mut c_void);

    // ── Publish / Poll ───────────────────────────────────────────

    pub fn zigbolt_publish(
        handle: *mut c_void,
        data: *const u8,
        len: u32,
        msg_type_id: i32,
    ) -> i32;

    pub fn zigbolt_poll(
        handle: *mut c_void,
        callback: FragmentHandlerFn,
        limit: u32,
    ) -> u32;

    // ── Version ──────────────────────────────────────────────────

    pub fn zigbolt_version_major() -> u32;
    pub fn zigbolt_version_minor() -> u32;
    pub fn zigbolt_version_patch() -> u32;
}
