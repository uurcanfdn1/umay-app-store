fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/umay-market.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();
        if let Ok(program_files) = std::env::var("ProgramFiles(x86)") {
            let sdk_bin = std::path::Path::new(&program_files)
                .join("Windows Kits")
                .join("10")
                .join("bin");
            if let Ok(entries) = std::fs::read_dir(sdk_bin) {
                let mut paths: Vec<_> = entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path().join("x64"))
                    .filter(|dir| dir.join("rc.exe").is_file())
                    .collect();
                paths.sort();
                if let Some(dir) = paths.pop() {
                    resource.set_toolkit_path(dir.to_string_lossy().as_ref());
                }
            }
        }
        resource
            .set("ProductName", "Umay Market")
            .set("FileDescription", "Umay Market - Windows uygulama mağazası")
            .set("OriginalFilename", "Umay Market.exe")
            .set("FileVersion", env!("CARGO_PKG_VERSION"))
            .set("ProductVersion", env!("CARGO_PKG_VERSION"))
            .set_icon("assets/umay-market.ico")
            .compile()
            .expect("Umay Market Windows icon compilation failed");
    }
}
