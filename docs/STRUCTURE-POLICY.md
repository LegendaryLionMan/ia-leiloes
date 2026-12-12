# Organização

A raiz contém o ponto de entrada e os documentos de navegação. A interface vive em site/, a automação em tools/, os testes em tests/ e as decisões em docs/. A pasta .github/ guarda os fluxos de integração e modelos de colaboração. Dados recolhidos, capturas de verificação e material temporário ficam em .tmp/, excluída do Git. AGENTS.md concentra as instruções comuns aos assistentes.
As seis fases numeradas de 00 a 05 alojam requisitos, planeamento, implementação, testes, manual e publicação. docs/ mantém esta política canónica. qa_screenshots/ contém apenas imagens selecionadas para documentação.
dados/ contém a referência estatística identificada e datada do INE. As fotografias são servidas pela origem. A análise de cada anúncio é da responsabilidade de analise.py.
fonte.py gere as ligações públicas e a paginação do e-Leilões. servidor.py coordena recolhas, SQLite e HTTP. tools/medir_painel.py usa o catálogo local e um navegador temporário, sem alterar as preferências pessoais.
