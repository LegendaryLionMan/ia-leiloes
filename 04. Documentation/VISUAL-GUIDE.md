# Visual & Accessibility Guide

Use this guide whenever you add diagrams, screenshots, icons, inline SVGs, or offline HTML views (`TPL-008`).

---

## 1. Diagram + Written Equivalent Rule

Every Mermaid diagram or structural illustration **must** sit next to a written equivalent (numbered steps, a summary table, or concise bullets) in the same section. Screen readers, plain-text diffs, and PDF exports must carry the exact same information without relying on rendered pixels.

---

## 2. Images, SVGs, and Screenshots

| Visual Element | Accessibility Requirement | Verification |
| :--- | :--- | :--- |
| Markdown / HTML `<img>` | Non-empty, descriptive `alt` text explaining the state shown | `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- docs` |
| Informative inline `<svg>` | `aria-label`, `aria-labelledby`, inner `<title>`, or enclosing `<figcaption>` | `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- docs` |
| Decorative inline `<svg>` | `aria-hidden="true"` (on `<svg>` or an enclosing wrapper) | `cargo run --locked --manifest-path src/rust/Cargo.toml --bin projeto -- docs` |
| Header banner (`2240×720`) | Check dimensions and legibility | `projeto docs` and visual review |
| 6-shot `qa_screenshots/` | Generated deterministically across Mobile, Tablet, Desktop, and Offline views | `cargo run --locked --manifest-path src/rust/Cargo.toml --bin qa -- capture` |

---

## 3. Cross-Device & Zero-CDN Offline Rules

- Check mobile (`360–767px`), tablet (`768–1023px`) and desktop (`>= 1024px / 1200px+`, three panes). Avoid horizontal overflow. Primary controls need tap targets of at least 44 × 44 px.
- Keep scripts, fonts and stylesheets local in `site/` and `dist/`. Check the offline HTML with `ia-leiloes build`. Run `projeto docs` to detect external assets in `site/*.html`.
- **Accessible contrast & motion**: support `:root[data-theme="..."]` themes with zero-FOUC boot, `>= 4.5:1` text contrast, keyboard navigation, and `prefers-reduced-motion`.
