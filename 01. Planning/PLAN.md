# Plano de evolução

## Primeira fase da migração, concluída em v0.1.5

Esta secção conserva o plano da primeira fase para comparação. Para o trabalho atual consulte a [segunda fase](#segunda-fase-da-migração-rust-01) e o [guia de desenvolvimento](../04.%20Documentation/DEVELOPMENT.md).

**Objetivo.** Distribuir o IA Leilões num executável que funcione em Windows sem instalar Python. Usar a versão 0.1.4 (`50ba4b1`) como referência durante a migração. A primeira entrega serve o painel a partir de uma cópia do catálogo, em modo de leitura.

O âmbito inclui os comandos, a recolha, a análise, o acesso a SQLite, o servidor local e a exportação de HTML. O navegador continua a executar os ficheiros de `site/`. Manter em Python os testes de referência e as ferramentas de manutenção. Estas incluem a preparação da cartografia e a atualização da série do INE.

### Organização proposta

Criar um pacote Cargo em `src/rust/`, ao lado de `src/ia_leiloes/`. Separar a lógica de comparação do acesso a ficheiros, à rede e ao relógio. A biblioteca expõe a lógica de negócio e o executável `ia-leiloes` trata dos comandos.

| Componente | Escolha inicial | Como validar |
|---|---|---|
| Argumentos e dados | `clap`, `serde` e `serde_json` | Preservar opções, acentos, campos ausentes e valores nulos. |
| Catálogo | `rusqlite` com SQLite incorporado | Ler bases criadas pelo Python, incluindo bases sem a tabela `detalhes`. |
| Servidor e recolha | `axum`, `tokio` e `reqwest` | Limitar o servidor a `127.0.0.1` e a recolha a quatro pedidos em simultâneo. |
| Recursos | Incluir a interface, o Leaflet, a licença, a cartografia e as medianas no executável | Abrir o painel fora da pasta do projeto. Validar a atualização da série local e a invalidação da memória intermédia. |

### Preparação do projeto

Na máquina de desenvolvimento, confirmar a disponibilidade de `rustc`, `cargo` e do editor de ligações para Windows. Usar a versão estável de Rust. Guardar o ficheiro `Cargo.lock` no Git e excluir os resultados de compilação. Acrescentar à integração contínua a formatação, o Clippy, os testes Rust e uma compilação otimizada em Windows. Manter a verificação Python até ao fim da transição.

### Etapas e critérios de aceitação

#### 1. Fixar a referência

- Preparar casos sintéticos com os testes de [catálogo](../src/rust/tests/catalogo.rs) e [análise](../src/rust/src/analise.rs).
- Incluir uma base vazia, duas recolhas sucessivas, fichas expiradas e valores desconhecidos.
- Executar os dois programas com os mesmos dados e o mesmo instante de referência.
- Comparar o JSON interpretado por referência, incluindo a ordem das listas e os motivos de exclusão.

#### 2. Servir o painel em modo de leitura (GEO-01, INV-01, TAB-01)

- Implementar `status`, `doctor`, `--version` e `servir` com os nomes alternativos `serve` e `--porta`/`--port`.
- Abrir a cópia da base em modo de leitura.
- Servir `/api/catalogo`, `/api/zonas` e os recursos locais em `127.0.0.1:8765`.
- Validar gzip, ETag, HTTP 304 e a atualização após alterações à base, ao ficheiro WAL ou às medianas.
- Confirmar que a base mantém o conteúdo original.

#### 3. Conferir a análise (INV-01)

- Usar o maior valor entre o mínimo e o lance.
- Comparar com a área privativa multiplicada pela mediana municipal em €/m².
- Conferir os dois desvios, o período, as tipologias T0/T1 a T4+, os concelhos homónimos e a recolha anterior.
- Excluir direitos parciais, lotes conjuntos e valores inválidos.
- Exigir os mesmos montantes ao cêntimo e os mesmos valores apresentados no painel.

#### 4. Recolher e guardar (CAT-01)

- Exercitar primeiro uma fonte simulada com mais de cinco páginas e várias regiões.
- Validar posição, total e referências únicas antes de gravar uma recolha numa transação.
- Perante uma página em falta, uma repetição ou uma contagem incoerente, conservar a recolha anterior.
- Reutilizar fichas durante 24 horas, gravar até 48 por transação e repetir as consultas em falta na próxima recolha.
- Manter as transações fora dos pedidos de rede.
- Conferir a cobertura com uma recolha real antes da transição.

#### 5. Exportar e testar sem rede (DIST-01)

- O comando `build` gera apenas os 36 anúncios fictícios.
- Só `build --catalogo-local` inclui a recolha pessoal e exige um catálogo com dados.
- Preservar `--out`, os nomes dos ficheiros e a proteção do JSON contra títulos que contenham `</script>`.
- Abrir os dois ficheiros sem rede, verificar o mapa e confirmar zero pedidos HTTP na demonstração.
- Confirmar que a demonstração exclui uma referência pessoal de teste.

#### 6. Preparar a distribuição (DIST-02)

- Ensaiar o executável em Windows sem Python, a partir de uma pasta com espaços e acentos.
- Guardar os dados numa pasta do utilizador com permissão de escrita.
- Conservar a compatibilidade com `.tmp/catalogo.db` e `~/.ia-leiloes/catalogo.db`.
- Validar a origem escolhida antes de escrever.
- Integrar a versão no fluxo automático, verificar as dependências Cargo e gerar o ZIP, a demonstração e as somas SHA-256 sem dados pessoais.

### Decisão de transição

- **Interface.** Adaptar os [testes do painel](../src/rust/src/bin/qa/scenarios.rs) e da [exportação](../src/rust/tests/catalogo.rs) para escolher o programa em teste. Testar também a API real de cada programa, sem substituir a resposta no navegador. A 360, 768 e 1440 píxeis, verificar teclado, ordenação antes da paginação, favoritos, filtros pelo endereço e mapa a pedido com 18 distritos e 278 concelhos.
- **Desempenho (DES-01).** Adaptar [a medição](../src/rust/src/bin/qa/measure.rs) para aceitar o endereço de cada servidor. Medir a compilação otimizada de Rust e o Python na mesma máquina e sobre a mesma recolha. Separar o primeiro pedido, a mediana dos seguintes, a memória e o tempo da fonte externa. Registar também os resultados abaixo da meta de 3× em [TESTING.md](../03.%20Testing/TESTING.md).
- **Recuperação.** Antes da primeira escrita, criar uma cópia consistente com a API de cópia de segurança do SQLite. Ensaiar uma interrupção e reabrir a cópia no Python. Evitar escritas simultâneas dos dois programas. Se houver divergências, usar a versão Python com a base preservada e registar o caso em [BUG_REPORT.md](../03.%20Testing/BUG_REPORT.md).
- **Aceitação.** Adotar Rust por omissão após confirmar a equivalência funcional, a recuperação e a distribuição sem Python. Manter o arranque atual disponível durante a transição. Avaliar os resultados de desempenho em conjunto com a facilidade de instalação.

## Evolução funcional

1. Validar a cobertura e atualização periódica do e-Leilões, com registo de falhas.
2. Acrescentar pesquisas com várias zonas e notificações de novos imóveis.
3. Integrar Finanças e ESTAMO após validar acesso, cobertura e condições por fonte.
4. Preparar a tradução da interface depois de estabilizar o vocabulário português.

## Entregas locais

A tabela de acompanhamento com ordenação nos cabeçalhos, fotografias remotas, linhas expansíveis e comparação municipal por tipologia foi integrada no painel local. As [medições](../03.%20Testing/TESTING.md) permitem repetir a verificação do desempenho. A preparação do primeiro pedido ainda fica abaixo da meta de 3×.

## Distribuição

DIST-01 separa a demonstração pública de uma recolha pessoal. DIST-02 distribui a aplicação em ZIP e em executável para Windows x64 e a demonstração em HTML. Rever esta divisão se a plataforma passar a ter um serviço alojado de atualização de anúncios. Consulte a [revisão](PROJECT-REVIEW.md) e as [ideias](IDEAS.md).

## Segunda fase da migração, RUST-01

A experiência transfere a manutenção, as verificações, a preparação de dados e a publicação para Rust. Os testes de integração leem o esquema SQLite anterior. A versão v0.1.5 preserva a implementação anterior para comparações históricas. Para recuperar uma base, trabalhe sempre sobre uma cópia.

O painel aplica filtros e calcula indicadores em WebAssembly. A interface e a cartografia mantêm as ligações ao navegador em JavaScript. O módulo fica dentro do HTML para que a exportação continue a abrir sem rede. A aceitação exige a compilação, os testes de navegador, as verificações de segurança e o empacotamento sem Python. A meta de velocidade continua a ser avaliada separadamente.
