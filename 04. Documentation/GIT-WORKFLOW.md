# Trabalho em Git

Atualize a referência remota com `git fetch origin`. Confirme o estado local antes de abrir um ramo a partir de `origin/main`. Use `git switch -c codex/tema origin/main` para trabalho do Codex.

A proteção ativada por `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- hooks` impede o envio direto a main e verifica se a base de um ramo inclui a revisão remota atual. Se houver divergência, integre as mudanças da equipa e volte a testar.

Execute `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- verify`, reveja o diff e crie um commit com os ficheiros da tarefa. Envie o ramo e abra um pedido de integração. A verificação obrigatória chama-se `merge-ready`. Após a integração, sincronize a cópia local com avanço direto. As etiquetas seguem o [procedimento de publicação](../05.%20Go-Live/RELEASE.md).
