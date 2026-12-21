# Estrutura do projeto

Consulte a [política canónica de organização](../docs/STRUCTURE-POLICY.md) e as [instruções de manutenção](../AGENTS.md). Esta referência conserva o percurso comum aos dois modelos.

Documentação e verificação de qualidade incluídas em `04. Documentation/`:
- `WRITING-GUIDE.md`, `VISUAL-GUIDE.md`, `GLOSSARY.md` — regras de clareza técnica, acessibilidade visual e glossário canónico.
- `HARNESS-RULES.md`, `BOILERPLATE-UPGRADES.md`, `SKILLS.md`, `TECHNICAL.md`, `USER_MANUAL.md`, `DEVELOPMENT.md`, `GIT-WORKFLOW.md`, `header-banner.png`.
- `tools/check_documentation.py` + `tests/test_documentation.py` — verificação bloqueante de ligações, âncoras, equivalentes de texto para imagens/`<svg>`/Mermaid e ausência de CDNs externos; `--advisory` para sugestões de legibilidade.

Mantenha `.agents/skills/` e `.github/skills/` idênticas byte a byte e a raiz do repositório limpa (sem ficheiros temporários, registos ou duplicados).

## Código Rust

`src/rust/` contém o manifesto Cargo, o ficheiro Cargo.lock e o código nativo. A pasta gerada `src/rust/target/` fica fora do controlo de versões.
