# Atualizar a partir dos modelos

Execute `python tools/project.py version` para comparar as versões registadas com as versões publicadas. Use `python tools/project.py upgrade --plan` para listar as diferenças entre cada revisão de referência e o respetivo ramo principal.

Analise cada mudança aplicável num ramo isolado. Preserve o esquema do catálogo e o idioma. Atualize a origem no manifesto apenas depois de rever a diferença e testar a adaptação. As consultas de atualização são de leitura. O código e as permissões do projeto nunca são substituídos automaticamente.

Para propor uma melhoria comum, retire referências aos anúncios e utilize o modelo de problema «Melhoria reutilizável».
