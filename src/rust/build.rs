use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=web/painel.rs");
    println!("cargo:rerun-if-changed=../../site/app.js");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let wasm = out.join("painel.wasm");
    let status = Command::new(env::var_os("RUSTC").unwrap())
        .args([
            "--edition=2024",
            "--target=wasm32-unknown-unknown",
            "--crate-type=cdylib",
            "-Copt-level=z",
            "-Cpanic=abort",
            "-Cstrip=symbols",
            "web/painel.rs",
            "-o",
        ])
        .arg(&wasm)
        .status()
        .expect("rustc");
    assert!(
        status.success(),
        "Para compilar o painel, execute rustup target add wasm32-unknown-unknown"
    );
    let js = fs::read_to_string("../../site/app.js").unwrap();
    let data = fs::read(wasm).unwrap();
    // O mesmo módulo serve o painel HTTP e a exportação em ficheiro único.
    let bytes = data.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
    assert_eq!(js.matches("/* PAINEL_WASM */").count(), 1);
    fs::write(out.join("app.js"), js.replace("/* PAINEL_WASM */", &bytes)).unwrap();
}
