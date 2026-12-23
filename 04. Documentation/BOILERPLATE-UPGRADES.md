# Atualizar a partir dos modelos

Execute `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- upgrade --check` para comparar as versões registadas com as versões publicadas. Use `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- upgrade --plan` para listar as diferenças entre cada revisão de referência e o respetivo ramo principal.

Analise cada mudança aplicável num ramo isolado. Preserve o esquema do catálogo e o idioma. Atualize a origem no manifesto apenas depois de rever a diferença e testar a adaptação. As consultas de atualização são de leitura. O código e as permissões do projeto nunca são substituídos automaticamente.

Para propor uma melhoria comum, retire referências aos anúncios e utilize o modelo de problema «Melhoria reutilizável».

O projeto usa ferramentas Rust próprias. Trate os fluxos e os scripts dos modelos como referências. Preserve os testes, o módulo WebAssembly e a distribuição sem Python ao adaptar alterações.

## Integração do WebApp Boilerplate 2

Compare `src/rust/web/wasm.rs` com `src/wasm.rs` da revisão registada. A compilação e a verificação do módulo são comuns. O armazenamento, a recolha, a geografia, o formato dos dados do navegador e o segundo modelo permanecem locais. A [competência Rust e WebAssembly](../.agents/skills/webapp-rust-wasm/SKILL.md) descreve o ensaio.
