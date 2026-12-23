# Publicação

Integre por pedido de integração em `main`. Registe as alterações em `[Unreleased]`. A versão de referência está em `src/rust/Cargo.toml` e os outros campos em `tools/release.json`. O comando `release guard --base origin/main` impede alterações manuais à versão.

## Antes da integração

1. Execute a [verificação completa](../04.%20Documentation/DEVELOPMENT.md).
2. Confirme a validação de segurança, as dependências Cargo e a compilação em Linux e Windows.
3. Teste o executável Windows x64 fora da cópia de trabalho.
4. Verifique que a demonstração autónoma contém apenas os 36 exemplos.
5. Confira as análises de Rust, JavaScript e GitHub Actions no CodeQL. Aguarde o resultado de `merge-ready`.

## Automatização

O fluxo [Release on merge](../.github/workflows/auto-release.yml) executa a ferramenta Rust `release`. Com menos de cinco pedidos aumenta o último número. A partir de cinco aumenta o número do meio. Só o responsável autoriza o incremento do primeiro número. O fluxo abre e integra o pedido de versão, cria a etiqueta e inicia a publicação. O Pages só avança depois de o pacote ser validado e publicado.

O fluxo [Publicar versão](../.github/workflows/release.yml) fixa a revisão da etiqueta, executa os testes e compara a revisão analisada pela verificação de segurança. A ferramenta `release package` lê a árvore Git de HEAD, valida o executável de Windows e gera a demonstração e as somas. Para ensaiar localmente em Windows, compile os binários otimizados e execute `src/rust/target/release/release.exe package vX.Y.Z` com a versão da cópia de trabalho.

## Depois da publicação

Confirme os SHA-256 do ZIP, HTML e EXE, a proveniência, o relatório de segurança e o inventário CycloneDX. Compare as versões dos componentes com `src/rust/Cargo.lock` e confira a presença de `src/main.rs` e `web/painel.rs` no pacote Rust. Abra a demonstração pública e confira a versão e os exemplos. Atualize `main` por avanço rápido. Se um passo falhar, consulte os registos do fluxo antes de repetir a publicação. Preserve a etiqueta já distribuída.

## Demonstração verificada

O Pages recebe a etiqueta depois da publicação e obtém o HTML e `SHA256SUMS.txt` da mesma versão. Se o Pages falhar, repita apenas `pages.yml` com a etiqueta verificada. Para repor a demonstração anterior, indique a etiqueta da última versão validada. A variável temporária `HOLD_BOILERPLATE_RELEASE` com valor `true` suspende apenas a criação automática de versões no envio para o ramo principal. Retire-a após a migração.
