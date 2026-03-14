use std::env;

fn main() {
    // Allow overriding the library search path via ZIGBOLT_LIB_DIR
    if let Ok(lib_dir) = env::var("ZIGBOLT_LIB_DIR") {
        println!("cargo:rustc-link-search=native={}", lib_dir);
    } else {
        // Default: look in the sibling zigbolt project's output directory
        let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
        let default_path = format!("{}/../zigbolt/zig-out/lib", manifest_dir);
        println!("cargo:rustc-link-search=native={}", default_path);
    }

    println!("cargo:rustc-link-lib=dylib=zigbolt");
    println!("cargo:rerun-if-env-changed=ZIGBOLT_LIB_DIR");
}
