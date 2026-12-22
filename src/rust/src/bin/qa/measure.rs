use super::browser::{Browser, Network};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::io::Read;
use std::time::{Duration, Instant};

fn median(times: &mut [f64]) -> f64 {
    times.sort_by(f64::total_cmp);
    (times[(times.len() - 1) / 2] + times[times.len() / 2]) / 2.0
}

fn api(url: &str) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .http1_only()
        .pool_max_idle_per_host(0)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()?;
    let mut times = Vec::new();
    let mut body = Vec::new();
    let mut gzip = false;
    for _ in 0..22 {
        let start = Instant::now();
        let response = client
            .get(format!("{url}/api/catalogo"))
            .header("Accept-Encoding", "gzip")
            .header("Connection", "close")
            .send()?
            .error_for_status()?;
        ensure!(
            response.status() == 200,
            "Resposta HTTP inesperada: {}",
            response.status()
        );
        gzip = response
            .headers()
            .get("Content-Encoding")
            .is_some_and(|v| v == "gzip");
        body = response.bytes()?.to_vec();
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let catalog: Value = if gzip {
        let mut data = Vec::new();
        flate2::read::GzDecoder::new(&body[..]).read_to_end(&mut data)?;
        serde_json::from_slice(&data)?
    } else {
        serde_json::from_slice(&body)?
    };
    let lots = catalog["lotes"]
        .as_array()
        .context("Resposta sem imóveis")?;
    ensure!(
        !lots.is_empty(),
        "É preciso recolher o catálogo antes da medição."
    );
    println!("{} imóveis · {} bytes transferidos", lots.len(), body.len());
    println!(
        "Recolha · {}",
        catalog["atualizado"].as_str().unwrap_or_default()
    );
    println!("Primeiro pedido · {:.2} ms", times[0]);
    println!("Pedidos seguintes · {:.2} ms", median(&mut times[2..]));
    Ok(())
}

fn memory(pid: u32) -> Result<f64> {
    let mut command;
    let factor = if cfg!(windows) {
        command = std::process::Command::new("powershell");
        command.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("(Get-Process -Id {pid} -ErrorAction Stop).WorkingSet64"),
        ]);
        1024.0 * 1024.0
    } else {
        command = std::process::Command::new("ps");
        command.args(["-o", "rss=", "-p", &pid.to_string()]);
        1024.0
    };
    let output = command.output()?;
    ensure!(
        output.status.success(),
        "Falha na leitura da memória residente do PID {pid}"
    );
    Ok(String::from_utf8(output.stdout)?.trim().parse::<f64>()? / factor)
}

fn table(url: &str) -> Result<()> {
    let mut browser = Browser::new(1440, 950, "light", Network::LocalOnly)?;
    browser.open(url)?;
    browser.until("Boolean(document.querySelector('.titulo'))")?;
    for (name, selector) in [
        ("Concelho", "[data-ordem=local]"),
        ("Valor mínimo", "[data-ordem=preco]"),
        ("Pesquisa", "[name=texto]"),
        ("Detalhe", ".titulo"),
        ("Favorito", ".seguir"),
    ] {
        let result = browser.eval(&format!(
            r#"(() => {{
            const times = [];
            for (let n=0; n<24; n++) {{
                const start = performance.now();
                const target = document.querySelector({});
                if (target.type === 'search') {{
                    target.value = n % 2 ? '' : 'apart';
                    target.dispatchEvent(new Event('input', {{bubbles:true}}));
                }} else target.click();
                void document.body.offsetHeight;
                times.push(performance.now()-start);
            }}
            return times;
        }})()"#,
            json!(selector)
        ))?;
        let mut times: Vec<f64> = serde_json::from_value(result)?;
        println!("{name} · {:.2} ms", median(&mut times[4..]));
    }
    browser.clean()
}

pub fn run(address: &str, pid: Option<u32>, api_only: bool) -> Result<()> {
    let url = url::Url::parse(address)?;
    let authority = address
        .strip_prefix("http://")
        .and_then(|v| v.split('/').next());
    ensure!(
        authority.is_some_and(|v| v == "127.0.0.1"
            || v.strip_prefix("127.0.0.1:")
                .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))),
        "--url deve indicar um servidor HTTP em 127.0.0.1."
    );
    ensure!(
        url.scheme() == "http"
            && url.host_str() == Some("127.0.0.1")
            && url.username().is_empty()
            && url.password().is_none()
            && url.path() == "/"
            && url.query().is_none()
            && url.fragment().is_none(),
        "--url deve indicar um servidor HTTP em 127.0.0.1."
    );
    ensure!(pid != Some(0), "--pid exige um PID positivo.");
    let url = address.trim_end_matches('/');
    println!("Servidor · {url}");
    if let Some(pid) = pid {
        println!("Memória residente antes da API · {:.2} MiB", memory(pid)?);
    }
    api(url)?;
    if let Some(pid) = pid {
        println!("Memória residente após a API · {:.2} MiB", memory(pid)?);
    } else {
        println!("Memória residente · indique o PID de um servidor separado.");
    }
    if !api_only {
        table(url)?;
        if let Some(pid) = pid {
            println!("Memória residente após a tabela · {:.2} MiB", memory(pid)?);
        }
    }
    println!("Fonte externa · medição separada da recolha, sem pedidos nesta execução.");
    Ok(())
}
