fn main() {
    // The vendored NIF dependency pulls in intel_tex_2's native C++ objects.
    // Standalone test binaries need the runtime even without the full converter.
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("linux") => println!("cargo:rustc-link-lib=stdc++"),
        Ok("macos") => println!("cargo:rustc-link-lib=c++"),
        _ => {}
    }
}
