//! Run the Python wheel tests with their native reference.

#[test]
fn python_number_forms_and_plain_fixtures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("python/check.py").is_file() {
        return;
    }
    let imported = std::process::Command::new("python3")
        .args([
            "-c",
            "import sys; import pyrmathhepspectral; assert 'numpy' not in sys.modules",
        ])
        .env("PYTHONPATH", root.join("python"))
        .current_dir(root)
        .status()
        .expect("check the lazy NumPy import");
    assert!(imported.success());
    let status = std::process::Command::new("python3")
        .args(["-I", "python/check.py"])
        .current_dir(root)
        .status()
        .expect("run the Python binding tests");
    assert!(status.success());
}
