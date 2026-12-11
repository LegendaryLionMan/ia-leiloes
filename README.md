# IA Leilões

Painel em português europeu para descobrir imóveis em venda pública, comparar zonas e calcular até quanto licitar. A tabela, o mapa e os indicadores respondem aos mesmos filtros. Cada ficha inclui a referência e a ligação ao anúncio oficial do e-Leilões.

![Painel do IA Leilões com tabela de imóveis e mapa do distrito de Faro](qa_screenshots/painel-faro.png)

## 🚀 Arranque rápido

Na pasta do projeto, com Python 3.11 ou superior:

```sh
python servidor.py recolher
python servidor.py servir
```

Abra o [painel local](http://127.0.0.1:8765). A primeira recolha requer Internet. Para atualizar, repita o comando de recolha e recarregue a página. A aplicação usa a biblioteca padrão de Python e serve apenas em 127.0.0.1.

## 🔎 Filtros e pesquisas

| Quero… | Como fazer |
|---|---|
| Explorar o Algarve | Escolher Faro no mapa e depois selecionar um concelho. |
| Encontrar um lote conhecido | Escrever a referência no campo de pesquisa. |
| Respeitar um orçamento | Definir o limite do valor mínimo anunciado e ordenar por menor preço. |
| Priorizar oportunidades | Ordenar por redução face ao valor base ou por data de encerramento. |
| Retomar amanhã | Guardar a pesquisa no navegador ou copiar o endereço com os filtros. |

## 📊 Tabela e indicadores

O painel apresenta até 25 imóveis por página com título, referência, concelho, valor mínimo, lance atual e encerramento. Acima da tabela, consulte a dimensão da seleção, a cobertura territorial, o menor valor mínimo e a mediana dos mínimos conhecidos.

## 🗺️ Atlas imobiliário

Explore os 18 distritos e 278 concelhos do continente. Alterne entre número de imóveis, menor mínimo e maior redução face à base. Escolher uma zona atualiza a tabela. Os limites administrativos estão incluídos localmente e a camada de ruas opcional usa OpenStreetMap. Os contornos indicam o território a que o anúncio pertence. [Origem dos limites CAOP](https://github.com/nmota/caop_GeoJSON)

## 🏠 Ficha, acompanhamento e simulação

Selecione o título para consultar os valores e abrir o anúncio oficial. Pode acompanhar o imóvel e recuperá-lo em **A acompanhar**. Os favoritos e a última pesquisa ficam no navegador utilizado.

O simulador parte da renda mensal, meses de ocupação, despesas anuais, objetivo de rentabilidade e estimativa de obras e encargos. Por exemplo, 900 € durante 11 meses, menos 2 400 € de despesas, produzem 7 500 € anuais. A 6%, o teto de investimento total é 125 000 €. Com 15 000 € reservados para obras e encargos, o lance indicativo é 110 000 €.

## 💾 Dados e recuperação

O coletor percorre as páginas da API do e-Leilões, remove referências repetidas e exclui vendas terminadas ou canceladas. Cada recolha concluída acrescenta uma observação datada à base SQLite em `.tmp/catalogo.db`. Uma interrupção antes da gravação preserva a recolha anterior. Para salvaguardar o histórico, copie esse ficheiro quando a recolha estiver parada. Uma instalação limpa pode obter um catálogo novo executando novamente o coletor.

## 🗂️ Organização do projeto

| Pasta | Conteúdo |
|---|---|
| [00. Requirements](00.%20Requirements/REQUIREMENTS.md) | Requisitos e critérios de aceitação |
| [01. Planning](01.%20Planning/PLAN.md) | Prioridades e evolução prevista |
| [02. Implementation](02.%20Implementation/README.md) | Arquitetura, persistência e cartografia |
| [03. Testing](03.%20Testing/TESTING.md) | Procedimento de verificação |
| [04. Documentation](04.%20Documentation/USER_MANUAL.md) | Manual de utilização |
| [05. Go-Live](05.%20Go-Live/RELEASE.md) | Versões, publicação e configuração do GitHub |

A interface está em `site/`, o servidor em `servidor.py`, os testes em `tests/` e a automação em `tools/`. Para trabalhar com Codex, Claude, Gemini ou Copilot, comece pelas [instruções de manutenção](AGENTS.md).

## 🧪 Testes e dependências

```sh
python -m pip install pytest playwright
python -m playwright install chromium
python -m pytest --basetemp=.tmp/testes
python tools/security_audit.py
```

Os testes de navegador abrangem telemóvel, tablet e computador. Leaflet está incluído com licença própria. Shapely é necessário apenas para regenerar os limites cartográficos.

## 📦 Versões e próximos passos

A versão de desenvolvimento e os tópicos do GitHub estão no [manifesto](project-status.json). O fluxo de release valida a etiqueta SemVer, executa a verificação e publica o arquivo ZIP com soma SHA-256 após o envio de uma etiqueta aprovada. Consulte o [histórico](CHANGELOG.md) e o [procedimento de publicação](05.%20Go-Live/RELEASE.md).

Pesquisas com várias zonas, notificações automáticas e integração de Finanças e ESTAMO estão no [plano de evolução](01.%20Planning/PLAN.md).
