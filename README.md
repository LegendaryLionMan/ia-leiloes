<p align="center"><img src="04.%20Documentation/header-banner.png" alt="IA Leilões — Leilões de imóveis em Portugal" width="100%"></p>

<h1 align="center">IA Leilões</h1>

<p align="center">
  <a href="https://github.com/LegendaryLionMan/ia-leiloes/releases/latest"><img src="https://img.shields.io/github/v/release/LegendaryLionMan/ia-leiloes?label=vers%C3%A3o&color=176047" alt="Última versão"></a>
  <a href="https://github.com/LegendaryLionMan/ia-leiloes/actions/workflows/verify.yml"><img src="https://github.com/LegendaryLionMan/ia-leiloes/actions/workflows/verify.yml/badge.svg" alt="Verificar projeto"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licen%C3%A7a-MIT-176047" alt="Licença MIT"></a>
  <img src="https://img.shields.io/badge/Python-3.11%2B-24597a" alt="Python 3.11 ou superior">
</p>

<p align="center"><a href="https://legendarylionman.github.io/ia-leiloes/"><b>Experimentar no navegador</b></a> · <a href="https://github.com/LegendaryLionMan/ia-leiloes/releases/latest"><b>Descarregar a aplicação</b></a> · <a href="https://github.com/LegendaryLionMan/ia-leiloes/discussions">Discussões</a> · <a href="https://github.com/LegendaryLionMan/ia-leiloes/issues/new/choose">Comunicar um problema</a></p>

Painel em português europeu para descobrir imóveis em venda pública, comparar zonas e investigar o preço de cada anúncio. A tabela, o mapa e os indicadores respondem aos mesmos filtros. Cada ficha inclui a referência e a ligação ao anúncio oficial do e-Leilões.

