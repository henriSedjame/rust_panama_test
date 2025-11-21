
fn main() {
    // Create C headers with cbindgen
    let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();

    cbindgen::Builder::new()
        .with_crate(crate_dir.clone())
        .with_language(cbindgen::Language::C)
        .generate()
        .unwrap()
        .write_to_file("bindings/lib.h");

    // Create Java interface with JExtract
    let java_project_dir = std::path::Path::new(&crate_dir);

    std::process::Command::new("jextract")
        .current_dir(java_project_dir)
        .arg("--include-dir")
        .arg("bindings/")
        .arg("--output")
        .arg("../java/src/main/java")
        .arg("--target-package")
        .arg("bindings.rust")
        .arg("--include-function")
        .arg("hello")
        .arg("--include-function")
        .arg("build_person")
        .arg("--include-struct")
        .arg("Person")
        .arg("--library")
        .arg(":rust/target/debug/librust_panama_test.dylib")
        .arg("bindings/lib.h")
        .spawn()
        .unwrap().wait().unwrap();
}