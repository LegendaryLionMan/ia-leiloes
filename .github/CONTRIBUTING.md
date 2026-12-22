# Contribuir para o IA Leilões

Leia o [guia de desenvolvimento](../04.%20Documentation/DEVELOPMENT.md) e as [regras de colaboração](../AGENTS.md). Verifique as tarefas abertas antes de criar uma nova. Proponha uma alteração por ramo, associe o requisito afetado e descreva como reproduzir o resultado.

Use exemplos fictícios em testes e capturas. Mantenha as datas, a identificação da fonte e a distinção entre um valor ausente e zero. Execute `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- verify`. Para alterações visuais, reveja a galeria gerada por `cargo run --locked --manifest-path src/rust/Cargo.toml --bin qa -- capture`. Submeta um pedido de integração para `main` e aguarde a verificação `merge-ready`.
