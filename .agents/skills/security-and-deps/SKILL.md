---
name: security-and-deps
description: Verificar credenciais, dependências Cargo, relatórios de segurança e inventário CycloneDX.
---
A partir de `src/rust/` execute `cargo run --locked --bin security -- --offline --fail-on high`. A inspeção inclui credenciais, caminhos, ficheiros ignorados e fluxos. Nunca reproduza os valores encontrados. A análise completa de CI acrescenta cargo-audit e zizmor. Para exportar o relatório e o inventário use `--out ../../.tmp/SECURITY-REPORT.md --sbom-out ../../.tmp/sbom.cdx.json --validate-sbom`. Reveja as exceções de `.security-ignore.json` com identificador, razão e data limite. Não dispense credenciais ou vulnerabilidades reais.

Use `cargo run --locked --bin deps-check -- --offline --markdown` para consultar a política Cargo. As atualizações automáticas permanecem desativadas por omissão. Consulte `tools/deps-policy.json` e o fluxo `deps-check.yml` antes de ativar pedidos automáticos.

Confirme a matriz de Rust, JavaScript e GitHub Actions em `codeql.yml`. Execute `zizmor --offline .github/workflows` na raiz e confirme a auditoria com rede antes de publicar. A falta de um analisador bloqueia a publicação.

Após uma atualização, confronte `cargo tree --locked --depth 1` com o inventário CycloneDX. Repita `deps-check --markdown` com rede e confirme a versão de cada dependência alterada.
