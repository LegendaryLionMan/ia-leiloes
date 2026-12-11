# Estado do projeto

## Implementação local

Python e SQLite mantêm observações completas datadas. O navegador consulta a última recolha e cruza pesquisa textual e filtros com um mapa distrital empacotado localmente. A estimativa do teto de lance usa rendimento anual líquido dividido pela taxa pretendida, deduzindo obras e encargos indicados. Os valores são cenários do utilizador.

## Próximas entregas

Validar destino e referência de cada anúncio, ampliar a recolha e verificar condições de reutilização por fonte. Integrar Finanças e ESTAMO separadamente. Normalizar bens, direitos e eventos, distinguir datas da fonte e da recolha, adicionar polígonos personalizados, comparar cenários e emitir notificações persistentes. Validar o enquadramento fiscal e a legislação transitória antes de automatizar regras. Extrair os textos para catálogos por idioma antes de ativar inglês.

## Operação e colaboração

Para retomar o trabalho, verificar o estado do Git, ler o histórico e escolher uma entrega com critérios observáveis. Na futura criação do repositório GitHub configurar proteção de main, verificações obrigatórias, análise de código e etiquetas por área. A decisão de arquivar ou apagar os repositórios anteriores cabe ao responsável após aceitação e salvaguarda do histórico.

## Cartografia local
Leaflet 1.9.4 está incluído em site/leaflet com a licença original. Os limites distritais e municipais de nmota/caop_GeoJSON estão simplificados em site/territorio.json. Para os regenerar, usar Shapely 2 e executar tools/preparar_mapa.py com os dois ficheiros geográficos CAOP, primeiro distritos e depois concelhos. As métricas representam os lotes da amostra que cumprem os filtros de pesquisa. A precisão é administrativa.
O painel usa todas as páginas da consulta e calcula a mediana e o menor valor mínimo da seleção. A tabela permite abrir a ficha pelo título.
