fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico").set("ProductName", "Calculatrice").set("FileDescription", "Calculatrice");
        res.compile().expect("impossible d'intégrer l'icône");
    }
}
