---
name: manter-projeto
description: Verificar o catálogo, a interface e a documentação do IA Leilões.
---
Ler AGENTS.md, o manifesto e o documento da fase atual. Executar python tools/project.py status e doctor. Consultar o registo de problemas. Respeitar reservas e o fluxo de integração. Verificar a paginação completa da fonte, o destino dos anúncios, os cabeçalhos por teclado, os valores em falta no fim e a exclusão de direitos parciais. O preço de comparação é o maior entre o mínimo e o lance. Conferir a geografia, a unidade e o período do INE. Medir com python tools/medir_painel.py sobre a mesma recolha. Atualizar os documentos e executar python tools/project.py verify antes de entregar.

## Verificação de Rust

Em `src/rust/`, execute `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` e `cargo test --locked`. Compile em modo release e defina `IA_LEILOES_BIN` para testar a interface com o executável. Mantenha a recolha pessoal fora da demonstração pública.
