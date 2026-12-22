# Colaboração entre assistentes

Comece por [AGENTS.md](../AGENTS.md). O guia de [desenvolvimento](DEVELOPMENT.md) indica as dependências e o percurso de verificação. As reservas são locais e exclusivas. A partir de `src/rust/`, consulte o estado antes de reservar.

```sh
cargo run --locked --bin projeto -- lock --status
cargo run --locked --bin projeto -- lock --owner sessao-01 --note "Rever tipologias"
cargo run --locked --bin projeto -- unlock --owner sessao-01
```

Use um ramo por tarefa. Preserve o trabalho das outras sessões. Não inclua catálogos privados nas capturas, nos testes ou nos anexos. Execute as verificações de [TESTING.md](../03.%20Testing/TESTING.md) e indique as limitações observadas na entrega.
