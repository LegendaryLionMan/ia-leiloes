# Organização e manutenção

Esta política e [AGENTS.md](../AGENTS.md) concentram as regras do projeto. A ferramenta [projeto](../src/rust/src/bin/projeto.rs) verifica a estrutura, as competências e as referências.

| Caminho | Responsabilidade |
|---|---|
| 00 a 05 | Requisitos, plano, implementação, testes, documentação e publicação |
| src/rust/src/ | Biblioteca, executável local e ferramentas em `bin/` |
| src/rust/web/ | Código Rust do módulo WebAssembly |
| src/rust/tests/ | Ensaios de integração da aplicação e de SQLite |
| site/ | Interface, integração do navegador, Leaflet e cartografia |
| dados/ | Série municipal identificada e datada |
| tools/ | Configuração da distribuição, política de dependências e modelo do cabeçalho |
| qa_screenshots/ | Seis exemplos e captura do painel |
| .agents/skills/ e .github/skills/ | Cópias idênticas das competências |
| .github/ e .githooks/ | Integração contínua e proteção dos ramos |
| .tmp/, dist/ e src/rust/target/ | Catálogo, ensaios e resultados gerados fora do Git |

Mantenha `Cargo.lock` no Git. Guarde decisões em PLAN.md e problemas em BUG_REPORT.md. Evite segredos, caminhos pessoais, cópias do projeto, planos duplicados e ficheiros temporários na raiz.
