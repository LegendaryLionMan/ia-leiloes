# Publicar uma versão

1. Obter confirmação do responsável para o número SemVer, a integração em main, a etiqueta e a GitHub Release. Por omissão propor o incremento do último número. A primeira publicação é v0.1.0.
2. Sincronizar `project-status.json`, `pyproject.toml`, `src/ia_leiloes/__init__.py`, `tools/branding.json`, `site/index.html`, README e histórico. Rever o texto dos anexos em `tools/release_package.py`. Gerar o banner e a galeria e rever as imagens.
3. Executar `python tools/project.py verify` e `python tools/versao.py v0.1.0`, substituindo o número pela versão aprovada. Após o commit, ensaiar `python tools/release_package.py v0.1.0`. O ZIP usa os ficheiros do commit HEAD. O HTML público usa apenas exemplos.
4. Enviar o ramo de trabalho e integrar por pedido de integração após `merge-ready`. Confirmar o SHA de `origin/main` e as verificações nesse commit. Criar a etiqueta anotada nesse SHA e enviar exclusivamente a etiqueta aprovada.
5. O fluxo [Publicar versão](../.github/workflows/release.yml) repete os testes e executa `gh release create` com o ZIP, o HTML e SHA256SUMS.txt. Conferir os três anexos, recalcular as somas após transferência e verificar o endereço de Pages. Para corrigir uma versão já publicada, criar outra versão.

## Gestão do repositório

Use `python tools/project.py sync-github` quando alterar a descrição, os tópicos ou o endereço de Pages. Requer o GitHub CLI autenticado e o origin correto. Configure Pages com GitHub Actions, habilite a análise de código e exija `merge-ready` nas regras de proteção de main. A demonstração é atualizada com a integração em main.
