# Verificação

Para DIST-01 e DIST-02, execute `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- verify`. O conjunto inclui testes sem rede, isolamento entre HTML pessoal e demonstração, deteção de segredos sem reprodução de valores, galeria e coerência de versões. Execute `src/rust/target/release/release package vX.Y.Z` sobre o commit aprovado e confronte os anexos com as somas distribuídas.

## Procedimento

1. Executar `projeto verify` como indicado acima e `git diff --check`. A verificação usa uma pasta temporária isolada.
2. Rever as capturas em `qa_screenshots/` a 360, 768 e 1440 píxeis. Testar teclado, última linha, paginação e endereço.
3. Recolher anúncios de várias regiões. Abrir uma ficha por modalidade pela linha. Testar com imagens e sem elas.
4. Conferir fonte, €/m², 12 meses, tipologia e território do INE. Rever exclusões e concelhos homónimos.
5. Usar `src/rust/target/release/qa medir` no mesmo catálogo. Medir a listagem externa e as fichas em separado.

## Resultados de 12 de dezembro de 2026

| Operação | Antes | Depois | Aceleração |
|---|---:|---:|---:|
| Listar 981 referências na fonte | 28,90 s | 4,07 s | 7,1× |
| Primeiro pedido à API local | 41,61 ms | 22,59 ms | 1,8× |
| Pedidos seguintes à API | 31,67 ms | 1,18 ms | 26,8× |
| Ordenar por concelho | 27,10 ms | 1,95 ms | 13,9× |
| Ordenar por valor mínimo | 6,20 ms | 1,70 ms | 3,6× |
| Pesquisar e limpar o texto | 6,05 ms | 1,90 ms | 3,2× |
| Abrir e fechar o detalhe | 3,10 ms | 0,40 ms | 7,8× |
| Alternar o favorito | 5,25 ms | 0,15 ms | 35× |

**Método.** A medição da fonte incluiu apenas as páginas da listagem, uma vez por versão. Compararam-se os campos de todas as referências. A rede e a quantidade de fichas a renovar variam. Para a API e a tabela usou-se a mesma amostra de 968 imóveis. Mediram-se a execução inicial e a mediana das três finais. A correção das tipologias acrescentou quatro comparações nessa amostra. A resposta passou de 734 305 bytes para 105 808 bytes com gzip.

Depois do primeiro pedido, a mediana da API usa 20 de 22 pedidos locais. No Chromium a 1440 × 950, cada interação é repetida 24 vezes, descartando as primeiras quatro. Mede-se a execução síncrona e o recálculo da disposição dos elementos. A pintura do ecrã e a rede das fotografias ficam de fora. A pesquisa alterna «apart» e texto vazio. Tempos inferiores a um milissegundo são sensíveis à precisão do relógio. O primeiro pedido ficou aquém da meta de 3× e a pesquisa variou entre 1,8 e 2,1 ms.

**Verificação com a recolha nova.** 981 referências únicas em 40 páginas, 979 caminhos de fotografia e dois ícones genéricos omitidos. Foram conferidos os endereços das 981 linhas e abertas duas fichas externas, LO1537212026 e NP1274222026. A ordenação foi exercitada nos dois sentidos das 19 colunas. As 14 larguras verificadas entre 360 e 1920 píxeis mantiveram a deslocação horizontal dentro da tabela.

Dos 981 anúncios, 121 permitiram comparação, incluindo 13 dos 53 em Faro. Ficaram de fora 594 usos sem referência residencial e 164 combinações de município e tipologia sem mediana. Outros 96 eram direitos parciais ou lotes conjuntos e seis tinham áreas por confirmar. Estes totais referem-se à recolha testada.

## Validação de Rust em Windows x64 na versão 0.1.5

Passaram os dez testes nativos em modo release, a formatação e o Clippy com avisos tratados como erros. Num ensaio fora do projeto, o executável recolheu 1038 anúncios em cerca de 35 segundos. A duração inclui a rede e não mede a velocidade da API. Para comparar os servidores, usar a mesma base e executar `src/rust/target/release/qa medir --url URL --pid PID` para cada processo.

