use anyhow::{Result, ensure};
use percent_encoding::percent_decode_str;
use regex::Regex;
use serde_json::{Value, json};
use std::{fs, path::Path, sync::LazyLock};

static LINKS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(!?)\[([^\]]*)\]\(([^)]+)\)").unwrap());
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<(/?)([a-z][\w-]*)([^>]*)>").unwrap());
static ATTR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)([\w-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).unwrap()
});
fn ancora(s: &str) -> String {
    s.trim()
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_".contains(*c))
        .collect::<String>()
        .replace(' ', "-")
}
fn verificar_link(p: &Path, link: &str, recurso: bool, erros: &mut Vec<String>) {
    let endereco = percent_decode_str(link).decode_utf8_lossy();
    if endereco.starts_with("data:") {
        return;
    }
    if endereco.starts_with("//") || url::Url::parse(&endereco).is_ok() {
        if recurso {
            erros.push(format!("{} · recurso externo {endereco}", p.display()));
        }
        return;
    }
    let (nome, alvo) = endereco.split_once('#').unwrap_or((&endereco, ""));
    let nome = nome.split('?').next().unwrap();
    let ficheiro = if nome.is_empty() {
        p.to_path_buf()
    } else {
        p.parent().unwrap().join(nome)
    };
    if !ficheiro.exists() {
        if !nome.starts_with("dist/") && !nome.starts_with(".tmp/") {
            erros.push(format!("{} · destino inexistente {nome}", p.display()));
        }
    } else if !alvo.is_empty() && ficheiro.extension().is_some_and(|s| s == "md") {
        let doc = fs::read_to_string(&ficheiro).unwrap_or_default();
        if !doc.lines().any(|l| l.starts_with('#') && ancora(l) == alvo)
            && !doc.contains(&format!("id=\"{alvo}\""))
        {
            erros.push(format!("{} · secção inexistente {link}", p.display()));
        }
    }
}
fn html(p: &Path, s: &str, offline: bool, erros: &mut Vec<String>) {
    let mut pilha = Vec::new();
    for tag in TAG.captures_iter(s) {
        let nome = tag[2].to_lowercase();
        if &tag[1] == "/" {
            if let Some(i) = pilha.iter().rposition(|(n, _): &(String, bool)| n == &nome) {
                pilha.truncate(i);
            }
            continue;
        }
        let attrs: std::collections::HashMap<_, _> = ATTR
            .captures_iter(&tag[3])
            .map(|a| {
                (
                    a[1].to_lowercase(),
                    a.get(2)
                        .or(a.get(3))
                        .or(a.get(4))
                        .unwrap()
                        .as_str()
                        .to_owned(),
                )
            })
            .collect();
        let attr = |k: &str| attrs.get(k).map(String::as_str).unwrap_or("").trim();
        let oculto = attr("aria-hidden") == "true" || pilha.last().is_some_and(|(_, h)| *h);
        if nome == "img" && attr("alt").is_empty() && !oculto {
            erros.push(format!("{} · imagem sem texto alternativo", p.display()));
        }
        if nome == "svg"
            && !oculto
            && attr("aria-label").is_empty()
            && attr("aria-labelledby").is_empty()
        {
            let resto = &s[tag.get(0).unwrap().end()..];
            let svg = resto.split("</svg>").next().unwrap_or("");
            if !svg.contains("<title>")
                && !(pilha.iter().any(|(n, _)| n == "figure")
                    && resto
                        .split("</figure>")
                        .next()
                        .unwrap_or("")
                        .contains("<figcaption"))
            {
                erros.push(format!("{} · SVG sem legenda", p.display()));
            }
        }
        let recurso = match nome.as_str() {
            "a" | "link" => attr("href"),
            "img" | "script" | "iframe" | "source" | "video" | "audio" => attr("src"),
            _ => "",
        };
        if !recurso.is_empty() {
            verificar_link(p, recurso, offline && nome != "a", erros);
        }
        if !matches!(
            nome.as_str(),
            "img" | "br" | "hr" | "meta" | "input" | "source" | "link" | "area" | "path"
        ) && !tag[3].ends_with('/')
        {
            pilha.push((nome, oculto));
        }
    }
}
fn markdown(p: &Path, s: &str, erros: &mut Vec<String>, avisos: &mut Vec<Value>) {
    let mut bloco = false;
    let mut mermaid = false;
    let mut passos = 0;
    let mut cabecalho = s.starts_with("---");
    let historico = matches!(
        p.file_name().and_then(|v| v.to_str()),
        Some("CHANGELOG.md" | "BUG_REPORT.md" | "PROJECT-REVIEW.md")
    );
    let mut corpo = String::new();
    for (i, l) in s.lines().enumerate() {
        let l = l.trim();
        if cabecalho {
            if i != 0 && l == "---" {
                cabecalho = false;
            }
            continue;
        }
        if l.starts_with("~~~") || l.starts_with("```") {
            if !bloco && l.ends_with("mermaid") {
                mermaid = true;
            }
            bloco = !bloco;
            continue;
        }
        if bloco {
            continue;
        }
        if mermaid && !l.is_empty() {
            if l.starts_with('#') {
                erros.push(format!("{} · diagrama sem explicação", p.display()));
            }
            mermaid = false;
        }
        for trecho in l.split('`').step_by(2) {
            corpo.push_str(trecho);
        }
        corpo.push('\n');
        for m in LINKS.captures_iter(l) {
            if &m[1] == "!" && m[2].trim().is_empty() {
                erros.push(format!("{} · imagem sem descrição", p.display()));
            }
            verificar_link(p, &m[3], false, erros);
        }
        if historico || l.starts_with(['|', '#']) {
            continue;
        }
        let passo = l
            .split_once(". ")
            .is_some_and(|(v, _)| v.parse::<usize>().is_ok());
        passos = if passo { passos + 1 } else { 0 };
        let mut aviso = |r: &str| avisos.push(json!({"path":p,"line":i+1,"rule":r}));
        if passos == 7 {
            aviso("advisory.procedure_too_long");
        }
        if passo && l.split_whitespace().count() > 21 {
            aviso("advisory.step_too_long");
        }
        if l.split(['.', '?', '!'])
            .any(|frase| frase.split_whitespace().count() > 25)
        {
            aviso("advisory.sentence_too_long");
        }
        if l.split_whitespace().count() > 90 {
            aviso("advisory.paragraph_too_long");
        }
    }
    if mermaid {
        erros.push(format!("{} · diagrama sem explicação", p.display()));
    }
    html(p, &corpo, false, erros);
}

