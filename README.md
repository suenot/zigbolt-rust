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
Override this with the `ZIGBOLT_LIB_PATH` environment variable (shared by all
ZigBolt bindings; it may be the library file itself or the directory
containing it):

```bash
ZIGBOLT_LIB_PATH=/usr/local/lib cargo build
```

The build script also embeds an rpath to the resolved library directory, so
binaries, examples and tests run without `LD_LIBRARY_PATH` /
`DYLD_LIBRARY_PATH`.

## Usage

```rust
use zigbolt::{IpcChannel, version_string};

fn main() {
    println!("ZigBolt {}", version_string());

    // Publisher side
    let pub_ch = IpcChannel::create("/my-channel", 1 << 20).unwrap();
    pub_ch.publish(b"hello", 1).unwrap();

    // Subscriber side (in another process)
    let sub_ch = IpcChannel::open("/my-channel", 1 << 20).unwrap();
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

Binaries built by this crate carry an rpath to the library directory used at
build time, so no extra setup is needed. If you relocate the library, either
rebuild with `ZIGBOLT_LIB_PATH` pointing at the new location or fall back to
the loader path:

```bash
# Linux
export LD_LIBRARY_PATH=../zigbolt/zig-out/lib:$LD_LIBRARY_PATH

# macOS
export DYLD_LIBRARY_PATH=../zigbolt/zig-out/lib:$DYLD_LIBRARY_PATH
```

## License

MIT
