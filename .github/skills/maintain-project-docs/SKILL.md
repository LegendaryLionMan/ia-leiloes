---
name: maintain-project-docs
description: Sincronizar guias, competências, identidade visual e processo de publicação.
---
Atualize README, AGENTS, CHANGELOG, documentos das fases e as duas cópias de cada competência na mesma alteração. Mantenha os apontadores dos assistentes breves. Consulte os guias de escrita e de imagem. Em `src/rust/` execute `cargo run --locked --bin projeto -- docs` e reveja as sugestões com `--advisory`. Após alterações visuais execute `cargo run --locked --bin qa -- capture` e reveja a galeria. Regenere o cabeçalho com `qa banner` quando a marca mudar.

Antes de entregar, siga a verificação de AGENTS.md, confirme a limpeza do repositório e registe a alteração em `[Unreleased]`. A revisão começa num ramo próprio. Após `merge-ready`, o fluxo Release on merge trata das versões, etiquetas e publicação. Consulte `05. Go-Live/RELEASE.md`.
