use std::env;
use std::path::PathBuf;

fn main() {
    // Resolve the directory containing libzigbolt.
    //
    // `ZIGBOLT_LIB_PATH` is the env var shared by all ZigBolt bindings:
    // it may point at the library file itself or at the directory that
    // contains it. Default: the sibling zigbolt checkout's build output.
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let lib_dir: PathBuf = match env::var("ZIGBOLT_LIB_PATH") {
        Ok(p) => {
            let p = PathBuf::from(p);
            if p.is_file() {
                p.parent().map(PathBuf::from).unwrap_or(p)
            } else {
                p
            }
        }
        Err(_) => PathBuf::from(manifest_dir).join("../zigbolt/zig-out/lib"),
    };

    // Use an absolute path so the rpath baked into binaries stays valid
    // regardless of the working directory at run time.
    let lib_dir = lib_dir.canonicalize().unwrap_or(lib_dir);
    let lib_dir = lib_dir.display();

    println!("cargo:rustc-link-search=native={}", lib_dir);
    // Embed an rpath so binaries/examples/tests run without
    // DYLD_LIBRARY_PATH / LD_LIBRARY_PATH.
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_dir);
    println!("cargo:rustc-link-lib=dylib=zigbolt");
    println!("cargo:rerun-if-env-changed=ZIGBOLT_LIB_PATH");
}
