# Módulos

Os caminhos seguintes partem de [src/rust](../src/rust/).

| Componente | Responsabilidade |
|---|---|
| `src/main.rs` | Comandos, caminhos locais e arranque no Windows |
| `src/fonte.rs` | Consulta, paginação, validação e recuperação de pedidos |
| `src/catalogo.rs` | SQLite, histórico, bloqueio exclusivo e cópia de segurança |
| `src/analise.rs` | Sinais de risco, tipologias, área e comparação municipal |
| `src/servidor.rs` | Serviço HTTP local, compressão, ETag e cache |
| `src/exportar.rs` | Demonstração, inclusão dos recursos e exportação privada |
| `web/painel.rs`, `web/wasm.rs` e `build.rs` | Compilação para WebAssembly, seleção, preços, ordenação numérica e indicadores |
| `src/bin/dados.rs` | Conversão das medianas do INE e dos polígonos CAOP |
| `src/bin/qa.rs` | Automatização do Chromium, galeria, cabeçalho e desempenho |
| `src/bin/projeto.rs` | Reservas, diagnóstico, documentos, verificação e integração com GitHub |
| `src/bin/security.rs` e `src/bin/deps-check.rs` | Segurança, inventário CycloneDX e atualização de dependências |
| `src/bin/release.rs` | Versão, histórico, preparação e validação dos anexos |

Em [site](../site/), o JavaScript gere o DOM, o endereço, as preferências, a ordenação linguística em português e a integração com Leaflet. O ficheiro fonte `app.js` recebe o módulo compilado durante a construção. O navegador usa a cópia servida pela aplicação ou incorporada no HTML.
