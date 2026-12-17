fn main() {
    if let Ok(target) = std::env::var("TARGET") {
        println!("cargo:rustc-env=OPENDIVE_TARGET={target}");
    }
    tauri_build::build()
}
