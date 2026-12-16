// Embeds res/app.rc (Windows manifest: per-monitor DPI v2, long paths; the
// app icon).
fn main() {
    pack_languages();
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.manifest");
    println!("cargo:rerun-if-changed=res/pixelperch.ico");
    // Its DLLs come from System32 only: the setup runs in the downloads
    // folder, where anyone's DLL may lie, and asks for an administrator.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    let rc = if std::env::var_os("CARGO_FEATURE_STORE").is_some() { store_resources() } else { "res/app.rc".into() };
    embed_resource::compile(rc, embed_resource::NONE)
        .manifest_required()
        .expect("failed to compile res/app.rc");
}

/// The Store's package gives the app its identity, so its manifest names no
/// other package.
fn store_resources() -> std::path::PathBuf {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let here = std::env::current_dir().expect("the project's folder");
    let manifest = std::fs::read_to_string("res/app.manifest").expect("app.manifest");
    let kept: Vec<&str> = manifest.lines().filter(|l| !l.trim_start().starts_with("<msix ")).collect();
    assert_eq!(kept.len() + 1, manifest.lines().count(), "one <msix> line");
    std::fs::write(out.join("store.manifest"), kept.join("\n")).expect("store.manifest");
    let path = |p: std::path::PathBuf| p.display().to_string().replace('\\', "/");
    let rc = format!("1 24 \"{}\"\n1 ICON \"{}\"\n", path(out.join("store.manifest")), path(here.join("res/pixelperch.ico")));
    std::fs::write(out.join("store.rc"), rc).expect("store.rc");
    out.join("store.rc")
}

/// Packs the translations with Windows' own compression; src/i18n/pack.rs
/// unpacks them.
fn pack_languages() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    println!("cargo:rerun-if-changed=src/i18n/lang");
    for file in std::fs::read_dir("src/i18n/lang").expect("the languages") {
        let file = file.expect("a language").path();
        println!("cargo:rerun-if-changed={}", file.display());
        let text = std::fs::read(&file).expect("a language");
        let name = file.with_extension("packed");
        std::fs::write(out.join(name.file_name().expect("its name")), pack(&text)).expect("a packed language");
    }
}

#[link(name = "cabinet", kind = "raw-dylib")]
unsafe extern "system" {
    fn CreateCompressor(algorithm: u32, allocation: *const std::ffi::c_void, handle: *mut isize) -> i32;
    fn Compress(handle: isize, data: *const u8, size: usize, out: *mut u8, room: usize, written: *mut usize) -> i32;
    fn CloseCompressor(handle: isize) -> i32;
}

fn pack(data: &[u8]) -> Vec<u8> {
    const LZMS: u32 = 5;
    let (mut handle, mut size) = (0isize, 0usize);
    let mut out = vec![0u8; data.len() + 4096];
    unsafe {
        assert!(CreateCompressor(LZMS, std::ptr::null(), &mut handle) != 0, "Windows' compression");
        assert!(Compress(handle, data.as_ptr(), data.len(), out.as_mut_ptr(), out.len(), &mut size) != 0, "packing a language");
        CloseCompressor(handle);
    }
    out.truncate(size);
    out
}
