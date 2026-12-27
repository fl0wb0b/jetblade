//! Gibt der Windows-Datei Symbol und Namen.
fn main() {
    println!("cargo:rerun-if-changed=paket/symbol.ico");
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("paket/symbol.ico").set("ProductName", "Jetblade").set("FileDescription", "Jetblade");
        r.compile().expect("Symbol einbauen");
    }
}
