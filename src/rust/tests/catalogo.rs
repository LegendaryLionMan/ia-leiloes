use anyhow::{Context, Result};
use ia_leiloes::{
    catalogo::{self, Catalogo},
    exportar,
};
use reqwest::blocking::Client;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};

const ANTES: &str = "2026-10-11T00:00:00Z";
const AGORA: &str = "2026-10-12T00:00:00Z";
fn cli(pasta: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_ia-leiloes"));
    c.current_dir(pasta)
        .env("IA_LEILOES_DB", pasta.join("catalogo.db"))
        .env_remove("IA_LEILOES_MEDIANAS");
    c
}
fn pacote(html: &str) -> Result<Value> {
    Ok(serde_json::from_str(
        html.split_once("id=\"pacote\">")
            .context("pacote")?
            .1
            .split_once("</script>")
            .context("script")?
            .0,
    )?)
}
#[test]
fn exportacao_isolada() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let p = tmp.path();
    for cmd in ["doctor", "status", "--version"] {
        assert!(cli(p).arg(cmd).output()?.status.success());
    }
    let out = p.join("catálogo local.html");
    let build = |local: bool| {
        let mut c = cli(p);
        c.args(["build", "--out"]).arg(&out);
        if local {
            c.arg("--catalogo-local");
        }
        c.output()
    };
    assert!(!build(true)?.status.success());
    assert!(!out.exists());
    let titulo = "</script><script>throw 1</script>";
    let base = p.join("catalogo.db");
    catalogo::guardar(
        &base,
        &[json!({"referencia":"LO000-PRIVADO","titulo":titulo})],
    )?;
    assert!(build(true)?.status.success());
    let s = fs::read_to_string(&out)?;
    assert!(!s.contains(titulo));
    assert_eq!(pacote(&s)?["dados"]["lotes"][0]["titulo"], titulo);
    assert!(build(false)?.status.success());
    let s = fs::read_to_string(&out)?;
    assert!(!s.contains("LO000-PRIVADO"));
    assert!(!s.contains("/* PAINEL_WASM */"));
    let dados = &pacote(&s)?["dados"];
    assert_eq!(dados, &exportar::demonstracao()?);
    assert_eq!(dados["lotes"].as_array().unwrap().len(), 36);
    let antes = fs::read(&base)?;
    assert!(
        !cli(p)
            .args(["build", "--out", "catalogo.db"])
            .output()?
            .status
            .success()
    );
    let _lock = catalogo::reservar(&base)?;
    let blocked = cli(p).arg("recolher").output()?;
    assert!(
        !blocked.status.success() && String::from_utf8_lossy(&blocked.stderr).contains("em curso")
    );
    assert_eq!(fs::read(&base)?, antes);
    Ok(())
}
struct Servidor(Child, String, Client);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Servidor {
    fn iniciar(p: &Path) -> Result<Self> {
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(8))
            .build()?;
        let mut child = cli(p);
        if p.join("ine.json").exists() {
            child.env("IA_LEILOES_MEDIANAS", p.join("ine.json"));
        }
        let mut s = Self(
            child
                .args(["servir", "--porta", "0"])
                .stdout(Stdio::piped())
                .spawn()?,
            String::new(),
            client,
        );
        let linha = BufReader::new(s.0.stdout.take().unwrap())
            .lines()
            .next()
            .context("Servidor")??;
        s.1 = linha
            .split_whitespace()
            .last()
            .unwrap()
            .trim_end_matches('/')
            .to_owned();
        assert!(s.1.starts_with("http://127.0.0.1:"));
        Ok(s)
    }
    fn get(&self, rota: &str) -> reqwest::blocking::RequestBuilder {
        self.2.get(format!("{}/{}", self.1, rota))
    }
    fn reler(&self, etag: &str) -> Result<(String, Value)> {
        let r = self
            .get("api/catalogo")
            .header("If-None-Match", etag)
            .send()?;
        assert_eq!(r.status(), 200);
        let tag = r.headers()["etag"].to_str()?.to_owned();
        assert_ne!(tag, etag);
        Ok((tag, r.json()?))
    }
}
#[test]
fn catalogo_vazio_e_base_corrompida() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let p = tmp.path();
    let s = Servidor::iniciar(p)?;
    let (_, v) = s.reler("")?;
    assert_eq!(v, json!({"atualizado":null,"lotes":[]}));
    assert!(!p.join("catalogo.db").exists());
    fs::write(p.join("catalogo.db"), "inválido")?;
    let r = s.get("api/catalogo").send()?;
    assert_eq!(r.status(), 500);
    assert!(!r.text()?.contains(p.to_str().unwrap()));
    assert_eq!(s.get("api/zonas").send()?.status(), 200);
    assert_eq!(fs::read_to_string(p.join("catalogo.db"))?, "inválido");
    Ok(())
}
#[test]
fn revalidar_recursos_e_compressao() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let s = Servidor::iniciar(tmp.path())?;
    for (rota, conteudo) in [
        ("", exportar::INDEX),
        ("territorio.json", exportar::TERRITORIO),
        ("leaflet/leaflet.js", exportar::LEAFLET),
        ("leaflet/leaflet.css", exportar::LEAFLET_CSS),
        ("mapa.js", exportar::MAPA),
        ("app.js", exportar::APP),
        ("estilo.css", exportar::ESTILO),
        ("api/catalogo", r#"{"atualizado":null,"lotes":[]}"#),
    ] {
        let r = s.get(rota).header("Accept-Encoding", "br, gzip").send()?;
        assert_eq!(r.status(), 200);
        assert_eq!(r.headers()["content-encoding"], "gzip");
        assert_eq!(r.headers()["vary"], "Accept-Encoding");
        if rota == "api/catalogo" {
            assert_eq!(r.headers()["cache-control"], "private, no-cache");
            assert_eq!(
                r.headers()["etag"],
                r#"W/"79eedeff235be6cb450da4458dbe15516da0fffd875d7f49193c7d07770cc841""#
            );
        }
        let etag = r.headers()["etag"].clone();
        let mut texto = String::new();
        flate2::read::GzDecoder::new(r).read_to_string(&mut texto)?;
        assert_eq!(texto, conteudo);
        let res = s.get(rota).header("If-None-Match", &etag).send()?;
        assert_eq!(res.status(), 304);
        assert_eq!(res.headers()["etag"], etag);
        assert!(res.bytes()?.is_empty());
    }
    let zonas: Value = s.get("api/zonas").send()?.json()?;
    let zonas = zonas.as_object().unwrap();
    assert_eq!(zonas.len(), 18);
    assert_eq!(
        zonas
            .values()
            .map(|z| z.as_array().unwrap().len())
            .sum::<usize>(),
        278
    );
    Ok(())
}
#[test]
fn historico_wal_e_mediana() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let p = tmp.path();
    let base = p.join("catalogo.db");
    let ine = p.join("ine.json");
    let serie = |taxa: u32| json!({"periodo":"T1","zonas":{"tavira":{"T2":taxa}}}).to_string();
    fs::write(&ine, serie(3000))?;
    let db = Connection::open(&base)?;
    db.execute_batch("CREATE TABLE recolhas(id INTEGER PRIMARY KEY, instante TEXT,dados TEXT); CREATE TABLE detalhes(ref TEXT PRIMARY KEY, instante INTEGER,dados TEXT);")?;
    let inserir = |data: &str, valor: i32| {
        db.execute("INSERT INTO recolhas(instante,dados) VALUES(?1,?2)",params![data,json!([{"referencia":"A","valorMinimo":valor,"moradaConcelho":"Tavira","subtipo":"Apartamento","tipologia":"T2","area":80}]).to_string()])
    };
    inserir(ANTES, 200000)?;
    let s = Servidor::iniciar(p)?;
    let (tag, _) = s.reler("")?;
    inserir(AGORA, 190000)?;
    let (tag, v) = s.reler(&tag)?;
    assert_eq!(
        v["lotes"][0]["anterior"],
        json!({"instante":ANTES,"valorMinimo":200000,"lanceAtual":null})
    );
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;")?;
    let antes = fs::read(&base)?;
    db.execute(
        "INSERT INTO detalhes VALUES ('A',unixepoch(?1),'{\"area\":97}')",
        [AGORA],
    )?;
    assert_eq!(fs::read(&base)?, antes);
    let (tag, v) = s.reler(&tag)?;
    assert_eq!(v["lotes"][0]["area"], 97);
    db.execute("UPDATE detalhes SET instante=unixepoch(?1)", [ANTES])?;
    let (tag, v) = s.reler(&tag)?;
    assert_eq!(v["lotes"][0]["area"], 80);
    fs::write(&ine, serie(3900) + "\n")?;
    let (_, v) = s.reler(&tag)?;
    assert_eq!(v["lotes"][0]["mercado"]["taxa"].as_f64(), Some(3900.));
    assert_eq!(
        v,
        Catalogo {
            base,
            medianas: Some(ine)
        }
        .painel()?
    );
    Ok(())
}
