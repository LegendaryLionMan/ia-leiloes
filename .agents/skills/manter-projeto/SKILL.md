---
name: manter-projeto
description: Verificar o catálogo, a interface e a documentação do IA Leilões.
---
Leia AGENTS.md e a fase ativa. A partir de `src/rust/`, execute `cargo run --locked --bin projeto -- status` e repita com `doctor`. Verifique reservas, paginação, referências, valores em falta, direitos parciais e preços. Use o maior entre o mínimo e o lance. Confirme a unidade, território e período do INE. Compare a mesma recolha com `cargo run --release --locked --bin qa -- medir` após compilar a aplicação. Execute `cargo run --locked --bin projeto -- verify` e siga as restantes verificações de AGENTS.md.
