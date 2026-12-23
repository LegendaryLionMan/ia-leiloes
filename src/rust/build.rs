// O módulo partilhado é copiado da revisão fixada no manifesto do projeto.
#[path = "web/wasm.rs"]
mod wasm;

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() -> std::io::Result<()> {
    for input in ["web/painel.rs", "web/wasm.rs", "../../site/app.js"] {
        println!("cargo:rerun-if-changed={input}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let data = wasm::compile(Path::new("web/painel.rs"), &out.join("painel.wasm"))?;
    let js = fs::read_to_string("../../site/app.js")?;
    let bytes = data.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
    fs::write(
        out.join("app.js"),
        wasm::inject(&js, "/* PAINEL_WASM */", &bytes)?,
    )
}
