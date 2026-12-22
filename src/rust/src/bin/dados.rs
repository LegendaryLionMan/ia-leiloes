use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand};
use geo::{Geometry, MapCoords, Simplify, Validation};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const INE: &str = "https://www.ine.pt/ine/json_indicador/pindica.jsp?op=2&varcd=0012241&lang=PT";
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    comando: Acao,
}
#[derive(Subcommand)]
enum Acao {
    /// Atualizar as medianas municipais a partir do INE ou de uma resposta guardada.
    Ine {
        #[arg(long)]
        ficheiro: Option<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Simplificar os limites CAOP a partir de dois ficheiros GeoJSON.
    Mapa {
        distritos: PathBuf,
        concelhos: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect()
}
fn consultar_ine(url: &str) -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!(
            "IA-Leiloes/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/LegendaryLionMan/ia-leiloes)"
        ))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()?;
    let mut attempt = 0;
    loop {
        let response = client
            .get(url)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .and_then(reqwest::blocking::Response::text);
        match response {
            Ok(body) => return Ok(body),
            Err(err)
                if attempt < 2
                    && (err.is_timeout()
                        || err.is_connect()
                        || err.is_request()
                        || err.is_body()
                        || err.status().is_some_and(|s| s.is_server_error())) =>
            {
                std::thread::sleep(Duration::from_secs(1 << attempt));
                attempt += 1;
            }
            Err(err) => return Err(err).context(
                "Não foi possível consultar o INE. Pode usar --ficheiro com uma resposta guardada.",
            ),
        }
    }
}

fn converter(dados: &Value) -> Result<Value> {
    let s = &dados[0];
    ensure!(s["IndicadorCod"] == "0012241", "Indicador inesperado");
    let desc = normal(s["IndicadorDsg"].as_str().unwrap_or_default())
        .split_whitespace()
        .collect::<String>();
    ensure!(
        desc.contains("€/m²") && desc.contains("12meses"),
        "Esperava vendas em euros por m² nos últimos 12 meses"
    );
    let periodo = s["UltimoPref"]
        .as_str()
        .filter(|p| !p.is_empty())
        .context("Período em falta")?;
    let mut codigos = BTreeMap::<String, BTreeSet<&str>>::new();
    let mut zonas = json!({});
    for linha in s["Dados"][periodo]
        .as_array()
        .context("Período sem dados")?
    {
        let c = linha["geocod"]
            .as_str()
            .context("Código geográfico em falta")?;
        if c.len() != 7 || !c.as_bytes()[3..].iter().all(u8::is_ascii_digit) {
            continue;
        }
        let nome = normal(linha["geodsg"].as_str().context("Concelho em falta")?);
        codigos.entry(nome.clone()).or_default().insert(c);
        let t = match linha["dim_3"].as_str() {
            Some("1") => "T0/T1",
            Some("2") => "T2",
            Some("3") => "T3",
            Some("4") => "T4+",
            _ => continue,
        };
        let v = &linha["valor"];
        if let Some(v) = v
            .as_f64()
            .or_else(|| v.as_str()?.parse().ok())
            .filter(|v| v.is_finite() && *v > 0.)
        {
            zonas[&nome][t] = json!(v);
        }
    }
    let mut territorios = json!({});
    zonas.as_object_mut().unwrap().retain(|nome, _| {
        let ids = &codigos[nome];
        if ids.len() != 1 {
            return false;
        }
        territorios[nome] = json!(ids.first());
        true
    });
    ensure!(
        !zonas.as_object().unwrap().is_empty(),
        "Resposta sem referências municipais"
    );
    Ok(
        json!({"indicador":"0012241","fonte":INE,"periodo":periodo,"zonas":zonas,"territorios":territorios}),
    )
}

