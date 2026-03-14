//! ZigBolt — Safe Rust bindings for the ultra-low-latency HFT messaging library.
//!
//! This crate provides RAII wrappers around the ZigBolt C-ABI shared library,
//! giving you safe `Transport`, `IpcChannel`, and helper functions for
//! zero-copy, lock-free IPC messaging.

pub mod ffi;

use std::cell::Cell;
use std::ffi::CString;
use std::fmt;

// ---------------------------------------------------------------------------
// Error types
// ---------------------------------------------------------------------------

/// Errors returned by ZigBolt operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A null pointer was returned when creating a resource.
    NullPointer(&'static str),
    /// The supplied name contained an interior NUL byte.
    InvalidName,
    /// `zigbolt_publish` returned a negative error code.
    PublishFailed(i32),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NullPointer(ctx) => write!(f, "zigbolt: null pointer from {}", ctx),
            Error::InvalidName => write!(f, "zigbolt: channel name contains interior NUL"),
            Error::PublishFailed(code) => write!(f, "zigbolt: publish failed (code {})", code),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

// ---------------------------------------------------------------------------
// Transport
// ---------------------------------------------------------------------------

/// RAII wrapper around a ZigBolt transport handle.
///
/// The transport manages the underlying shared-memory region used for
/// lock-free message passing. It is automatically destroyed when dropped.
pub struct Transport {
    handle: *mut libc::c_void,
}

// Safety: the ZigBolt transport handle is thread-safe by design.
unsafe impl Send for Transport {}
unsafe impl Sync for Transport {}

impl Transport {
    /// Create a new transport.
    ///
    /// * `term_length` — size of each term buffer (must be a power of two).
    /// * `use_hugepages` — map memory with huge-page support.
    /// * `pre_fault` — pre-fault all pages on creation.
    pub fn new(term_length: u32, use_hugepages: bool, pre_fault: bool) -> Result<Self> {
        let handle = unsafe {
            ffi::zigbolt_transport_create(
                term_length,
                use_hugepages as u8,
                pre_fault as u8,
            )
        };
        if handle.is_null() {
            return Err(Error::NullPointer("transport_create"));
        }
        Ok(Self { handle })
    }

    /// Return the raw opaque handle (for advanced / FFI use).
    pub fn as_raw(&self) -> *mut libc::c_void {
        self.handle
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        unsafe {
            ffi::zigbolt_transport_destroy(self.handle);
        }
    }
}

// ---------------------------------------------------------------------------
// IpcChannel
// ---------------------------------------------------------------------------

/// RAII wrapper around a ZigBolt IPC channel.
///
/// A channel is either *created* (writer side) or *opened* (reader side).
/// Both share the same underlying shared-memory region identified by name.
pub struct IpcChannel {
    handle: *mut libc::c_void,
}

unsafe impl Send for IpcChannel {}
unsafe impl Sync for IpcChannel {}

impl IpcChannel {
    /// Create a new IPC channel (writer / publisher side).
    pub fn create(name: &str, term_length: u32) -> Result<Self> {
        let c_name = CString::new(name).map_err(|_| Error::InvalidName)?;
        let handle = unsafe { ffi::zigbolt_ipc_create(c_name.as_ptr(), term_length) };
        if handle.is_null() {
            return Err(Error::NullPointer("ipc_create"));
        }
        Ok(Self { handle })
    }

    /// Open an existing IPC channel (reader / subscriber side).
    pub fn open(name: &str, term_length: u32) -> Result<Self> {
        let c_name = CString::new(name).map_err(|_| Error::InvalidName)?;
        let handle = unsafe { ffi::zigbolt_ipc_open(c_name.as_ptr(), term_length) };
        if handle.is_null() {
            return Err(Error::NullPointer("ipc_open"));
        }
        Ok(Self { handle })
    }

    /// Publish a message on this channel.
    ///
    /// * `data` — raw message bytes.
    /// * `msg_type_id` — application-defined message type tag.
    pub fn publish(&self, data: &[u8], msg_type_id: i32) -> Result<()> {
        let rc = unsafe {
            ffi::zigbolt_publish(
                self.handle,
                data.as_ptr(),
                data.len() as u32,
                msg_type_id,
            )
        };
        if rc < 0 {
            return Err(Error::PublishFailed(rc));
        }
        Ok(())
    }

    /// Poll for available messages, invoking `handler` for each one.
    ///
    /// Returns the number of messages delivered.
    ///
    /// * `limit` — maximum number of messages to read in this poll cycle.
    pub fn poll<F>(&self, mut handler: F, limit: u32) -> u32
    where
        F: FnMut(&[u8], i32),
    {
        // We use a module-level thread-local to smuggle the closure pointer
        // into the extern "C" trampoline, since C callbacks cannot capture state.
        // Safety: handler_ptr is only used during the synchronous ffi::zigbolt_poll
        // call below and cleared immediately after, so 'static is not actually required.
        let handler_ptr: *mut dyn FnMut(&[u8], i32) =
            unsafe { std::mem::transmute(&mut handler as *mut dyn FnMut(&[u8], i32)) };
        set_poll_handler(handler_ptr);

        let count = unsafe { ffi::zigbolt_poll(self.handle, poll_trampoline, limit) };

        clear_poll_handler();
        count
    }

    /// Return the raw opaque handle (for advanced / FFI use).
    pub fn as_raw(&self) -> *mut libc::c_void {
        self.handle
    }
}

// Module-level thread-local and trampoline for poll callbacks.
thread_local! {
    static POLL_HANDLER: Cell<Option<*mut dyn FnMut(&[u8], i32)>> = const { Cell::new(None) };
}

fn set_poll_handler(ptr: *mut dyn FnMut(&[u8], i32)) {
    POLL_HANDLER.with(|cell| cell.set(Some(ptr)));
}

fn clear_poll_handler() {
    POLL_HANDLER.with(|cell| cell.set(None));
}

unsafe extern "C" fn poll_trampoline(data: *const u8, len: u32, msg_type_id: i32) {
    POLL_HANDLER.with(|cell| {
        if let Some(h) = cell.get() {
            let slice = unsafe { std::slice::from_raw_parts(data, len as usize) };
            unsafe { (*h)(slice, msg_type_id) };
        }
    });
}

impl Drop for IpcChannel {
    fn drop(&mut self) {
        unsafe {
            ffi::zigbolt_ipc_destroy(self.handle);
        }
    }
}

// ---------------------------------------------------------------------------
// Version helpers
// ---------------------------------------------------------------------------

/// Return the ZigBolt library version as `(major, minor, patch)`.
pub fn version() -> (u32, u32, u32) {
    unsafe {
        (
            ffi::zigbolt_version_major(),
            ffi::zigbolt_version_minor(),
            ffi::zigbolt_version_patch(),
        )
    }
}

/// Return the ZigBolt library version as a formatted string (e.g. `"0.1.0"`).
pub fn version_string() -> String {
    let (major, minor, patch) = version();
    format!("{}.{}.{}", major, minor, patch)
}

// ---------------------------------------------------------------------------
// Convenience re-exports
// ---------------------------------------------------------------------------

/// Publish helper that works with a raw handle (for one-shot scripts).
pub fn publish(channel: &IpcChannel, data: &[u8], msg_type_id: i32) -> Result<()> {
    channel.publish(data, msg_type_id)
}

/// Poll helper that works with a raw handle.
pub fn poll<F>(channel: &IpcChannel, handler: F, limit: u32) -> u32
where
    F: FnMut(&[u8], i32),
{
    channel.poll(handler, limit)
}
