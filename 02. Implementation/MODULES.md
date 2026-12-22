# Módulos

| Área | Caminho no pacote src/ia_leiloes | Contrato |
|---|---|---|
| Arranque | cli.py e __main__.py | Comandos de operação, versão e diagnóstico |
| Recursos | paths.py | Localizar recursos da cópia de trabalho ou da instalação |
| Recolha | fonte.py | Pedidos HTTPS limitados, validação de páginas e referências |
| Análise | analise.py | Sinais, tipologias, preço por m², desvio e motivo de exclusão |
| Persistência e API | servidor.py | SQLite e respostas HTTP em 127.0.0.1 |
| Distribuição | bundler.py | Incluir a aplicação e os dados escolhidos num único HTML |

A apresentação é partilhada entre a edição local e a autónoma. O ficheiro site/mapa.js fornece o acesso ao pacote incorporado. site/app.js gere filtros, ordenação, colunas e detalhe. As ferramentas em tools/ dependem do pacote e não são carregadas pelo painel.

## Módulos de src/rust/src

`fonte.rs` recolhe os anúncios. `catalogo.rs` gere SQLite e a cópia de segurança. `analise.rs` calcula os indicadores. `servidor.rs` serve o painel e a API em endereço local. `exportar.rs` gera o HTML autónomo.