Os 96 testes do projeto passaram com o binário ativo. Os dois servidores devolveram os mesmos 1038 lotes e a mesma data de atualização. Em dois ensaios, o primeiro pedido demorou 29,95 e 46,42 ms em Python e 38,03 e 30,25 ms em Rust. As medianas seguintes foram 15,31 e 15,64 ms em Python e 15,22 e 15,64 ms em Rust.

No segundo ensaio, mediu-se a memória residente de cada servidor após abrir a tabela. O processo Python ocupou 30,45 MiB e o de Rust 21,03 MiB. Os resultados variam entre execuções e não demonstram uma aceleração de 3×.

## Experiência sem Python, RUST-01

Em Windows x64, preparou-se o destino wasm32-unknown-unknown e descarregaram-se as dependências. Executou-se Cargo sem rede e sem comandos Python no PATH. Na versão 0.1.6 passaram a compilação, a verificação de documentos, a auditoria local, 49 testes Cargo e sete cenários em Chromium.

Os cenários cobrem o painel e a demonstração autónoma a 360, 768 e 1440 píxeis, além de uma exportação privada. O ensaio da cartografia processou os 18 distritos e os 278 concelhos. A auditoria Cargo com a base de avisos atualizada foi executada separadamente.

### Medições no catálogo de 1038 imóveis

Comparação entre o executável Windows distribuído em v0.1.5 e o executável experimental otimizado localmente. Ambos já usam um servidor Rust. Os dados das duas exportações privadas coincidiram. Cada coluna mostra a mediana de três execuções intercaladas do mesmo comando Rust de medição, na ordem experiência, versão, versão, experiência, experiência, versão.

| Medida | v0.1.5 | Experiência |
|---|---:|---:|
| Primeiro pedido | 54,38 ms | 51,80 ms |
| Pedidos seguintes | 3,03 ms | 2,86 ms |
| Ordenação pelo mínimo | 8,10 ms | 8,55 ms |
| Pesquisa | 9,35 ms | 9,10 ms |
| Memória residente do servidor após abrir a tabela | 19,48 MiB | 21,08 MiB |
| Resposta comprimida | 102 277 bytes | 105 989 bytes |

Em PowerShell, na raiz, indique a mesma base em `IA_LEILOES_DB`, escolha cada executável em `IA_LEILOES_BIN` e execute `.\src\rust\target\release\qa.exe medir`. Cada ensaio faz 22 pedidos locais e calcula a mediana dos últimos 20. As interações usam os últimos 20 de 24 tempos no Chromium a 1440 × 950 píxeis. A memória exclui o navegador. O cliente HTTP e as condições de execução diferem dos ensaios históricos. As diferenças pequenas, a compilação distinta e a dispersão do primeiro pedido não sustentam uma conclusão de aceleração geral.

## Segurança dos fluxos

Em 22 de dezembro de 2026, o zizmor 1.33.1 identificou 24 referências sem revisão fixa, três cópias de trabalho que guardavam credenciais e três referências relativas a fluxos locais. A repetição com `zizmor --offline .github/workflows` após as alterações devolveu zero ocorrências. Os testes Cargo verificam as revisões, a configuração de checkout e a distinção entre uma falha do analisador e um resultado sem ocorrências.

## Compatibilidade das dependências

O teste de revalidação compara a etiqueta HTTP do catálogo vazio com um valor de referência e confirma a resposta 304. O teste de publicação verifica o formato de `SHA256SUMS.txt` com um ficheiro de 65 537 bytes. A validação do ZIP exige a aplicação Rust, o módulo do painel, o manifesto e as versões fixadas. Recusa ficheiros Python e caminhos que saiam da pasta de distribuição.

## Compatibilidade do WebApp Boilerplate 2

Antes e depois da integração, os 54 testes Rust e os sete cenários de navegador passaram em Windows. A demonstração é gerada com um lote fictício privado já presente na base de ensaio. A verificação confirma a ausência do identificador no HTML público e a sua presença no privado. A validação do ZIP rejeita também ficheiros de ambiente, chaves e bases de dados com extensões em maiúsculas.
