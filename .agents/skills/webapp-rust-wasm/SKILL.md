---
name: webapp-rust-wasm
description: Validar o painel WebAssembly, o HTML autónomo e a separação da demonstração pública.
---

Compare `src/rust/web/wasm.rs` com `src/wasm.rs` na revisão do WebApp Boilerplate indicada em `project-status.json`. Preserve o formato de dados, a cartografia e a lógica de `painel.rs` deste projeto.

Em `src/rust`, execute `rustup target add wasm32-unknown-unknown`, `cargo test --locked` e `cargo run --locked --bin qa -- test`. Teste filtros, indicadores, mapa e abertura sem rede. A demonstração deve conter só as 36 referências fictícias. Confirme a ausência do identificador de ensaio privado no HTML público. Não use dados pessoais.
