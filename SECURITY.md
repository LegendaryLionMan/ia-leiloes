# Segurança

Para comunicar uma vulnerabilidade, abra um [aviso privado no GitHub](https://github.com/LegendaryLionMan/ia-leiloes/security/advisories/new). Inclua a versão ou o commit, os passos mínimos, o impacto e uma forma de reproduzir sem dados pessoais. Evite publicar segredos, anúncios integrais e bases locais.

## Limites de confiança

- O servidor escuta em 127.0.0.1. A aplicação serve um catálogo local e não recebe licitações nem credenciais do e-Leilões.
- A recolha consulta a origem por HTTPS. O painel trata textos de anúncios como dados. As imagens remotas e as ruas opcionais originam pedidos externos.
- As demonstrações distribuídas no GitHub e em Pages usam exemplos fictícios. Uma exportação com `--catalogo-local` pode conter textos das fichas. Guarde-a em privado.
- As verificações usam permissões de leitura. Só os trabalhos de publicação recebem as permissões de escrita necessárias. A auditoria identifica o ficheiro e a linha sem imprimir o conteúdo detetado.

Indique na comunicação se o problema afeta a última versão publicada, o ramo principal ou ambos.
