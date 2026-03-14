# zigbolt-rust

Safe Rust FFI bindings for the [ZigBolt](https://github.com/suenot/zigbolt) ultra-low-latency HFT messaging library.

ZigBolt provides lock-free, zero-copy IPC via shared memory, designed for
latency-sensitive workloads such as high-frequency trading.

## Features

- RAII wrappers (`Transport`, `IpcChannel`) with automatic cleanup via `Drop`
- Safe `publish()` and `poll()` with idiomatic Rust closures
- Proper `Result`-based error handling
- Zero unsafe code in user-facing API

## Prerequisites

Build the ZigBolt shared library first:

```bash
cd ../zigbolt
zig build -Doptimize=ReleaseFast
# Produces zig-out/lib/libzigbolt.{so,dylib}
```

## Build

```bash
cargo build
```

By default the build script looks for `libzigbolt` in `../zigbolt/zig-out/lib/`.
Override this with the `ZIGBOLT_LIB_DIR` environment variable:

```bash
ZIGBOLT_LIB_DIR=/usr/local/lib cargo build
```

## Usage

```rust
use zigbolt::{IpcChannel, version_string};

fn main() {
    println!("ZigBolt {}", version_string());

    // Publisher side
    let pub_ch = IpcChannel::create("/my-channel", 64 * 1024).unwrap();
    pub_ch.publish(b"hello", 1).unwrap();

    // Subscriber side (in another process)
    let sub_ch = IpcChannel::open("/my-channel", 64 * 1024).unwrap();
    sub_ch.poll(|data, msg_type_id| {
        println!("got {} bytes, type={}", data.len(), msg_type_id);
    }, 10);
}
```

## Examples

```bash
# Terminal 1
cargo run --example publisher

# Terminal 2
cargo run --example subscriber
```

## Runtime

Make sure `libzigbolt.{so,dylib}` is on your library search path at runtime:

```bash
# Linux
export LD_LIBRARY_PATH=../zigbolt/zig-out/lib:$LD_LIBRARY_PATH

# macOS
export DYLD_LIBRARY_PATH=../zigbolt/zig-out/lib:$DYLD_LIBRARY_PATH
```

## License

MIT
