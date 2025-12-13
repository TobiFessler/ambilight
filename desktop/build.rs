// build.rs
// Compile Objective-C wrapper for ScreenCaptureKit

fn main() {
    println!("cargo:rerun-if-changed=src/capture/objc/SCKCapture.h");
    println!("cargo:rerun-if-changed=src/capture/objc/SCKCapture.m");

    // Only build on macOS
    if cfg!(target_os = "macos") {
        // Compile Objective-C wrapper
        cc::Build::new()
            .file("src/capture/objc/SCKCapture.m")
            .flag("-fobjc-arc") // Enable ARC
            .compile("SCKCapture");

        // Link required frameworks
        println!("cargo:rustc-link-lib=framework=ScreenCaptureKit");
        println!("cargo:rustc-link-lib=framework=CoreMedia");
        println!("cargo:rustc-link-lib=framework=CoreVideo");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=CoreGraphics"); // Required for CGColorCreateGenericRGB
    } else {
        println!("cargo:warning=ScreenCaptureKit only available on macOS, skipping Objective-C compilation");
    }

    // Optional: Generate bindings for IDE support
    // Uncomment if you want auto-generated bindings
    /*
    #[cfg(target_os = "macos")]
    {
        let bindings = bindgen::Builder::default()
            .header("src/capture/objc/SCKCapture.h")
            .parse_callbacks(Box::new(bindgen::CargoCallbacks))
            .generate()
            .expect("Unable to generate bindings");

        let out_path = std::path::PathBuf::from(env::var("OUT_DIR").unwrap());
        bindings
            .write_to_file(out_path.join("sck_bindings.rs"))
            .expect("Couldn't write bindings!");
    }
    */
}
