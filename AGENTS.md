# Manutenção do IA Leilões

Leia o [README](README.md), o [manifesto](project-status.json), a [implementação](02.%20Implementation/README.md), a [política de estrutura](docs/STRUCTURE-POLICY.md) e a fase ativa. Use português europeu. Em diagnóstico, reveja o [registo de problemas](03.%20Testing/BUG_REPORT.md). Consulte as [competências](04.%20Documentation/SKILLS.md) e os guias de redação, imagem e terminologia.

## Começar

Instale Rust estável e execute `rustup target add wasm32-unknown-unknown`. Use Chrome, Edge ou Chromium nos testes. Execute os comandos seguintes a partir de `src/rust/`. Em CI ou sem rede acrescente `--offline` a `status` e `doctor`.

```sh
cargo run --locked --bin projeto -- status
cargo run --locked --bin projeto -- doctor
cargo run --locked --bin projeto -- lock --status
cargo run --locked --bin projeto -- hooks
```

Parta de `origin/main` atualizado. Associe requisitos e trabalhe num ramo próprio. Preserve fonte, data, valores desconhecidos e o endereço `127.0.0.1`. Valide mais de cinco páginas e várias regiões. Confira a geografia, unidade e período do INE. Teste o mapa, as zonas sem dados, a ordenação antes da paginação, o teclado na última linha, as fotografias e o motivo de exclusão. Verifique a reposição da vista pelo endereço e a revalidação da API. Separe as medições da fonte, do primeiro pedido e dos seguintes.

## Verificar antes do commit

```sh
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked --bin projeto -- docs
cargo run --locked --bin security -- --offline --fail-on high
cargo run --locked --bin projeto -- verify
```

A verificação inclui o controlo de credenciais, a estrutura, os testes Cargo, os exemplos públicos e o navegador a 360, 768 e 1440 píxeis. Preserve o catálogo pessoal fora do Git. Após alterações visuais, execute `cargo run --locked --bin qa -- capture` e reveja as imagens. Use `qa banner` ao alterar a marca. Atualize os guias, o histórico, as fases e ambas as cópias das competências. Mantenha os apontadores dos outros assistentes curtos.

Ao alterar fluxos, fixe as ações externas pelo identificador completo do commit e mantenha a versão em comentário. Use `$/` nos fluxos locais e `persist-credentials: false` no checkout. Confirme as três análises do CodeQL e a auditoria com rede.

Ao atualizar dependências, confira as versões diretas com `cargo tree --locked --depth 1` e compare o inventário CycloneDX com `Cargo.lock`. Verifique a revalidação HTTP, as capturas e as somas do pacote.

## Publicar

Registe alterações em `[Unreleased]`. Aguarde `merge-ready` e integre por pedido de integração. O fluxo [Release on merge](.github/workflows/auto-release.yml) utiliza [release](src/rust/src/bin/release.rs) e [release.json](tools/release.json) para versionar o pacote Cargo e os recursos. Apenas o fluxo atualiza a versão, integra o pedido de publicação, cria a etiqueta e inicia a distribuição. Siga o [procedimento](05.%20Go-Live/RELEASE.md).

## Módulo partilhado

Antes de alterar a compilação, consulte a [competência de Rust e WebAssembly](.agents/skills/webapp-rust-wasm/SKILL.md). Preserve o contrato do painel e verifique a separação entre o catálogo privado e a demonstração com o mesmo conjunto de dados de ensaio.
