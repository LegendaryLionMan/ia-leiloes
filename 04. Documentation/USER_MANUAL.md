# Consultar o painel

Para experimentar os controlos, abra a [demonstração](https://legendarylionman.github.io/ia-leiloes/). A faixa superior identifica os imóveis fictícios. Para consultar anúncios reais, siga o [arranque rápido](../README.md). O comando `python servidor.py build --catalogo-local` guarda uma cópia datada num HTML autónomo para uso pessoal. Gere uma nova cópia após atualizar os anúncios. As fotografias, as ruas e a abertura da ficha oficial requerem acesso à rede.

Escolha um distrito no mapa e depois um concelho. A legenda identifica a métrica ativa. A camada de ruas precisa de ligação à Internet. Use «Valor mínimo até» para limitar o preço anunciado. Na tabela, clique no cabeçalho para ordenar e volte a clicar para inverter. O título expande o detalhe. Use a estrela para acompanhar e a ligação Anúncio para abrir a origem. Em Análise de mercado, use «Só imóveis comparáveis» para restringir a seleção a imóveis com cálculo disponível. A data da última recolha aparece acima dos indicadores.

Em «Colunas», escolha os campos de cada vista. Prima Esc para fechar o menu. Use «Repor colunas desta vista» para recuperar a seleção inicial. Os cabeçalhos aceitam Enter e Espaço. No telemóvel, deslize a tabela para ver as colunas da direita, incluindo as ações. A imagem abre a fotografia original quando está disponível.

Um desvio positivo significa que o maior entre o mínimo e o lance está abaixo da referência estatística da zona. Confira o período, a área privativa e a tipologia na linha expandida. Uma venda parcial ou uma área desconhecida pode impedir a comparação. Verifique sempre as condições na ficha oficial.

Os favoritos e a pesquisa guardada pertencem ao navegador em utilização. Copie o endereço da página para partilhar os filtros, a vista e a ordenação. Para atualizar o catálogo, execute novamente o comando de recolha indicado no README e recarregue a página.

## Executável para Windows x64

Abra o executável para consultar o painel. Fora do projeto, o catálogo fica em `%USERPROFILE%\.ia-leiloes\catalogo.db`. Para abrir uma base anterior, execute `.\ia-leiloes.exe --base "caminho\catalogo.db" servir`. Para a atualizar, substitua `servir` por `recolher`. Feche os dois programas antes de recuperar dados. Guarde a base atual e abra uma cópia de `catalogo.db.antes-rust.db` com outro nome. O comando `build --catalogo-local` inclui anúncios pessoais. Reserve esse HTML para uso privado.
