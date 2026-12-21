# Estado do projeto

## Implementação local

O código Python encontra-se em `src/ia_leiloes/`. Consulte os [módulos](MODULES.md) e o [guia técnico](../04.%20Documentation/TECHNICAL.md). O comando `python servidor.py` encaminha as operações para o pacote.

Python e SQLite mantêm observações completas datadas. O navegador consulta a última recolha e cruza pesquisa textual e filtros com um mapa distrital empacotado localmente. O coletor guarda o caminho da capa e consulta as fichas para obter área privativa, tipologia e excertos de sinais. Os detalhes em SQLite são reutilizados por 24 horas. O catálogo continua disponível quando a consulta de um detalhe falha.

A API cruza cada lote com a recolha imediatamente anterior e os valores municipais de `dados/medianas.json`. O comando `tools/atualizar_ine.py` verifica o código 0012241, a unidade e a janela de 12 meses. Seleciona municípios e tipologias antes de substituir o ficheiro. A 12 de dezembro de 2026, o pedido direto ao INE excedeu o tempo de espera. A leitura da resposta via Jina Reader coincidiu com as 215 medianas guardadas de 56 concelhos. O indicador, o período e os valores de Tavira tinham sido confrontados com a consulta oficial durante o planeamento.

## Recolha e desempenho

`fonte.py` reutiliza quatro ligações HTTPS. Verifica a posição, a contagem e a unicidade das referências antes de guardar a listagem. A recolha de fichas grava até 48 resultados por transação e mantém a base livre durante os pedidos externos. O painel ignora detalhes com mais de 24 horas à data da recolha.

O servidor conserva em memória uma resposta completa e uma cópia gzip. O identificador ETag permite responder com HTTP 304 quando o conteúdo se mantém. A chave de reutilização inclui o estado dos ficheiros da base, do registo de escrita SQLite e da série do INE. Os filtros usam `/api/zonas`, derivado da cartografia local. A primeira abertura do mapa pede o GeoJSON e o Leaflet. As pesquisas com o mapa fechado dispensam o desenho de polígonos.

A tabela indexa a pesquisa sem acentos e reutiliza a última ordenação do catálogo completo. Mantém até 100 linhas em memória por configuração de colunas. Expandir detalhes ou marcar um favorito atualiza a linha afetada. Se a pertença à seleção mudar, recalculam-se os indicadores e a paginação.

## Próximas entregas

Validar destino e referência de cada anúncio, ampliar a recolha e verificar condições de reutilização por fonte. Integrar Finanças e ESTAMO separadamente. Normalizar bens, direitos e eventos, distinguir datas da fonte e da recolha, adicionar polígonos personalizados, comparar cenários e emitir notificações persistentes. Validar o enquadramento fiscal e a legislação transitória antes de automatizar regras. Extrair os textos para catálogos por idioma antes de ativar inglês.

## Operação e colaboração

O repositório do projeto é [LegendaryLionMan/ia-leiloes](https://github.com/LegendaryLionMan/ia-leiloes), com o ramo principal `main`. O GitHub Actions executa testes e auditoria em cada envio de um ramo e em cada pedido de integração. Para retomar o trabalho, verificar o estado do Git, ler o histórico e escolher uma entrega com critérios observáveis. A decisão de arquivar ou apagar os repositórios anteriores cabe ao responsável após aceitação e salvaguarda do histórico.

## Cartografia local
Leaflet 1.9.4 está incluído em site/leaflet com a licença original. Os limites distritais e municipais de nmota/caop_GeoJSON estão simplificados em site/territorio.json. Para os regenerar, usar Shapely 2 e executar tools/preparar_mapa.py com os dois ficheiros geográficos CAOP, primeiro distritos e depois concelhos. As métricas representam os lotes da amostra que cumprem os filtros de pesquisa. A precisão é administrativa.
O painel usa todas as páginas da consulta e calcula a mediana e o menor valor mínimo da seleção. A tabela expande o detalhe pelo título.

## Programa nativo

O ponto de entrada é `src/rust/src/main.rs`. O Cargo inclui o painel, os recursos locais e os dados de referência na compilação. O executável pode sair da pasta do projeto.
