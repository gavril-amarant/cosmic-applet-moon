fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let ico_path = out_dir.join("app-icon.ico");

        let img = image::open("../assets/icons/moon-6.png")
            .expect("failed to open ../assets/icons/moon-6.png");
        img.save_with_format(&ico_path, image::ImageFormat::Ico)
            .expect("failed to encode app-icon.ico");

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().unwrap());
        res.set("ProductName", "Moon Phase");
        res.set("FileDescription", "Moon Phase & Horizon Times");
        res.compile().expect("failed to compile Windows resources");
    }
}
