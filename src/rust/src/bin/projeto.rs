use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

#[path = "projeto/documentacao.rs"]
mod documentacao;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    acao: Acao,
}
#[derive(Subcommand)]
enum Acao {
    Status {
        #[arg(long)]
        offline: bool,
    },
    Version,
    Doctor {
        #[arg(long)]
        offline: bool,
    },
    Upgrade {
        #[arg(long)]
        plan: bool,
        #[arg(long, conflicts_with = "plan")]
        check: bool,
    },
    Lock {
        #[arg(long)]
        status: bool,
        #[arg(long)]
        owner: Option<String>,
        #[arg(long, default_value = "")]
        note: String,
    },
    Unlock {
        #[arg(long)]
        owner: String,
    },
    Hooks,
    SyncGithub,
    Build,
    Docs {
        #[arg(long)]
        advisory: bool,
        #[arg(long)]
        json: bool,
    },
    Check,
    Verify,
}
fn executar(app: &str, args: &[&str]) -> Result<()> {
    ensure!(
        Command::new(app)
            .args(args)
            .status()
            .with_context(|| app.to_string())?
            .success(),
        "{app} falhou {args:?}"
    );
    Ok(())
}
fn saida(app: &str, args: &[&str]) -> Result<String> {
    let out = Command::new(app).args(args).output()?;
    ensure!(
        out.status.success(),
        "{app} falhou. {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}
fn ferramenta(nome: &str, args: &[&str]) -> Result<()> {
    let mut op = vec![
        "run",
        "--quiet",
        "--locked",
        "--manifest-path",
        "src/rust/Cargo.toml",
        "--bin",
        nome,
        "--",
    ];
    op.extend(args);
    executar("cargo", &op)
}
fn texto(v: &Value) -> Result<&str> {
    v.as_str().context("Manifesto inválido")
}
fn reserva(p: &Path, dono: &str, nota: Option<&str>) -> Result<()> {
    ensure!(!dono.trim().is_empty(), "Indique o responsável");
    if let Some(n) = nota {
        fs::create_dir_all(p.parent().context("Pasta")?)?;
        let f = fs::File::create_new(p)
            .context("Não foi possível reservar. Consulte lock --status.")?;
        let inicio = time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)?;
        serde_json::to_writer(f, &json!({"responsavel":dono,"tarefa":n,"inicio":inicio}))?;
    } else if p.try_exists()? {
        let v: Value = serde_json::from_slice(&fs::read(p)?)?;
        ensure!(
            v["responsavel"] == dono,
            "A reserva pertence a outra sessão"
        );
        fs::remove_file(p)?;
    }
    Ok(())
}
fn modelos(estado: &Value, offline: bool, plan: bool) -> Result<()> {
    for b in estado["boilerplate"]
        .as_array()
        .context("Modelos em falta")?
    {
        let repo = texto(b.get("repo").unwrap_or(&b["repositorio"]))?;
        let versao = texto(b.get("version").unwrap_or(&b["versao"]))?;
        let rev = texto(b.get("revision").unwrap_or(&b["revisao"]))?;
        println!("{repo} · {versao} · {rev:.8}");
        if offline {
            continue;
        }
        let tag = saida(
            "gh",
            &[
                "release", "view", "-R", repo, "--json", "tagName", "--jq", ".tagName",
            ],
        )?;
        if tag.trim_start_matches('v') != versao.trim_start_matches('v') {
            println!("Versão publicada {tag} · https://github.com/{repo}/compare/{versao}...{tag}");
        }
        if plan {
            println!(
                "{}",
                saida(
                    "gh",
                    &[
                        "api",
                        &format!("repos/{repo}/compare/{rev}...main"),
                        "--jq",
                        ".files[].filename"
                    ]
                )?
            );
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    std::env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let estado: Value = serde_json::from_slice(&fs::read("project-status.json")?)?;
    let github = &estado["github"];
    let repo = texto(&github["repositorio"])?;
    let tag = format!("v{}", texto(&estado["versao"])?);
    let p = Path::new(".tmp/sessao.json");
    let acao = Cli::parse().acao;
    match acao {
        Acao::Docs { advisory, json } => documentacao::validar(advisory, json)?,
        Acao::Lock { status: true, .. } => println!(
            "{}",
            if p.try_exists()? {
                fs::read_to_string(p)?
            } else {
                "Sem reserva local.".to_owned()
            }
        ),
        Acao::Lock { owner, note, .. } => {
            reserva(p, &owner.context("Indique --owner")?, Some(&note))?
        }
        Acao::Unlock { owner } => reserva(p, &owner, None)?,
        Acao::Hooks => executar("git", &["config", "--local", "core.hooksPath", ".githooks"])?,
        Acao::SyncGithub => {
            let origem = saida("git", &["remote", "get-url", "origin"])?;
            ensure!(
                [
                    format!("https://github.com/{repo}"),
                    format!("git@github.com:{repo}")
                ]
                .iter()
                .any(|url| url == origem.trim_end_matches(".git")),
                "Origem incompatível com o manifesto"
            );
            let mut args = vec![
                "repo",
                "edit",
                repo,
                "--description",
                texto(&github["descricao"])?,
                "--homepage",
                texto(&github["homepage"])?,
            ];
            for t in github["topicos"].as_array().context("Tópicos")? {
                args.extend(["--add-topic", texto(t)?]);
            }
            executar("gh", &args)?;
        }
        Acao::Version => println!("{tag}"),
        Acao::Upgrade { plan, .. } => modelos(&estado, false, plan)?,
        Acao::Status { offline } | Acao::Doctor { offline } => {
            println!(
                "IA Leilões {tag} · {} · {}",
                texto(&estado["fase"])?,
                texto(&estado["focus"])?
            );
            if matches!(acao, Acao::Doctor { .. }) {
                ferramenta("ia-leiloes", &["doctor"])?;
                ferramenta("release", &["check-tag", &tag])?;
            }
            if p.try_exists()? {
                println!("{}", fs::read_to_string(p)?);
            }
            if !offline {
                let remote = saida("git", &["ls-remote", "origin", "refs/heads/main"])?;
                let sha = remote
                    .split_whitespace()
                    .next()
                    .context("Ramo remoto em falta")?;
                println!("Ramo remoto · {sha:.8}");
                if sha != saida("git", &["rev-parse", "HEAD"])? {
                    println!("HEAD difere de origin/main.");
                }
                let locks = saida(
                    "gh",
                    &[
                        "issue",
                        "list",
                        "-R",
                        repo,
                        "--label",
                        "in-work",
                        "--json",
                        "number,title",
                        "--jq",
                        ".[] | [.number,.title] | @tsv",
                    ],
                )?;
                println!(
                    "{}",
                    if locks.is_empty() {
                        "Sem reservas no GitHub."
                    } else {
                        &locks
                    }
                );
            }
            modelos(&estado, offline, false)?;
        }
        Acao::Build => ferramenta("ia-leiloes", &["build"])?,
        Acao::Verify | Acao::Check => {
            ferramenta("release", &["check-tag", &tag])?;
            documentacao::validar(false, false)?;
            ferramenta("security", &["--offline", "--fail-on", "high"])?;
            if matches!(acao, Acao::Verify) {
                ferramenta("ia-leiloes", &["build"])?;
                executar(
                    "cargo",
                    &["test", "--locked", "--manifest-path", "src/rust/Cargo.toml"],
                )?;
                ferramenta("qa", &["test"])?;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn exclusao_mutua() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sessao.json");
        super::reserva(&p, "A", Some("ensaio")).unwrap();
        assert!(super::reserva(&p, "B", Some("outra")).is_err());
        assert!(super::reserva(&p, "B", None).is_err());
        super::reserva(&p, "A", None).unwrap();
        assert!(!p.exists());
    }
}
