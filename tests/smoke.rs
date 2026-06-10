//! End-to-end smoke tests against the real libzigbolt shared library.
//!
//! These tests link against and load the actual ZigBolt core, so they
//! exercise the full FFI path: create / open / publish / poll / version.
//!
//! Note: macOS limits POSIX shm names to ~31 chars, so keep names short.

use zigbolt::IpcChannel;

const TERM_LENGTH: u32 = 1 << 20; // 1 MiB — unified default across bindings

fn unique_name(tag: &str) -> String {
    format!("/zb-rs-{}-{}", tag, std::process::id() % 100_000)
}

#[test]
fn version_matches_core() {
    assert_eq!(zigbolt::version(), (0, 2, 1));
    assert_eq!(zigbolt::version_string(), "0.2.1");
}

#[test]
fn ipc_publish_poll_roundtrip() {
    let name = unique_name("rt");

    let producer = IpcChannel::create(&name, TERM_LENGTH).expect("create channel");
    let consumer = IpcChannel::open(&name, TERM_LENGTH).expect("open channel");

    producer.publish(b"hello-from-rust", 7).expect("publish");

    let mut got: Vec<(Vec<u8>, i32)> = Vec::new();
    for _ in 0..100 {
        consumer.poll(|data, ty| got.push((data.to_vec(), ty)), 16);
        if !got.is_empty() {
            break;
        }
    }

    assert_eq!(got.len(), 1, "expected exactly one message");
    assert_eq!(got[0].0, b"hello-from-rust");
    assert_eq!(got[0].1, 7);
}

#[test]
fn nested_poll_does_not_clobber_outer_handler() {
    let name_a = unique_name("na");
    let name_b = unique_name("nb");

    let pub_a = IpcChannel::create(&name_a, TERM_LENGTH).unwrap();
    let sub_a = IpcChannel::open(&name_a, TERM_LENGTH).unwrap();
    let pub_b = IpcChannel::create(&name_b, TERM_LENGTH).unwrap();
    let sub_b = IpcChannel::open(&name_b, TERM_LENGTH).unwrap();

    pub_a.publish(b"outer-1", 1).unwrap();
    pub_a.publish(b"outer-2", 1).unwrap();
    pub_b.publish(b"inner", 2).unwrap();

    let mut outer: Vec<Vec<u8>> = Vec::new();
    let mut inner: Vec<Vec<u8>> = Vec::new();

    // Poll channel A; from inside the handler, poll channel B. With the
    // old clear-on-exit TLS logic the inner poll would wipe the outer
    // handler and outer-2 would be silently dropped.
    for _ in 0..100 {
        sub_a.poll(
            |data, _| {
                outer.push(data.to_vec());
                sub_b.poll(|d, _| inner.push(d.to_vec()), 16);
            },
            16,
        );
        if outer.len() >= 2 {
            break;
        }
    }

    assert_eq!(outer, vec![b"outer-1".to_vec(), b"outer-2".to_vec()]);
    assert_eq!(inner, vec![b"inner".to_vec()]);
}

#[test]
fn handler_panic_is_caught_and_rethrown() {
    let name = unique_name("pn");

    let producer = IpcChannel::create(&name, TERM_LENGTH).unwrap();
    let consumer = IpcChannel::open(&name, TERM_LENGTH).unwrap();
    producer.publish(b"boom", 1).unwrap();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for _ in 0..100 {
            consumer.poll(|_, _| panic!("handler exploded"), 16);
        }
    }));
    assert!(result.is_err(), "the handler panic must be re-raised by poll");
}
