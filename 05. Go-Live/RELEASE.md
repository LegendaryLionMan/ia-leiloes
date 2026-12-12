# Publicar uma versão

Cada pedido de integração aceite em `main` publica uma versão: menos de 5 pedidos na versão → incremento do último número (`v0.1.0` → `v0.1.1`), 5 ou mais → incremento do número do meio (`v0.1.4` → `v0.2.0`); o primeiro número só muda com aprovação do responsável (Actions → *Release on merge* → Run workflow → `bump: major`).

O fluxo `.github/workflows/auto-release.yml` e `tools/auto_release.py` (do WebApp Boilerplate), configurados em `tools/release.json`, atualizam `project-status.json`, `pyproject.toml`, `src/ia_leiloes/__init__.py`, `tools/branding.json`, `site/index.html` e o README, acrescentam ao histórico a secção `## X.Y.Z · data` com a lista de pedidos, abrem e integram o pedido `release: vX.Y.Z` depois de `merge-ready`, criam a etiqueta e iniciam [Publicar versão](../.github/workflows/release.yml) e Pages. O passo *Só o fluxo de publicação altera a versão* rejeita qualquer pedido que altere a versão, seja qual for o assistente ou a pessoa.

1. No pedido de integração, descreva a alteração no [histórico](../CHANGELOG.md) e não altere a versão nem crie etiquetas. Rever o texto dos anexos em `tools/release_package.py` quando mudarem.
2. Depois da integração, o fluxo *Release on merge* inicia `merge-ready` no pedido `release: vX.Y.Z`, integra-o, cria a etiqueta anotada no commit da integração e inicia *Publicar versão*, que repete os testes e executa `gh release create` com o ZIP, o HTML e SHA256SUMS.txt.
3. Conferir os três anexos, recalcular as somas após transferência e verificar o endereço de Pages. Para corrigir uma versão já publicada, integre outra alteração (nova versão).
4. Se o fluxo falhar (verificação falhada ou conflito), corrija a causa e execute *Release on merge* à mão; uma versão integrada mas sem etiqueta é concluída na execução seguinte. Na primeira versão, o GitHub retém as execuções do bot do Actions até o responsável as aprovar uma vez.

## Gestão do repositório

Use `python tools/project.py sync-github` quando alterar a descrição, os tópicos ou o endereço de Pages. Requer o GitHub CLI autenticado e o origin correto. Configure Pages com GitHub Actions, habilite a análise de código e exija `merge-ready` nas regras de proteção de main. A demonstração é atualizada com a integração em main.
