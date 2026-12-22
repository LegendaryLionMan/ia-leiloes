use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[path = "qa/banner.rs"]
mod banner;
#[path = "qa/browser.rs"]
mod browser;
#[path = "qa/measure.rs"]
mod measure;
#[path = "qa/scenarios.rs"]
mod scenarios;

#[derive(Parser)]
#[command(about = "Ensaios e medição do IA Leilões em Chromium")]
struct Options {
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Executar os testes de interface e HTML autónomo.
    Test,
    /// Gerar as seis capturas da demonstração.
    Capture,
    /// Gerar o cabeçalho da documentação.
    Banner,
    /// Medir a API e as interações da tabela.
    Medir {
        #[arg(long)]
        url: Option<String>,
        #[arg(long, requires = "url")]
        pid: Option<u32>,
        #[arg(long)]
        so_api: bool,
    },
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn application() -> Result<PathBuf> {
    let path = match std::env::var_os("IA_LEILOES_BIN") {
        Some(path) => std::path::absolute(path)?,
        None => std::env::current_exe()?
            .with_file_name(format!("ia-leiloes{}", std::env::consts::EXE_SUFFIX)),
    };
    ensure!(
        path.is_file(),
        "Compile ia-leiloes ou defina IA_LEILOES_BIN: {}",
        path.display()
    );
    Ok(path)
}

struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn app_command(base: &Path) -> Result<Command> {
    let mut command = Command::new(application()?);
    command
        .current_dir(base.parent().context("Caminho da base inválido")?)
        .env("IA_LEILOES_DB", base)
        .env("IA_LEILOES_MEDIANAS", root().join("dados/medianas.json"));
    Ok(command)
}

fn build(base: &Path, path: &Path, private: bool) -> Result<String> {
    let mut command = app_command(base)?;
    command.args(["build", "--out"]).arg(path);
    if private {
        command.arg("--catalogo-local");
    }
    let output = command.output()?;
    ensure!(
        output.status.success(),
        "Falha na exportação: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    url::Url::from_file_path(path)
        .map(|url| url.to_string())
        .map_err(|()| anyhow::anyhow!("Endereço de ficheiro inválido"))
}

fn serve(base: &Path) -> Result<(ChildGuard, String)> {
    start_server(app_command(base)?)
}

fn start_server(mut command: Command) -> Result<(ChildGuard, String)> {
    use std::io::{BufRead, BufReader};
    use std::sync::mpsc;
    let mut child = ChildGuard(
        command
            .args(["servir", "--porta", "0"])
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?,
    );
    let (sender, receiver) = mpsc::channel();
    let pipe = child.0.stdout.take().context("Saída do servidor")?;
    std::thread::spawn(move || {
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            if let Some(address) = line
                .split_whitespace()
                .find(|v| v.starts_with("http://127.0.0.1:"))
            {
                let _ = sender.send(address.trim_end_matches('/').to_owned());
            }
        }
    });
    let address = receiver
        .recv_timeout(Duration::from_secs(15))
        .context("O servidor não apresentou o endereço local")?;
    Ok((child, address))
}

fn main() -> Result<()> {
    match Options::parse().action {
        Action::Test => scenarios::test(),
        Action::Capture => scenarios::capture(),
        Action::Banner => banner::renderizar(),
        Action::Medir { url, pid, so_api } => {
            if let Some(url) = url {
                measure::run(&url, pid, so_api)
            } else {
                ensure!(pid.is_none(), "--pid exige --url");
                let mut command = Command::new(application()?);
                command.current_dir(root());
                for var in ["IA_LEILOES_DB", "IA_LEILOES_MEDIANAS"] {
                    if let Some(path) = std::env::var_os(var) {
                        command.env(var, std::path::absolute(path)?);
                    }
                }
                let (server, url) = start_server(command)?;
                measure::run(&url, Some(server.0.id()), so_api)
            }
        }
    }
}
