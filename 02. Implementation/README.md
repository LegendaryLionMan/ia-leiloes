# Implementação

O pacote Cargo em [src/rust](../src/rust/) produz a aplicação, as ferramentas de manutenção e o módulo do painel. O ficheiro [Cargo.lock](../src/rust/Cargo.lock) fixa as dependências. Consulte o [mapa de módulos](MODULES.md) e o [guia de desenvolvimento](../04.%20Documentation/DEVELOPMENT.md).

## Percurso dos dados

1. `recolher` valida todas as páginas, o total e as referências únicas. Faz até quatro pedidos em simultâneo. Guarda a lista completa antes de pedir as fichas.
2. As fichas válidas são reutilizadas durante 24 horas. O programa grava os resultados em blocos de 48 e repete falhas na recolha seguinte.
3. `servir` lê SQLite numa transação, junta as fichas recentes e a recolha anterior e calcula as comparações. O endereço é `127.0.0.1`.
4. O painel filtra os dados em WebAssembly. As interações no mapa usam os mesmos anúncios que a tabela.
5. `build` cria um HTML com 36 exemplos. Só `--catalogo-local` inclui anúncios pessoais.

O catálogo existente conserva o formato. A primeira escrita numa base anterior cria uma cópia consistente. A leitura funciona mesmo sem a tabela de detalhes.