fn nome(s: &str) -> String {
    let mut inicio = true;
    let mut texto = String::new();
    for c in s.chars() {
        if inicio {
            texto.extend(c.to_uppercase())
        } else {
            texto.extend(c.to_lowercase())
        }
        inicio = !c.is_alphabetic();
    }
    texto
        .replace(" Do ", " do ")
        .replace(" Da ", " da ")
        .replace(" De ", " de ")
}
fn poligono(v: &Value) -> Result<geo::Polygon<f64>> {
    let mut aneis = Vec::new();
    for anel in v.as_array().context("Anéis em falta")? {
        let coords: Vec<Vec<f64>> = serde_json::from_value(anel.clone())?;
        ensure!(
            coords.len() >= 4
                && coords.iter().all(|p| p.len() >= 2)
                && coords.first() == coords.last(),
            "Anel inválido"
        );
        aneis.push(geo::LineString::from(
            coords.into_iter().map(|p| (p[0], p[1])).collect::<Vec<_>>(),
        ));
    }
    let mut aneis = aneis.into_iter();
    Ok(geo::Polygon::new(
        aneis.next().context("Polígono vazio")?,
        aneis.collect(),
    ))
}
fn geojson(g: &Geometry<f64>) -> Result<Value> {
    let coords = |p: &geo::Polygon<f64>| {
        std::iter::once(p.exterior())
            .chain(p.interiors())
            .map(|r| r.0.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    Ok(match g {
        Geometry::Polygon(p) => json!({"type":"Polygon","coordinates":coords(p)}),
        Geometry::MultiPolygon(m) => {
            json!({"type":"MultiPolygon","coordinates":m.0.iter().map(coords).collect::<Vec<_>>()})
        }
        _ => bail!("Geometria inesperada"),
    })
}
fn simplificar(v: &Value) -> Result<Value> {
    let c = &v["coordinates"];
    let g = match v["type"].as_str() {
        Some("Polygon") => Geometry::Polygon(poligono(c)?),
        Some("MultiPolygon") => Geometry::MultiPolygon(geo::MultiPolygon(
            c.as_array()
                .filter(|a| !a.is_empty())
                .context("Sem polígonos")?
                .iter()
                .map(poligono)
                .collect::<Result<Vec<_>>>()?,
        )),
        _ => bail!("Esperava polígonos CAOP"),
    };
    let simples = match &g {
        Geometry::Polygon(p) => Geometry::Polygon(p.simplify(0.002)),
        Geometry::MultiPolygon(p) => Geometry::MultiPolygon(p.simplify(0.002)),
        _ => bail!("Esperava polígonos CAOP"),
    };
    // O arredondamento pode desfazer ilhas pequenas ou criar interseções.
    for forma in [&simples, &g] {
        let reduzida = forma.map_coords(|p| geo::Coord {
            x: (p.x * 1e4).round() / 1e4,
            y: (p.y * 1e4).round() / 1e4,
        });
        if reduzida.is_valid() {
            return geojson(&reduzida);
        }
    }
    ensure!(g.is_valid(), "Polígono inválido na origem");
    geojson(&g)
}
fn preparar(origem: &Path, campo: &str) -> Result<Vec<Value>> {
    let dados: Value = serde_json::from_slice(&fs::read(origem)?)?;
    let lista = dados["features"]
        .as_array()
        .filter(|v| !v.is_empty())
        .context("GeoJSON sem zonas")?;
    lista.iter().map(|f|{
        let prop=|k:&str|f["properties"][k].as_str().map(nome).with_context(||format!("Campo em falta {k}"));
        let zona=prop(campo)?;
        let distrito=prop("Distrito")?;
        let geometria=simplificar(&f["geometry"]).with_context(||zona.clone())?;
        Ok(json!({"type":"Feature","properties":{"nome":zona,"distrito":distrito},"geometry":geometria}))
    }).collect()
}
fn gravar(out: &Path, valor: &Value) -> Result<()> {
    let pai = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(pai)?;
    let mut f = tempfile::NamedTempFile::new_in(pai)?;
    serde_json::to_writer(&mut f, valor)?;
    f.flush()?;
    f.persist(out)?;
    Ok(())
}
fn main() -> Result<()> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    match Cli::parse().comando {
        Acao::Ine { ficheiro, out } => {
            let s = match ficheiro {
                Some(p) => fs::read_to_string(p)?,
                None => consultar_ine(INE)?,
            };
            let dados = converter(&serde_json::from_str(s.trim_start_matches('\u{feff}'))?)?;
            gravar(
                &out.unwrap_or_else(|| raiz.join("dados/medianas.json")),
                &dados,
            )?;
            println!(
                "Referências disponíveis em {} concelhos.",
                dados["zonas"].as_object().unwrap().len()
            );
        }
        Acao::Mapa {
            distritos,
            concelhos,
            out,
        } => {
            let d = preparar(&distritos, "Distrito")?;
            let c = preparar(&concelhos, "Concelho")?;
            ensure!(
                c.iter().all(|zona| d
                    .iter()
                    .any(|regiao| regiao["properties"]["nome"] == zona["properties"]["distrito"])),
                "Distrito desconhecido"
            );
            if out.is_none() {
                ensure!(
                    d.len() == 18 && c.len() == 278,
                    "Cobertura continental incompleta"
                );
            }
            gravar(
                &out.unwrap_or_else(|| raiz.join("site/territorio.json")),
                &json!({"distritos":d,"concelhos":c}),
            )?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ine_repete_falha_transitoria() {
        use std::{
            io::{BufRead, BufReader},
            net::TcpListener,
        };
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = server.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            for status in ["503 Service Unavailable", "200 OK"] {
                let (mut socket, _) = server.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut lines = BufReader::new(&socket).lines().map_while(Result::ok);
                assert!(lines.any(|l| l.is_empty()));
                write!(
                    socket,
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: 2\r\n\r\n[]"
                )
                .unwrap();
            }
        });
        assert_eq!(consultar_ine(&format!("http://{addr}/")).unwrap(), "[]");
        handle.join().unwrap();
    }

    #[test]
    fn ine_ignora_totais_e_homonimos() {
        let l = |codigo: &str, nome: &str, tipo: &str, valor: &str| json!({"geocod":codigo,"geodsg":nome,"dim_3":tipo,"valor":valor});
        let mut v = json!([{"IndicadorCod":"0012241","IndicadorDsg":"Vendas nos últimos 12 meses (€/ m²)","UltimoPref":"T1","Dados":{"T1":[
            l("1500814","Tavira","2","3310"),l("150081401","Tavira","2","100"),l("1500814","Tavira","T","99"),l("1500814","Tavira","3","NaN"),
            l("1500806","Lagoa","1","20"),l("1501806","Lagoa","1","30")]}}]);
        assert_eq!(
            converter(&v).unwrap()["zonas"],
            json!({"tavira":{"T2":3310.0}})
        );
        v[0]["IndicadorCod"] = json!("0");
        assert!(converter(&v).is_err());
        v[0]["IndicadorCod"] = json!("0012241");
        v[0]["IndicadorDsg"] = json!("Total");
        assert!(converter(&v).is_err());
    }
    #[test]
    fn limites() {
        assert_eq!(nome("VILA NOVA DE GAIA"), "Vila Nova de Gaia");
        let p = json!({"type":"Polygon","coordinates":[[[0.,0.],[1.,0.],[1.,1.],[0.,0.]]]});
        assert!(simplificar(&p).is_ok());
        assert!(simplificar(&json!({"type":"Point","coordinates":[0,1]})).is_err());
    }
}
