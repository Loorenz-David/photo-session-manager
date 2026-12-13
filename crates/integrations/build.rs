fn main() {
    #[cfg(target_os = "macos")]
    {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tape_check_Info.plist");
        println!("cargo:rerun-if-changed={}", path.display());
        println!(
            "cargo:rustc-link-arg-bin=psm-tape-check=-Wl,-sectcreate,__TEXT,__info_plist,{}",
            path.display()
        );
    }
}
