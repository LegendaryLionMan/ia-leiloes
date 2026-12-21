# Publicar uma versão

Cada pedido de integração aceite em `main` publica uma versão: menos de 5 pedidos na versão → incremento do último número (`v0.1.0` → `v0.1.1`), 5 ou mais → incremento do número do meio (`v0.1.4` → `v0.2.0`); o primeiro número só muda com aprovação do responsável (Actions → *Release on merge* → Run workflow → `bump: major`).

O fluxo `.github/workflows/auto-release.yml` e `tools/auto_release.py` (do WebApp Boilerplate), configurados em `tools/release.json`, atualizam `project-status.json`, `pyproject.toml`, `src/ia_leiloes/__init__.py`, `tools/branding.json`, `site/index.html` e o README, acrescentam ao histórico a secção `## X.Y.Z · data` com a lista de pedidos, abrem e integram o pedido `release: vX.Y.Z` depois de `merge-ready`, criam a etiqueta e iniciam [Publicar versão](../.github/workflows/release.yml) e Pages. O passo *Só o fluxo de publicação altera a versão* rejeita qualquer pedido que altere a versão, seja qual for o assistente ou a pessoa.

> [!WARNING]
> Only the repository owner should create or enter `RELEASE_TOKEN` on GitHub. Never paste tokens into chats, issues, or tracked files.

Do this once, right after creating the repository on GitHub (it works from a phone browser too).

1. No pedido de integração, descreva a alteração no [histórico](../CHANGELOG.md) sob `## [Unreleased]` e não altere a versão nem crie etiquetas. Rever o texto dos anexos em `tools/release_package.py` quando mudarem.
2. Depois da integração, o fluxo *Release on merge* espera por `merge-ready` no pedido `release: vX.Y.Z`, integra-o, cria a etiqueta anotada no commit da integração e inicia *Publicar versão*, que repete a validação da etiqueta (`auto_release.py check-tag`), a porta de segurança (`security_gate.py --profile webapp --offline --fail-on high --release-version "$TAG" --commit "$SHA" --validate-sbom`), os testes não-visuais (`pytest tests/ -q -m "not browser"`) e executa `gh release create` com o ZIP, o HTML, `SHA256SUMS.txt`, o relatório de segurança e o SBOM CycloneDX.
3. Conferir os anexos, recalcular as somas após transferência e verificar o endereço de Pages. Para corrigir uma versão já publicada, integre outra alteração (nova versão).
4. Se o fluxo falhar (verificação falhada ou conflito), corrija a causa e execute *Release on merge* à mão; uma versão integrada mas sem etiqueta é concluída na execução seguinte. O pedido de versão é aberto com o segredo do repositório `RELEASE_TOKEN` (token de acesso pessoal do responsável, com Contents, Pull requests e Workflows em leitura e escrita), para que as verificações corram como em qualquer pedido; sem ele, o GitHub retém-nas em cada versão até o responsável carregar em *Approve and run workflows*.

```mermaid
flowchart LR
    PR["Pedido integrado em main"] --> Auto["auto-release.yml\natualiza versões e histórico"]
    Auto --> RelPR["Pedido release/vX.Y.Z\nverificações obrigatórias"]
    RelPR --> Tag["Etiqueta vX.Y.Z no commit"]
    Tag --> Gate["release.yml\nverify + security-gate"]
    Gate --> Pub["Publicar GitHub Release\nZIP, HTML, SBOM e atestação"]
```

Resumo do fluxo: após cada pedido integrado em `main`, `auto-release.yml` calcula o incremento SemVer, atualiza os ficheiros e abre `release/vX.Y.Z`; após `merge-ready`, cria a etiqueta e inicia `release.yml`, que valida o commit da etiqueta com `security-gate` antes de publicar o ZIP, HTML, somas SHA-256, relatório de segurança e SBOM.

## Gestão do repositório

Use `python tools/project.py sync-github` quando alterar a descrição, os tópicos ou o endereço de Pages. Requer o GitHub CLI autenticado e o origin correto. Configure Pages com GitHub Actions, habilite a análise de código e exija `merge-ready` nas regras de proteção de main. A demonstração é atualizada com a integração em main.

### Lista de verificação local

- [ ] `python tools/check_documentation.py` (sem erros de ligações, âncoras ou equivalentes de texto)
- [ ] `python tools/project.py doctor --offline`
- [ ] `python tools/project.py verify`
- [ ] `python tools/security_audit.py`
- [ ] `python tools/security_gate.py --profile webapp --offline --fail-on high`
- [ ] `python tools/deps_check.py --profile webapp --offline --markdown`

## Distribuição nativa

Confirmar a versão do Cargo e o ficheiro de bloqueio. Executar o programa Windows x64 fora do projeto sem Python no PATH. Verificar os resumos SHA-256 do executável, do ZIP e do HTML. A demonstração publicada no Pages e no HTML deve conter apenas os 36 anúncios fictícios.
