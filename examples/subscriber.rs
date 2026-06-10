//! ZigBolt subscriber example.
//!
//! Opens an existing IPC channel and polls for messages.
//!
//! Usage:
//!     cargo run --example subscriber

use zigbolt::{IpcChannel, version_string};

fn main() {
    println!("ZigBolt version: {}", version_string());

    let channel_name = "/zigbolt-demo";
    let term_length: u32 = 1 << 20; // 1 MiB (unified default across bindings)

    let channel = IpcChannel::open(channel_name, term_length)
        .expect("failed to open IPC channel (is the publisher running?)");

    println!("Subscriber: channel '{}' opened", channel_name);

    let mut total = 0u64;

    loop {
        let count = channel.poll(
            |data, msg_type_id| {
                let text = std::str::from_utf8(data).unwrap_or("<binary>");
                println!(
                    "Received [type={}] ({} bytes): {}",
                    msg_type_id,
                    data.len(),
                    text,
                );
            },
            10, // poll up to 10 messages per cycle
        );

        total += count as u64;

        if count == 0 {
            // Idle back-off to avoid busy-spinning in this demo.
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        // Exit after receiving some messages (demo only).
        if total >= 10 {
            break;
        }
    }

    println!("Subscriber: received {} messages total, exiting", total);
}