fn estrutura() -> Result<()> {
    let estado: Value = serde_json::from_slice(&fs::read("project-status.json")?)?;
    let fase = super::texto(&estado["fase"])?;
    ensure!(
        Path::new(fase).is_dir()
            && fase.starts_with(super::texto(&estado["stage"])?)
            && estado["boilerplate"]
                .as_array()
                .is_some_and(|v| v.len() == 2),
        "Fase ou modelos inválidos"
    );
    for (dir, ficheiros) in [
        ("00. Requirements", "REQUIREMENTS"),
        ("01. Planning", "PLAN IDEAS PROJECT-REVIEW"),
        ("02. Implementation", "README MODULES"),
        ("03. Testing", "TESTING BUG_REPORT"),
        (
            "04. Documentation",
            "USER_MANUAL TECHNICAL SKILLS STRUCTURE-POLICY GIT-WORKFLOW DEVELOPMENT HARNESS-RULES BOILERPLATE-UPGRADES WRITING-GUIDE VISUAL-GUIDE GLOSSARY",
        ),
        ("05. Go-Live", "RELEASE"),
    ] {
        for nome in ficheiros.split_whitespace() {
            let p = format!("{dir}/{nome}.md");
            ensure!(fs::metadata(&p)?.len() > 80, "Documento incompleto {p}");
        }
    }
    for p in ["CLAUDE.md", "GEMINI.md", ".github/copilot-instructions.md"] {
        let s = fs::read_to_string(p)?;
        ensure!(
            s.len() < 500 && s.contains("AGENTS.md"),
            "Rever apontador {p}"
        );
    }
    let readme = fs::read_to_string("README.md")?;
    ensure!(
        readme
            .find("04.%20Documentation/header-banner.png")
            .is_some_and(|i| i < 180),
        "Cabeçalho do README em falta"
    );
    let png = fs::read("04. Documentation/header-banner.png")?;
    ensure!(
        png.get(16..24) == Some(&[0, 0, 8, 192, 0, 0, 2, 208]),
        "Dimensões do cabeçalho"
    );
    let mut imagens = 0;
    for entrada in fs::read_dir("qa_screenshots")? {
        let nome = entrada?.file_name().to_string_lossy().into_owned();
        if nome.starts_with('0') && nome.ends_with(".png") {
            ensure!(readme.contains(&nome), "Falta {nome} no README");
            imagens += 1;
        }
    }
    ensure!(imagens == 6, "Galeria incompleta");
    Ok(())
}
pub fn validar(advisory: bool, como_json: bool) -> Result<()> {
    let mut erros = vec![];
    let mut avisos = vec![];
    let files = super::saida(
        "git",
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let mut agentes = 0;
    for nome in files.split('\0').filter(|v| !v.is_empty()) {
        let p = Path::new(nome);
        if !p.is_file() {
            continue;
        }
        if nome.ends_with(".py") || nome.ends_with("pyproject.toml") {
            erros.push(format!("RUST-01 · ficheiro Python inesperado {nome}"));
        }
        let raiz = nome.split('/').next().unwrap();
        if !matches!(
            raiz,
            ".agents"
                | ".github"
                | ".githooks"
                | ".gitignore"
                | ".gitattributes"
                | ".editorconfig"
                | "AGENTS.md"
                | "README.md"
                | "CHANGELOG.md"
                | "LICENSE"
                | "SECURITY.md"
                | ".security-ignore.json"
                | "GEMINI.md"
                | "CLAUDE.md"
                | "project-status.json"
                | "dados"
                | "docs"
                | "site"
                | "src"
                | "tools"
                | "qa_screenshots"
                | "00. Requirements"
                | "01. Planning"
                | "02. Implementation"
                | "03. Testing"
                | "04. Documentation"
                | "05. Go-Live"
        ) {
            erros.push(format!("Ficheiro fora da estrutura {nome}"));
        }
        if let Some(sufixo) = nome
            .strip_prefix(".agents/skills/")
            .or_else(|| nome.strip_prefix(".github/skills/"))
        {
            agentes += 1;
            ensure!(
                fs::read(format!(".agents/skills/{sufixo}"))?
                    == fs::read(format!(".github/skills/{sufixo}"))?,
                "Competências diferentes {sufixo}"
            );
        }
        if nome.ends_with(".md") {
            markdown(p, &fs::read_to_string(p)?, &mut erros, &mut avisos);
        }
        if nome.starts_with("site/") && nome.ends_with(".html") {
            html(p, &fs::read_to_string(p)?, true, &mut erros);
        }
    }
    ensure!(agentes > 0, "Competências em falta");
    estrutura()?;
    if como_json {
        println!("{}", json!({"errors":erros,"advisory":avisos}));
    } else {
        for e in &erros {
            eprintln!("{e}");
        }
        if advisory {
            for a in &avisos {
                println!("{a}");
            }
        }
        println!(
            "Documentação · {} erros, {} sugestões",
            erros.len(),
            avisos.len()
        );
    }
    ensure!(advisory || erros.is_empty(), "Rever a documentação");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn referencias() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("README.md");
        fs::write(&p, "# Título").unwrap();
        let mut erros = vec![];
        markdown(
            &p,
            "[ok](#título) [não](#outra) [falta](x.md) [gerado](dist/)\n```mermaid\nA-->B\n```\n## Fim",
            &mut erros,
            &mut vec![],
        );
        assert_eq!(erros.len(), 3);
    }
    #[test]
    fn acessibilidade() {
        let mut erros = vec![];
        html(
            Path::new("index.html"),
            r#"<link href="https://invalid/a.css"><script src="https://invalid/app.js"></script><a href="https://invalid">ok</a><img src="missing.png"><svg></svg><span aria-hidden="true"><svg></svg></span>"#,
            true,
            &mut erros,
        );
        assert_eq!(erros.len(), 5);
    }
    #[test]
    fn legibilidade() {
        let mut avisos = vec![];
        let s = format!(
            "1. {}\n2. B\n3. C\n4. D\n5. E\n6. F\n7. G",
            "texto ".repeat(30)
        );
        markdown(Path::new("guia.md"), &s, &mut vec![], &mut avisos);
        assert_eq!(avisos.len(), 3);
    }
}
