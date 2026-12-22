# Revisão de 12 de dezembro de 2026

O projeto segue os dois modelos de LegendaryLionMan. As revisões e versões estão no manifesto.

| Referência | O que foi adotado | Adaptação ao IA Leilões |
|---|---|---|
| WebApp v1.0.1 | Pacote src, CLI, HTML autónomo, Playwright, identidade visual, seis fases, galeria e competências | A tabela continua central. O detalhe expande a linha. A instalação local permite recolher anúncios. |
| M5Stack StopWatch v1.7.0 | Trabalho por ramos, proteção antes do envio, reservas, consulta de versões, notas categorizadas, Pages e validação de anexos | A demonstração ocupa o lugar do portal de dispositivos. O pacote inclui HTML e fontes Python. |
| Ambos | Licença MIT, instruções para vários assistentes, modelos de problemas e de pedidos de integração | Manuais e mensagens em português europeu. A política canónica permanece em docs/ por convenção do projeto. |

O projeto usa os mecanismos de manutenção aplicáveis à web. O firmware, a telemetria de dispositivos, a gestão de uma família de relógios e a integração opcional MiniMax ficam fora do produto. Não se substituem fontes de leilões por dados de demonstração na instalação local.

Antes de cada nova versão, rever o inventário com `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- upgrade --plan`.
