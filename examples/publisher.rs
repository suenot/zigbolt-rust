//! ZigBolt publisher example.
//!
//! Creates an IPC channel and publishes messages to it.
//!
//! Usage:
//!     cargo run --example publisher

use zigbolt::{IpcChannel, version_string};

fn main() {
    println!("ZigBolt version: {}", version_string());

    let channel_name = "/zigbolt-demo";
    let term_length: u32 = 1 << 20; // 1 MiB (unified default across bindings)

    let channel = IpcChannel::create(channel_name, term_length)
        .expect("failed to create IPC channel");

    println!("Publisher: channel '{}' created", channel_name);

    for i in 0u64..10 {
        let payload = format!("hello from Rust #{}", i);
        let msg_type_id: i32 = 1;

        channel
            .publish(payload.as_bytes(), msg_type_id)
            .expect("publish failed");

        println!("Published message {}: {:?}", i, payload);

        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    println!("Publisher: done, channel will be destroyed on drop");
}
