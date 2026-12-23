# Histórico

As secções de versão são escritas pelo fluxo *Release on merge* depois de cada integração; a descrição da alteração vai no pedido de integração.

## [Unreleased]

## 0.1.9 · 23 de dezembro de 2026

- Integrar o compilador WebAssembly do WebApp Boilerplate 2 e manter os comandos e dados do IA Leilões.
- Validar o isolamento do catálogo privado e publicar no Pages o HTML cuja soma é verificada na distribuição.

### Pedidos de integração
- Integrar o WebApp Boilerplate 2 e verificar o HTML da demonstração (#23)

## 0.1.8 · 22 de dezembro de 2026

- Atualizar base64 para 0.23.1, reqwest para 0.13.5, sha2 para 0.11.3, toml para 1.2.3, tungstenite para 0.30.0 e zip para 9.10.1.
- Preservar as etiquetas HTTP e as somas SHA-256 com a nova versão de sha2. Verificar os ficheiros Rust da aplicação e do painel no ZIP antes de publicar.

### Pedidos de integração
- Atualizar as seis dependências Rust e preservar a compatibilidade das somas SHA-256 (#21)

## 0.1.7 · 22 de dezembro de 2026

- Fixar as revisões das ações externas, limitar as credenciais ao envio e analisar Rust, JavaScript e GitHub Actions com CodeQL.
- Bloquear a publicação se o zizmor falhar, indicar o ficheiro e a linha de cada ocorrência e atualizar o relatório de dependências.
- Repetir pedidos ao INE em caso de falha transitória.

### Pedidos de integração
- Corrigir a verificação de segurança, a publicação e a consulta ao INE (#19)

## 0.1.6 · 22 de dezembro de 2026

- Substituir o programa alternativo, os testes e as ferramentas Python por Rust. O painel inclui WebAssembly para filtrar os imóveis e calcular preços e indicadores mesmo sem rede.

### Pedidos de integração
- Experimentar uma distribuição sem Python com Rust e WebAssembly (#17)

## 0.1.5 · 22 de dezembro de 2026

- Acrescentar um executável Rust para Windows x64 com recolha, catálogo SQLite, painel e exportação HTML. Manter a alternativa Python e proteger a base durante a transição.
- Marcar `test_html_autonomo` com `@pytest.mark.browser` para o filtro `-m "not browser"` em `release.yml`.
- Upgrade to WebApp boilerplate `v1.1.10`: add `WRITING-GUIDE.md`, `VISUAL-GUIDE.md`, `GLOSSARY.md`, `tools/check_documentation.py` (blocking CI check + advisory review), updated `auto_release.py` / `security_gate.py` / `deps_check.py`, and tag-SHA pinned `release.yml`.

### Pedidos de integração
- Implementar o IA Leilões em Rust para Windows x64 (#15)

## 0.1.4 · 17 de dezembro de 2026

### Alterações
- fix(tests): mark bundler Playwright test with browser marker (#12)

## 0.1.3 · 17 de dezembro de 2026

### Alterações
- chore(boilerplate): upgrade to WebApp boilerplate v1.1.10 (#10)

## 0.1.2 · 16 de dezembro de 2026

### Alterações
- chore: add blocking release security gate & opt-in deps check (#8)

## 0.1.1 · 12 de dezembro de 2026

### Alterações
- Remover a classificação de template do IA Leilões (#2)
- docs: secção Related repos a apontar para o WebApp Boilerplate (#3)
- Publicar uma versão em cada integração (1–4 pedidos → patch, 5+ → minor) (#4)
- fix(release): open release PRs with RELEASE_TOKEN so their checks run (#6)

## 0.1.0 · 12 de dezembro de 2026

Primeira versão do explorador imobiliário com recolha real, histórico local, mapa por concelho, pesquisa partilhável e acompanhamento na tabela.

- Pacote Python, CLI, HTML autónomo e demonstração em GitHub Pages com exemplos fictícios.
- Cabeçalho cartográfico e galeria de seis vistas. Licença MIT para o código original.
- Testes de estrutura, competências espelhadas, proteção de main, análise estática e publicação de ZIP, HTML e somas SHA-256.
- Auditoria sem exposição de valores detetados nos registos.

## Atlas interativo
Mapa Leaflet com limites municipais, comparação entre zonas, seleção persistente e cartografia de ruas opcional.

## Painel do catálogo
Recolha até ao fim da paginação, tabela com 25 imóveis por página e indicadores calculados sobre os filtros ativos.

Corrigida a ligação ao anúncio oficial para abrir a ficha de cada referência.

Estrutura em seis fases, manual ilustrado, manifesto de versão, sincronização do About, competências espelhadas e fluxo de publicação SemVer.

## Tabela e análise dos anúncios
Vistas de seguimento, mercado e localização com cabeçalhos ordenáveis, colunas configuráveis e fotografias externas. O detalhe, favoritos e ligação oficial passam para a linha. A comparação usa as vendas do INE por tipologia e explica os casos sem referência.

## Verificação e desempenho · 12 de dezembro de 2026

- Reutilização das ligações ao e-Leilões e validação de todas as páginas antes de gravar a listagem.
- Respostas gzip e revalidação HTTP do catálogo. O mapa carrega a pedido.
- Reutilização de linhas, ordenação e pesquisa na tabela. Uma ligação partilhada pode mostrar uma coluna que estava oculta.
- Comparação de «T6 ou superior» com T4 ou mais. Exclusão de fichas antigas e verificação do distrito nos concelhos homónimos.
- Medição local da API e da interface com `python tools/medir_painel.py`.

## Repositório · 12 de dezembro de 2026

Criado o repositório [LegendaryLionMan/ia-leiloes](https://github.com/LegendaryLionMan/ia-leiloes) com o histórico do projeto. O README inclui instruções para clonar o código e consultar as verificações no GitHub Actions.
