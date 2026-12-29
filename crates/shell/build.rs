//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/haxe.ico")
        .set_manifest_file("res/haxe.manifest")
        .set("ProductName", "HAXE")
        .set("FileDescription", "HAXE")
        .set("CompanyName", "HAXE")
        .set("OriginalFilename", "haxe.exe")
        .set("InternalName", "haxe")
        .set("LegalCopyright", "HAXE, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
