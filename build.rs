fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Wrap the existing 256 px PNG in a single-entry Windows icon.
        let icon = "apple/Assets.xcassets/AppIcon.appiconset/Mac-256@1x.png";
        println!("cargo:rerun-if-changed={icon}");
        let png = std::fs::read(icon).unwrap();
        let mut ico = vec![0u8, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend(22u32.to_le_bytes());
        ico.extend(png);
        let path =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("lantern.ico");
        std::fs::write(&path, ico).unwrap();
        winresource::WindowsResource::new()
            .set_icon(path.to_str().unwrap())
            .set("FileDescription", "Eldiron: First Light")
            .set("ProductName", "Eldiron: First Light")
            .compile()
            .unwrap();
    }
}
