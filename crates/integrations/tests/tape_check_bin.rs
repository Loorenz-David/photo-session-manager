//! MT5·C8(a), C8(b): the hardware check binary. Only `--help` is run (no Bluetooth, §3).

#[test]
fn mt5_c8a_help_lists_the_options() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_psm-tape-check"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for flag in ["--device", "--seconds", "--request-memory"] {
        assert!(text.contains(flag), "{flag} missing from:\n{text}");
    }
}

#[test]
#[cfg(target_os = "macos")]
fn mt5_c8b_binary_embeds_the_bluetooth_usage_plist() {
    let bytes = std::fs::read(env!("CARGO_BIN_EXE_psm-tape-check")).unwrap();
    let has = |needle: &[u8]| bytes.windows(needle.len()).any(|w| w == needle);
    // Both are only in the embedded Info.plist (MT5 L19).
    assert!(has(b"<string>com.psm.tape-check</string>"));
    assert!(has(b"<key>NSBluetoothAlwaysUsageDescription</key>"));
}
