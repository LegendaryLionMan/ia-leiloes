---
name: webapp-qa-validation
description: Testar e distribuir a aplicação web.
---
Em `src/rust/` execute `cargo run --locked --bin projeto -- verify`. Verifique o HTML sem rede e o isolamento da demonstração. Use `cargo run --locked --bin qa -- capture` para a galeria e `cargo run --locked --bin qa -- banner` para o cabeçalho. Reveja as imagens. Registe provas em TESTING.md e problemas por ID em BUG_REPORT.md.
