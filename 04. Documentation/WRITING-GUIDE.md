# Technical Writing Guide

Use this guide whenever you write or update user manuals, READMEs, release guides, or skill instructions (`TPL-007`).

---

## 1. Core Writing Rules

- **Lead with the condition.** Put "If …" or "When …" before the action so readers know whether a step applies.
- **Put warnings before the action.** Place a `> [!WARNING]` callout directly above commands that spend API quota, overwrite user files, or alter remote GitHub settings.
- **One action per numbered step.** Split compound steps instead of chaining three unrelated commands into one sentence.
- **Prefer active voice.** Name who or what performs the action (`cli build` writes `dist/`, rather than `dist/` is written).
- **Use canonical terms.** Follow [`04. Documentation/GLOSSARY.md`](GLOSSARY.md) instead of mixing synonyms across docs and UI labels.
- **Keep facts separate from assumptions.** Mark results as **observed** only after running and reading output in the current session.

---

## 2. Soft Readability Targets (`--advisory`)

`cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- docs --advisory` flags dense prose for review without breaking CI:

| Element | Target | Purpose |
| :--- | :--- | :--- |
| Instruction step | `<= 20` words | Keeps procedural steps scannable while typing commands |
| Descriptive sentence | `<= 25` words | Prevents buried conditions or nested clauses |
| Paragraph length | `<= 6` sentences | Keeps sections broken into digestable blocks |

---

## 3. Identificar os efeitos de cada comando

1. Consulta local com `ia-leiloes status`, `ia-leiloes doctor`, `projeto docs` e `security --offline`.
2. Geração local com `ia-leiloes build`, `qa capture` e `qa banner`.
3. Servidor em `127.0.0.1` com `ia-leiloes servir --porta 8765`.
4. Atualização de dados com `ia-leiloes recolher` e `dados ine`.
5. Alterações remotas com `projeto sync-github` e os fluxos de publicação.

## 4. Avisos

Antes de uma operação de escrita identifique o destino e indique como conservar os dados. Distinga a demonstração do HTML pessoal. Avise que as fotografias e o mapa de ruas requerem rede. Explique a autorização necessária antes de publicar ou alterar a configuração do GitHub.