**Anúncios reais** — No Windows x64, use o executável descrito no arranque rápido. Para usar Python, descarregue o ZIP da [versão v0.1.4](https://github.com/LegendaryLionMan/ia-leiloes/releases/tag/v0.1.4) e siga o arranque rápido. A [demonstração](https://legendarylionman.github.io/ia-leiloes/) e o HTML disponível na mesma versão usam 36 anúncios fictícios para explorar a aplicação sem instalar Python.

![Análise de mercado em Faro na aplicação local](qa_screenshots/painel-faro.png)

## Galeria da demonstração

| Telemóvel · Escuro | Telemóvel · Mercado | Tablet · Mapa |
|:---:|:---:|:---:|
| ![Leilões](qa_screenshots/01_mobile_dark.png) | ![Desvios](qa_screenshots/02_mobile_light.png) | ![Mapa municipal](qa_screenshots/03_tablet_portrait.png) |

| Tablet · Localização | Computador · Mercado | Computador · Sem rede |
|:---:|:---:|:---:|
| ![Concelhos](qa_screenshots/04_tablet_landscape.png) | ![Mercado](qa_screenshots/05_desktop.png) | ![Detalhe](qa_screenshots/06_desktop_offline.png) |

## 🚀 Arranque rápido

### Windows x64 com Rust

Descarregue o ficheiro terminado em `-windows-x64.exe` na versão que o inclua e mude o nome para `ia-leiloes.exe`. Abra-o com um duplo clique. O primeiro arranque precisa de rede para criar o catálogo. Nos arranques seguintes pode consultar os dados guardados. Mantenha a janela aberta enquanto utiliza o painel.

Para atualizar os anúncios ou criar uma demonstração com dados fictícios, execute no PowerShell na pasta do programa.

```powershell
.\ia-leiloes.exe recolher
.\ia-leiloes.exe build --out demo.html
```

Para compilar a partir do código fonte, execute `cargo build --release --locked --manifest-path src/rust/Cargo.toml`. O executável fica em `src/rust/target/release/`.

### Alternativa em Python

Extraia o ZIP numa pasta ou obtenha o código com Git.

```sh
git clone https://github.com/LegendaryLionMan/ia-leiloes.git
cd ia-leiloes
```

Na pasta do projeto, execute os seguintes comandos com Python 3.11 ou superior.

```sh
python servidor.py recolher
python servidor.py servir
```

Abra o [painel local](http://127.0.0.1:8765). A primeira recolha requer Internet. Para atualizar, repita o comando de recolha e recarregue a página. A aplicação usa a biblioteca padrão de Python e serve apenas em 127.0.0.1.

Para consultar a sua recolha sem rede, execute `python servidor.py build --catalogo-local` e abra `dist/ia-leiloes-local.html`. Guarde esse ficheiro em privado. O comando `python servidor.py build` gera a demonstração sem recorrer à sua base.

## 🔎 Filtros e pesquisas

| Quero… | Como fazer |
|---|---|
| Explorar o Algarve | Escolher Faro nos filtros ou no mapa e depois selecionar um concelho. |
| Encontrar um lote conhecido | Escrever a referência no campo de pesquisa. |
| Respeitar um orçamento | Definir o limite do mínimo anunciado e clicar no cabeçalho Valor mínimo. |
| Priorizar oportunidades | Escolher Análise de mercado e ordenar por Desvio da zona. |
| Retomar amanhã | Guardar a pesquisa no navegador ou copiar o endereço com os filtros. |

## 📊 Tabela e indicadores

As três vistas **Leilões**, **Análise de mercado** e **Localização** organizam as colunas da mesma seleção. Cada cabeçalho de dados ordena o conjunto antes da paginação. Um segundo clique inverte o sentido. Valores desconhecidos ficam no fim. Escolha colunas adicionais no menu Colunas. Em telemóvel, deslize a tabela lateralmente mantendo o título visível.

As miniaturas carregam diretamente da origem quando se aproximam da área visível. A aplicação guarda apenas o caminho da capa e abre a imagem original numa nova aba. Os indicadores mostram o número de imóveis e de comparáveis, o menor mínimo e a mediana dos mínimos conhecidos.

Experimente [os imóveis comparáveis em Faro, por desvio decrescente](http://127.0.0.1:8765/?zona=Faro&vista=mercado&ordem=mercado&sentido=desc&comparaveis=1). Ao abrir uma ligação partilhada, a tabela mostra a coluna usada para ordenar, mesmo que esteja oculta nas suas preferências.

## 🗺️ Atlas imobiliário

Explore os 18 distritos e 278 concelhos do continente. Alterne entre número de imóveis, menor mínimo e maior redução face à base. Escolher uma zona atualiza a tabela. Os limites administrativos estão incluídos localmente e a camada de ruas opcional usa OpenStreetMap. Os contornos indicam o território a que o anúncio pertence. [Origem dos limites CAOP](https://github.com/nmota/caop_GeoJSON)

## 🔍 Análise na linha

Selecione o título para expandir a linha. Consulte os excertos sinalizados pela leitura automática, os valores da recolha anterior e a base da comparação estatística. A estrela acompanha o imóvel no navegador. A ligação Anúncio abre a referência oficial.

A análise cruza apartamentos e moradias com a mediana municipal das vendas residenciais por tipologia, nos últimos 12 meses do período estatístico. O preço de comparação é o maior entre o mínimo e o lance atual. O desvio é **100 × (1 − preço de comparação / (área privativa × mediana municipal por m²))**. Um resultado negativo significa que o preço está acima da referência. A coluna «Ao mínimo / zona» usa apenas o mínimo. O desvio mede distância à mediana, sem prever a adjudicação, o preço de revenda ou a rentabilidade.

A linha explica a falta de comparação para direitos parciais detetados, lotes conjuntos, áreas desconhecidas e combinações sem referência estatística. Convém confirmar a descrição oficial, incluindo ocupação e condições de venda. A identificação automática de expressões pode falhar.

A série incluída é do 2.º trimestre de 2026 e abrange 56 concelhos. A designação «T6 ou superior» do e-Leilões pertence ao grupo T4 ou mais do INE. Execute `python tools/atualizar_ine.py` para obter o último período, ou indique uma resposta JSON oficial com `--ficheiro`. A origem, o período e os territórios ficam em `dados/medianas.json`. [Indicador 0012241 do INE](https://www.ine.pt/ine/json_indicador/pindica.jsp?op=2&varcd=0012241&lang=PT).

## 💾 Dados e recuperação

O coletor percorre a API do e-Leilões com até quatro pedidos em simultâneo e exclui vendas terminadas ou canceladas. Uma contagem incoerente ou referências repetidas interrompem a recolha e preservam a listagem anterior. Cada listagem completa acrescenta uma observação datada à base SQLite em `.tmp/catalogo.db`. As fichas são reutilizadas durante 24 horas. Uma falha ao renovar uma ficha mantém o anúncio visível e suspende o cálculo que depende dela. Para salvaguardar o histórico, copie a base quando a recolha estiver parada.

O servidor comprime as respostas e reutiliza o catálogo preparado até haver alterações nos dados locais ou na série do INE. O navegador pede os polígonos apenas ao abrir o mapa. Para medir o tempo da API e das interações na sua máquina, execute `python tools/medir_painel.py` após a recolha e a instalação dos testes. Consulte as [medições e respetivos limites](03.%20Testing/TESTING.md).

## 🗂️ Organização do projeto

| Pasta | Conteúdo |
|---|---|
| [00. Requirements](00.%20Requirements/REQUIREMENTS.md) | Requisitos e critérios de aceitação |
| [01. Planning](01.%20Planning/PLAN.md) | Migração para Rust, critérios de aceitação e evolução prevista |
| [02. Implementation](02.%20Implementation/README.md) | Arquitetura, persistência e cartografia |
| [03. Testing](03.%20Testing/TESTING.md) | Procedimento de verificação |
| [04. Documentation](04.%20Documentation/USER_MANUAL.md) | Manual de utilização |
| [05. Go-Live](05.%20Go-Live/RELEASE.md) | Versões, publicação e configuração do GitHub |

A interface está em `site/`, o pacote em `src/ia_leiloes/`, os testes em `tests/` e a automação em `tools/`. Para trabalhar com Codex, Claude, Gemini ou Copilot, comece pelas [instruções de manutenção](AGENTS.md). Consulte o [guia de desenvolvimento](04.%20Documentation/DEVELOPMENT.md) e a [revisão dos dois modelos de origem](01.%20Planning/PROJECT-REVIEW.md).

## 🧪 Testes e dependências

```sh
python -m pip install -e ".[dev]"
python -m playwright install chromium
python tools/project.py doctor --offline
python tools/project.py verify
```

Os testes de navegador abrangem telemóvel, tablet e computador. Leaflet está incluído com licença própria. Shapely é necessário apenas para regenerar os limites cartográficos.

## 📦 Versões e próximos passos

A versão de desenvolvimento e os tópicos do GitHub estão no [manifesto](project-status.json). O fluxo de release valida a etiqueta SemVer, executa a verificação e publica o arquivo ZIP com soma SHA-256 após o envio de uma etiqueta aprovada. Consulte o [histórico](CHANGELOG.md) e o [procedimento de publicação](05.%20Go-Live/RELEASE.md).

Pesquisas com várias zonas, notificações automáticas e integração de Finanças e ESTAMO estão no [plano de evolução](01.%20Planning/PLAN.md).

## Licença e atribuições

O código original usa a [licença MIT](LICENSE). O [Leaflet](site/leaflet/LICENSE) mantém a sua licença. O catálogo, as fotografias, os dados estatísticos e os limites geográficos pertencem às respetivas fontes. A aplicação é independente do e-Leilões e do INE. Consulte a [política de segurança](SECURITY.md) e o [guia de contribuição](.github/CONTRIBUTING.md).

---

## Related repos

<!-- related-repos:start -->
This project is created from boilerplate `v1.0.1`.

| Repository | What it is |
| :--- | :--- |
| [**WebApp Boilerplate**](https://github.com/LegendaryLionMan/legendarylionman-webapp-boilerplate) | Reusable GitHub template for zero-build, offline-capable web apps (Python tooling, plain HTML/CSS/JS). |
| [Pocket Fables](https://github.com/LegendaryLionMan/pocket-fables) | Offline-capable multilingual children's storybook studio (PT-PT, EN, DE) with MiniMax illustrations, per-page narration, music and video, built into single-file HTML books. |
| [Grundkenntnistest Zürich](https://github.com/LegendaryLionMan/grundkenntnistest-zurich) | Print-ready card game with all 350 questions of the Zurich naturalisation knowledge test, plus an installable offline quiz app (GitHub Pages and a single HTML file). |
| [Sonic Sounds](https://github.com/LegendaryLionMan/sonic-sounds) | Local-first music-album design and production studio: 3-pane workspace, persistent cassette header player, 6 themes and a MiniMax mmx pipeline (Quart + SQLite + plain JS). |
<!-- related-repos:end -->
