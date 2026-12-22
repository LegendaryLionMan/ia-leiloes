pub mod analise;
pub mod catalogo;
pub mod exportar;
pub mod fonte;
#[cfg(test)]
#[path = "../web/painel.rs"]
mod painel;
pub mod servidor;

/// Hexadecimal minúsculo com dois caracteres por byte, incluindo zeros iniciais.
pub fn hexadecimal(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut texto = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(texto, "{byte:02x}").expect("escrever numa String");
    }
    texto
}
