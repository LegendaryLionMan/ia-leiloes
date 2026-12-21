# Organização e manutenção

Esta política e [AGENTS.md](../AGENTS.md) concentram as regras do projeto. A raiz contém apenas o ponto de entrada de compatibilidade, os guias, a licença, a configuração e os diretórios identificados em `tests/test_project_hygiene.py`.

| Caminho | Responsabilidade |
|---|---|
| 00 a 05 | Requisitos, planeamento, implementação, testes, documentação e publicação |
| src/ia_leiloes/ | Pacote Python de produção, incluindo análise, coletor, servidor e gerador de HTML |
| site/ | Interface sem compilação, Leaflet com licença própria e cartografia |
| dados/ | Série estatística municipal identificada e datada |
| tools/ | Manutenção, publicação, ensaios e configuração da identidade visual |
| tests/ | Testes unitários, de estrutura e de navegador |
| qa_screenshots/ | Seis vistas de demonstração e a captura do painel local usada no README |
| .agents/skills/ e .github/skills/ | Duas cópias idênticas de cada competência |
| .github/ e .githooks/ | Colaboração, integração contínua e proteção local do ramo principal |
| .tmp/ e dist/ | Base pessoal, ensaios e distribuições geradas, excluídos do Git |

Guarde decisões em PLAN.md e problemas em BUG_REPORT.md. Atualize o documento existente. Mantenha os apontadores dos assistentes breves, sem instruções concorrentes. Não guarde segredos, caminhos pessoais, cópias do projeto, planos duplicados, relatórios avulsos ou capturas temporárias na raiz.

## Código Rust

`src/rust/` contém o manifesto Cargo, o ficheiro Cargo.lock e o código nativo. A pasta gerada `src/rust/target/` fica fora do controlo de versões.
