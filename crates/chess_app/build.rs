fn main() {
    #[cfg(target_os = "windows")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/branding/app_icon.ico");
        res.set("ProductName", "Ajedrez Originario");
        res.set(
            "FileDescription",
            "Ajedrez Originario — Mapuche vs Rapa Nui",
        );
        if let Err(err) = res.compile() {
            println!("cargo:warning=No se pudo incrustar el icono de Windows: {err}");
        }
    }
}
