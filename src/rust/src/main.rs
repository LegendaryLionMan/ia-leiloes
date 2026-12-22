use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use ia_leiloes::{
    catalogo::{self, Catalogo},
    exportar, fonte, servidor,
};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(version, about = "IA Leilões · Observatório imobiliário")]
struct Opcoes {
    /// Caminho do catálogo SQLite.
    #[arg(long, global = true, env = "IA_LEILOES_DB")]
    base: Option<PathBuf>,
    /// Série municipal do INE em JSON.
    #[arg(long, global = true, env = "IA_LEILOES_MEDIANAS")]
    medianas: Option<PathBuf>,
    #[command(subcommand)]
    acao: Option<Acao>,
}

#[derive(Subcommand)]
enum Acao {
    /// Atualizar o catálogo local.
    Recolher,
    /// Abrir o servidor local.
    #[command(alias = "serve")]
    Servir {
        #[arg(long, alias = "port", default_value_t = 8765)]
        porta: u16,
    },
    /// Gerar HTML autónomo com exemplos ou com o catálogo pessoal.
    Build {
        #[arg(long)]
        catalogo_local: bool,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Validar a instalação.
    Doctor,
    /// Apresentar a fase e a versão.
    Status,
}

fn local() -> Result<PathBuf> {
    Ok(std::env::home_dir()
        .context("Indique a pasta pessoal ou use --base.")?
        .join(".ia-leiloes"))
}

fn dados(base: Option<PathBuf>, medianas: Option<PathBuf>) -> Result<Catalogo> {
    let projeto = Path::new("src/ia_leiloes/paths.py").is_file()
        && Path::new("project-status.json").is_file();
    let base = match base {
        Some(p) => p,
        None => {
            let pessoal = local()?.join("catalogo.db");
            let copia = PathBuf::from(".tmp/catalogo.db");
            if projeto && copia.try_exists()? {
                ensure!(
                    !pessoal.try_exists()?,
                    "Existem dois catálogos. Escolha um com --base ou IA_LEILOES_DB."
                );
                copia
            } else if projeto && !pessoal.try_exists()? {
                copia
            } else {
                pessoal
            }
        }
    };
    let medianas = medianas.or_else(|| projeto.then(|| PathBuf::from("dados/medianas.json")));
    Ok(Catalogo {
        base: std::path::absolute(base)?,
        medianas,
    })
}

fn recolher(base: &Path) -> Result<()> {
    let _reserva = catalogo::reservar(base)?;
    println!("A consultar o e-Leilões…");
    let lotes = fonte::listar()?;
    catalogo::guardar(base, &lotes)?;
    println!("Recolha concluída com {} imóveis.", lotes.len());
    let falhas = fonte::enriquecer(&lotes, base)?;
    if falhas > 0 {
        println!("Fichas por atualizar na próxima recolha: {falhas}.");
    }
    Ok(())
}

fn executar(op: Opcoes) -> Result<()> {
    match op.acao {
        Some(Acao::Status | Acao::Doctor) => {
            let estado: serde_json::Value =
                serde_json::from_str(include_str!("../../../project-status.json"))?;
            println!(
                "IA Leilões {} · {} · {}",
                env!("CARGO_PKG_VERSION"),
                estado["fase"].as_str().unwrap_or_default(),
                estado["focus"].as_str().unwrap_or_default()
            );
            if matches!(op.acao, Some(Acao::Doctor)) {
                ensure!(
                    estado["versao"] == env!("CARGO_PKG_VERSION"),
                    "Versão incoerente com o manifesto."
                );
                catalogo::ler_serie(op.medianas.as_deref())?;
                let limites = serde_json::from_str(exportar::TERRITORIO)?;
                ensure!(
                    exportar::zonas(&limites).as_object().unwrap().len() == 18,
                    "Cartografia incompleta."
                );
                println!("Instalação verificada.");
            }
        }
        Some(Acao::Build {
            catalogo_local,
            out,
        }) => {
            let nome = if catalogo_local {
                "ia-leiloes-local.html"
            } else {
                "ia-leiloes.html"
            };
            let destino = out.unwrap_or_else(|| Path::new("dist").join(nome));
            ensure!(
                destino.extension().is_some_and(
                    |ext| ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm")
                ),
                "Escolha um ficheiro HTML de destino."
            );
            let painel = if catalogo_local {
                dados(op.base, op.medianas)?.painel()?
            } else {
                exportar::demonstracao()?
            };
            exportar::construir(&destino, painel)?;
            println!("{}", destino.display());
        }
        Some(Acao::Recolher) => recolher(&dados(op.base, op.medianas)?.base)?,
        acao => {
            let catalogo = dados(op.base, op.medianas)?;
            let abrir = acao.is_none();
            if abrir && !catalogo.base.try_exists()? {
                recolher(&catalogo.base)?;
            }
            let porta = match acao {
                Some(Acao::Servir { porta }) => porta,
                _ => 8765,
            };
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?
                .block_on(servidor::servir(catalogo, porta, abrir))?;
        }
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    if let Err(erro) = executar(Opcoes::parse()) {
        eprintln!("Erro: {erro:#}");
        if std::env::args_os().len() == 1 && std::io::stdin().is_terminal() {
            eprintln!("Prima Enter para sair.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
