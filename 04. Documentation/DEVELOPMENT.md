# Desenvolvimento com Rust

Instale Rust estável com Cargo e um compilador C para a biblioteca SQLite incluída. Em Linux, instale os cabeçalhos do OpenSSL e `pkg-config`. Para testar o navegador, instale Chrome, Edge ou Chromium. Se a deteção automática falhar, indique o executável em `CHROME_BIN`. Use Git e a CLI `gh` autenticada para operações remotas.

Na raiz do repositório, prepare o destino WebAssembly e compile todas as ferramentas.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --manifest-path src/rust/Cargo.toml --bins
```

O programa distribuível é `src/rust/target/release/ia-leiloes`, com a extensão `.exe` em Windows. O utilizador final precisa apenas desse ficheiro e do navegador. As ferramentas de manutenção funcionam na cópia de trabalho.

## Verificação

```sh
cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- doctor --offline
cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- verify
cargo fmt --manifest-path src/rust/Cargo.toml -- --check
cargo clippy --locked --manifest-path src/rust/Cargo.toml --all-targets -- -D warnings
```

`verify` verifica a versão, os documentos e a segurança. Gera o HTML de demonstração e executa os testes Cargo e os cenários em Chromium. Para medir o programa otimizado use `src/rust/target/release/qa medir` com uma base preenchida. Pode indicar uma base com `IA_LEILOES_DB` ou medir um servidor já em execução com `--url http://127.0.0.1:8765 --pid PID`.

### Verificação dos fluxos

O [CodeQL](../.github/workflows/codeql.yml) analisa Rust, JavaScript e os fluxos do GitHub Actions nos pedidos de integração, em cada envio para `main` e à segunda-feira. Mantenha uma única configuração de análise no repositório. A configuração predefinida do GitHub impede o envio de resultados deste fluxo.

Para repetir a auditoria com rede, instale as versões de cargo-audit e zizmor indicadas em [security-scan.yml](../.github/workflows/security-scan.yml). Execute `cargo run --locked --manifest-path src/rust/Cargo.toml --bin security -- --fail-on high`. Se faltar uma ferramenta ou o relatório for inválido, a publicação fica bloqueada. Para verificar apenas os fluxos locais, execute `zizmor --offline .github/workflows`.

## Preparação de dados

> [!WARNING]
> Sem `--out`, os comandos substituem os dados de referência do projeto. Comece por escrever na pasta de ensaio.

```sh
cargo run --locked --manifest-path src/rust/Cargo.toml --bin dados -- ine --ficheiro resposta.json --out .tmp/medianas.json
cargo run --locked --manifest-path src/rust/Cargo.toml --bin dados -- mapa distritos.geojson concelhos.geojson --out .tmp/territorio.json
```

Sem `--ficheiro`, a ferramenta consulta o INE e faz até três tentativas em caso de falha transitória. Use `--out .tmp/medianas.json` para comparar o resultado com a série anterior. Verifique o indicador 0012241, a unidade, os 12 meses e o território. A preparação de limites aceita polígonos e multipolígonos com os campos `Distrito` e `Concelho`. A substituição da cartografia exige 18 distritos e 278 concelhos. Depois de alterar os dados, recompile para distribuir os recursos atualizados.

## Manutenção

Execute os comandos seguintes a partir de `src/rust/`. Para o diagnóstico sem rede, acrescente `--offline`.

```sh
cargo run --locked --bin projeto -- status
cargo run --locked --bin projeto -- lock --status
cargo run --locked --bin projeto -- hooks
cargo run --locked --bin projeto -- docs --advisory
cargo run --locked --bin deps-check -- --offline --markdown
```

> [!WARNING]
> `qa capture` substitui a galeria e `qa banner` substitui o cabeçalho. Reveja as imagens antes de as incluir no Git. `projeto sync-github` atualiza a descrição, a página e os tópicos do repositório remoto.
