# Arquitetura técnica

O [mapa de módulos](../02.%20Implementation/MODULES.md) identifica os componentes. A interface usa HTML, CSS e JavaScript para os controlos e a cartografia. O módulo Rust `web/painel.rs` é compilado por `build.rs` para WebAssembly e incorporado em `app.js`. A entrada de texto usa UTF-8. Os valores numéricos em falta usam NaN na fronteira do módulo. A seleção distingue os candidatos do mapa dos resultados da tabela. A mediana usa seleção parcial.

A aplicação local serve os ficheiros e as rotas `/api/catalogo` e `/api/zonas`. A primeira devolve a recolha mais recente, os detalhes disponíveis e os valores anteriores. A segunda fornece os nomes para filtrar sem carregar polígonos. Consulte a [implementação](../02.%20Implementation/README.md) para os critérios de atualização.

O servidor calcula a etiqueta HTTP sobre os dados antes da compressão. Usa SHA-256 em hexadecimal minúsculo com dois caracteres por byte. O inventário de componentes e as somas dos anexos usam a mesma representação. A ferramenta de publicação lê os anexos em blocos de 32 KiB.

## Distribuição autónoma

O gerador inclui os estilos, o JavaScript, Leaflet, limites administrativos e um bloco de dados JSON. Os carateres de abertura de etiquetas são escapados para impedir que texto de um anúncio feche o bloco. Em ficheiro local os filtros ficam no fragmento do endereço. Em HTTP usam os parâmetros de pesquisa. Imagens e ruas externas ficam desativadas no ficheiro autónomo.

O modo normal de construção não consulta a base. `--catalogo-local` incorpora um retrato datado para uso pessoal. A geração de Pages e dos anexos usa explicitamente o modo de demonstração. Os ficheiros de saída ficam em dist/. O servidor lê a base em .tmp/ na cópia de trabalho e em .ia-leiloes/ na pasta pessoal numa instalação normal do pacote.

## Referência estatística

O desvio percentual usa a mediana das vendas em €/m² por município e grupo de tipologia nos 12 meses do período do indicador 0012241. O preço usado é o maior entre o mínimo e o lance. O cálculo exige habitação, área positiva e territorialidade coerente. A identificação de direitos parciais é heurística.

## Compatibilidade SQLite

O programa usa um bloqueio de ficheiro durante a recolha. O programa nativo cria uma cópia SQLite com o sufixo `.antes-rust.db` antes de alterar uma base existente. O servidor em 127.0.0.1 aceita pedidos condicionais com ETag e comprime as respostas com gzip. A cache tem em conta o ficheiro WAL e as medianas.

## Compilação partilhada

O módulo [web/wasm.rs](../src/rust/web/wasm.rs) compila a lógica do painel para WebAssembly, valida o cabeçalho binário e exige um único ponto de inserção no JavaScript. O projeto conserva a sua representação de bytes. Assim, o executável e o HTML autónomo usam o mesmo painel sem depender de uma cópia local do boilerplate.
