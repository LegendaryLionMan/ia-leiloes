# Verificação

Para DIST-01 e DIST-02, execute `python tools/project.py verify`. O conjunto inclui testes sem rede, isolamento entre HTML pessoal e demonstração, deteção de segredos sem reprodução de valores, galeria e coerência de versões. Execute `python tools/release_package.py v0.1.0` sobre o commit aprovado e confronte os anexos com as somas distribuídas.

## Procedimento

1. Executar `python tools/project.py verify` e `git diff --check`. O primeiro comando cria a pasta temporária isolada e executa a auditoria e o pytest.
2. Rever as capturas em `.tmp/qa`. O Chromium testa as larguras de 360, 768 e 1440 píxeis, a navegação por teclado, a última linha, a paginação e a reposição da vista pelo endereço.
3. Recolher o catálogo. Conferir referências de várias regiões, verificar a ligação pela linha e abrir uma ficha de cada modalidade. Inspecionar as imagens externas em rede e a navegação sem elas.
4. Verificar a origem, a unidade €/m², os 12 meses, a tipologia e o território do INE. Conferir os motivos de exclusão e os concelhos homónimos.
5. Executar `python tools/medir_painel.py` com o mesmo catálogo nas versões a comparar. Medir em separado a listagem da fonte externa e as fichas.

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

**Método.** A medição da fonte incluiu apenas as páginas da listagem, uma vez por versão. Compararam-se os campos de todas as referências. A rede e a quantidade de fichas a renovar variam. Para a API e a tabela usou-se a mesma amostra local anterior de 968 imóveis, com uma execução inicial e a mediana de três execuções finais. A correção das tipologias acrescentou quatro comparações nessa amostra. A resposta passou de 734 305 bytes para 105 808 bytes com gzip.

Depois do primeiro pedido, a mediana da API usa 20 de 22 pedidos locais. No Chromium a 1440 × 950, cada interação é repetida 24 vezes, descartando as primeiras quatro. Mede-se a execução síncrona e o recálculo da disposição dos elementos. A pintura do ecrã e a rede das fotografias ficam de fora. A pesquisa alterna «apart» e texto vazio. Tempos inferiores a um milissegundo são sensíveis à precisão do relógio. O primeiro pedido ficou aquém da meta de 3× e a pesquisa variou entre 1,8 e 2,1 ms.

**Verificação com a recolha nova.** 981 referências únicas em 40 páginas, 979 caminhos de fotografia e dois ícones genéricos omitidos. Foram conferidos os endereços das 981 linhas e abertas duas fichas externas, LO1537212026 e NP1274222026. A ordenação foi exercitada nos dois sentidos das 19 colunas. As 14 larguras verificadas entre 360 e 1920 píxeis mantiveram a deslocação horizontal dentro da tabela.

Dos 981 anúncios, 121 permitiram comparação, incluindo 13 dos 53 em Faro. Ficaram de fora 594 usos sem referência residencial, 164 combinações de município e tipologia sem mediana, 96 direitos parciais ou lotes conjuntos e seis áreas por confirmar. Estes totais referem-se à recolha testada.

## Validação de Rust em Windows x64

Passaram os dez testes nativos em modo release, a formatação e o Clippy com avisos tratados como erros. Num ensaio fora do projeto, o executável recolheu 1038 anúncios em cerca de 35 segundos. A duração inclui a rede e não mede a velocidade da API. Para comparar os servidores, usar a mesma base e executar `python tools/medir_painel.py --url URL --pid PID` para cada processo.

Os 96 testes do projeto passaram com o binário ativo. Os dois servidores devolveram os mesmos 1038 lotes e a mesma data de atualização. Em dois ensaios, o primeiro pedido demorou 29,95 e 46,42 ms em Python e 38,03 e 30,25 ms em Rust. As medianas seguintes foram 15,31 e 15,64 ms em Python e 15,22 e 15,64 ms em Rust. Ao medir diretamente o processo de cada servidor no segundo ensaio, a memória residente após abrir a tabela foi 30,45 MiB em Python e 21,03 MiB em Rust. Os resultados variam entre execuções e não demonstram uma aceleração de 3×.
