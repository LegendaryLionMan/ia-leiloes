//! Recolha e fichas públicas do e-Leilões.

use crate::analise::{resumir, verdadeiro};
use anyhow::{Context, Result, anyhow, bail, ensure};
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};
use reqwest::{blocking::Client, header::ACCEPT, redirect::Policy};
use rusqlite::{Connection, params};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::fmt::Write;
use std::path::Path;
use std::time::Duration;
use time::OffsetDateTime;
use url::form_urlencoded;

const ORIGEM: &str = "https://www.e-leiloes.pt";
const CAMPOS: [&str; 12] = [
    "referencia",
    "titulo",
    "moradaDistrito",
    "moradaConcelho",
    "moradaFreguesia",
    "capa",
    "modalidadeId",
    "dataInicio",
    "valorBase",
    "valorMinimo",
    "lanceAtual",
    "dataFim",
];

fn cliente() -> Result<Client> {
    Ok(Client::builder()
        .timeout(Duration::from_secs(20))
        .pool_max_idle_per_host(4)
        .redirect(Policy::none())
        .no_proxy()
        .build()?)
}

fn grupo_consultas() -> Result<ThreadPool> {
    Ok(ThreadPoolBuilder::new().num_threads(4).build()?)
}

fn obter(cliente: &Client, origem: &str, caminho: &str) -> Result<Value> {
    for tentativa in 0..3 {
        let pedido = cliente
            .get(format!("{origem}{caminho}"))
            .header(ACCEPT, "application/json")
            .send()
            .and_then(|resposta| {
                let estado = resposta.status();
                Ok((estado, resposta.bytes()?))
            });
        let erro = match pedido {
            Ok((estado, corpo)) if estado.as_u16() == 200 => {
                return serde_json::from_slice(&corpo)
                    .context("JSON inválido na resposta do e-Leilões.");
            }
            Ok((estado, _)) if estado.as_u16() < 500 => {
                bail!("Consulta recusada pela origem (HTTP {}).", estado.as_u16());
            }
            Ok((estado, _)) => anyhow!("Origem indisponível (HTTP {}).", estado.as_u16()),
            Err(erro) => erro.into(),
        };
        if tentativa == 2 {
            return Err(erro);
        }
        std::thread::sleep(Duration::from_secs(1 << tentativa));
    }
    unreachable!()
}

fn pagina(obter: &impl Fn(&str) -> Result<Value>, inicio: usize) -> Result<(Vec<Value>, usize)> {
    let parametros = json!({
        "first": inicio,
        "rows": 12,
        "sortField": "dataFim",
        "sortOrder": 1,
        "filters": {"tipo": {"value": 1, "matchMode": "equals"}},
    });
    let consulta = form_urlencoded::Serializer::new(String::new())
        .append_pair("tableParams", &parametros.to_string())
        .finish();
    let resposta = obter(&format!("/api/Eventos/?{consulta}"))?;
    let info = &resposta["pagination"];
    ensure!(
        info["first"].as_u64() == Some(inicio as u64)
            && !verdadeiro(&resposta["errors"])
            && !verdadeiro(&resposta["exception"]),
        "Resposta inválida do e-Leilões. A recolha anterior foi preservada."
    );
    let total = info["total"]
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
        .context("Total inválido na resposta do e-Leilões.")?;
    let itens = resposta["list"]
        .as_array()
        .context("Lista inválida na resposta do e-Leilões.")?;
    Ok((itens.clone(), total))
}

fn referencia(item: &Value) -> Result<&str> {
    item["referencia"]
        .as_str()
        .filter(|v| !v.is_empty())
        .context("Existem referências repetidas ou em falta. Repita a recolha.")
}

fn listar_com(obter: &(impl Fn(&str) -> Result<Value> + Sync)) -> Result<Vec<Value>> {
    let (mut itens, total) = pagina(obter, 0)?;
    let tamanho = itens.len();
    if tamanho == 0 && total == 0 {
        return Ok(itens);
    }
    ensure!(
        tamanho > 0 && tamanho <= total,
        "A primeira página está incompleta."
    );
    let grupo = grupo_consultas()?;
    let partes: Vec<_> = grupo.install(|| {
        (1..=(total - 1) / tamanho)
            .into_par_iter()
            .map(|n| pagina(obter, n * tamanho))
            .collect()
    });
    for parte in partes {
        let (parte, anunciado) = parte?;
        ensure!(
            anunciado == total && parte.len() == tamanho.min(total - itens.len()),
            "A listagem mudou durante a consulta. Repita a recolha."
        );
        itens.extend(parte);
    }

    let mut referencias = HashSet::new();
    for item in &itens {
        ensure!(
            referencias.insert(referencia(item)?),
            "Existem referências repetidas ou em falta. Repita a recolha."
        );
    }
    ensure!(
        referencias.len() == total,
        "A listagem mudou durante a consulta. Repita a recolha."
    );

    let mut lotes = Vec::new();
    for item in itens {
        let tipo = item.get("tipoId").context("Tipo de anúncio em falta.")?;
        if tipo.as_u64() != Some(1) {
            continue;
        }
        let terminado = item
            .get("terminado")
            .context("Estado do anúncio em falta.")?;
        let cancelado = item
            .get("cancelado")
            .context("Estado do anúncio em falta.")?;
        if !verdadeiro(terminado) && !verdadeiro(cancelado) {
            let lote: Map<String, Value> = CAMPOS
                .into_iter()
                .map(|campo| (campo.to_owned(), item[campo].clone()))
                .collect();
            lotes.push(Value::Object(lote));
        }
    }
    Ok(lotes)
}

pub fn listar() -> Result<Vec<Value>> {
    let cliente = cliente()?;
    listar_com(&|caminho| obter(&cliente, ORIGEM, caminho))
}

fn caminho_ficha(referencia: &str) -> String {
    let mut caminho = String::from("/api/Eventos/");
    for b in referencia.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            caminho.push(char::from(b));
        } else {
            write!(caminho, "%{b:02X}").expect("Escrita em memória");
        }
    }
    caminho.push('/');
    caminho
}

fn enriquecer_com(
    lotes: &[Value],
    base: &Path,
    agora: i64,
    obter: &(impl Fn(&str) -> Result<Value> + Sync),
) -> Result<usize> {
    let existentes = {
        let db = Connection::open(base)?;
        db.execute("CREATE TABLE IF NOT EXISTS detalhes(ref TEXT PRIMARY KEY, instante INTEGER, dados TEXT)", [])?;
        let mut consulta = db.prepare("SELECT ref FROM detalhes WHERE instante > ?")?;
        let linhas = consulta.query_map([agora - 86400], |linha| linha.get::<_, String>(0))?;
        linhas.collect::<rusqlite::Result<HashSet<_>>>()?
    };
    let pendentes = lotes
        .iter()
        .map(referencia)
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .filter(|r| !existentes.contains(*r))
        .collect::<Vec<_>>();
    if pendentes.is_empty() {
        return Ok(0);
    }

    let grupo = grupo_consultas()?;
    let mut falhas = 0;
    for bloco in pendentes.chunks(48) {
        let validos: Vec<_> = grupo.install(|| {
            bloco
                .par_iter()
                .filter_map(|&r| {
                    let resposta = obter(&caminho_ficha(r)).ok()?;
                    let item = &resposta["item"];
                    if item["referencia"].as_str() != Some(r) {
                        return None;
                    }
                    let resumo = resumir(item).ok()?;
                    Some((r, serde_json::to_string(&resumo).ok()?))
                })
                .collect()
        });
        falhas += bloco.len() - validos.len();
        // A ligação e a transação de escrita só existem depois de terminar o bloco de pedidos.
        let mut db = Connection::open(base)?;
        let transacao = db.transaction()?;
        {
            let mut inserir =
                transacao.prepare("INSERT OR REPLACE INTO detalhes VALUES (?,?,?)")?;
            for (r, dados) in validos {
                inserir.execute(params![r, agora, dados])?;
            }
        }
        transacao.commit()?;
    }
    Ok(falhas)
}

pub fn enriquecer(lotes: &[Value], base: &Path) -> Result<usize> {
    let cliente = cliente()?;
    enriquecer_com(
        lotes,
        base,
        OffsetDateTime::now_utc().unix_timestamp(),
        &|caminho| obter(&cliente, ORIGEM, caminho),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn parametros(caminho: &str) -> Value {
        let (_, consulta) = caminho.split_once('?').unwrap();
        let (_, parametros) = form_urlencoded::parse(consulta.as_bytes())
            .find(|(k, _)| k == "tableParams")
            .unwrap();
        serde_json::from_str(&parametros).unwrap()
    }

    fn resposta_pagina(inicio: usize, total: usize) -> Value {
        let distritos = ["Faro", "Évora", "Bragança"];
        let lista: Vec<_> = (inicio..(inicio + 12).min(total)).map(|n| json!({
            "referencia": n.to_string(), "tipoId": 1, "terminado": false, "cancelado": false,
            "moradaDistrito": distritos[n % distritos.len()], "campoExtra": "ignorado",
        })).collect();
        json!({"list": lista, "pagination": {"first": inicio, "total": total}})
    }

    fn origem_simulada(
        respostas: Vec<(&'static str, &'static str)>,
    ) -> (String, std::thread::JoinHandle<()>) {
        let servidor = TcpListener::bind("127.0.0.1:0").unwrap();
        let origem = format!("http://{}", servidor.local_addr().unwrap());
        let tarefa = std::thread::spawn(move || {
            for (estado, corpo) in respostas {
                let (mut socket, _) = servidor.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut leitor = BufReader::new(&socket);
                let mut linha = String::new();
                let mut aceita_json = false;
                loop {
                    linha.clear();
                    if leitor.read_line(&mut linha).unwrap() == 0 || linha == "\r\n" {
                        break;
                    }
                    if linha.eq_ignore_ascii_case("accept: application/json\r\n") {
                        aceita_json = true;
                    }
                }
                assert!(aceita_json);
                write!(
                    socket,
                    "HTTP/1.1 {estado}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                    corpo.len()
                )
                .unwrap();
            }
        });
        (origem, tarefa)
    }

    #[test]
    fn consulta_repete_apenas_falhas_transitorias() {
        let cliente = cliente().unwrap();
        let (origem, tarefa) = origem_simulada(vec![
            ("500 Internal Server Error", ""),
            ("503 Service Unavailable", ""),
            ("200 OK", "{\"ok\": true}"),
        ]);
        assert_eq!(obter(&cliente, &origem, "/").unwrap(), json!({"ok": true}));
        tarefa.join().unwrap();

        let (origem, tarefa) = origem_simulada(vec![("403 Forbidden", "")]);
        assert!(
            obter(&cliente, &origem, "/")
                .unwrap_err()
                .to_string()
                .contains("HTTP 403")
        );
        tarefa.join().unwrap();

        let (origem, tarefa) = origem_simulada(vec![("200 OK", "invalido")]);
        assert!(
            obter(&cliente, &origem, "/")
                .unwrap_err()
                .to_string()
                .contains("JSON inválido")
        );
        tarefa.join().unwrap();
    }

    #[test]
    fn todas_as_paginas_na_ordem_e_quatro_pedidos() {
        let ativos = AtomicUsize::new(0);
        let simultaneos = AtomicUsize::new(0);
        let lotes = listar_com(&|caminho| {
            let p = parametros(caminho);
            assert_eq!(p["filters"]["tipo"]["value"], 1);
            assert_eq!(p["filters"]["tipo"]["matchMode"], "equals");
            assert_eq!(p["sortField"], "dataFim");
            assert_eq!(p["rows"], 12);
            let inicio = p["first"].as_u64().unwrap() as usize;
            let n = ativos.fetch_add(1, Ordering::SeqCst) + 1;
            simultaneos.fetch_max(n, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(25));
            ativos.fetch_sub(1, Ordering::SeqCst);
            let mut resposta = resposta_pagina(inicio, 73);
            if inicio == 12 {
                resposta["list"][0]["cancelado"] = json!(true);
                resposta["list"][1]["terminado"] = json!(true);
                resposta["list"][2]["tipoId"] = json!(2);
            }
            Ok(resposta)
        })
        .unwrap();
        let referencias: Vec<_> = lotes
            .iter()
            .map(|l| l["referencia"].as_str().unwrap())
            .collect();
        let esperadas: Vec<_> = (0..73)
            .filter(|n| !(12..=14).contains(n))
            .map(|n| n.to_string())
            .collect();
        assert_eq!(referencias, esperadas);
        assert_eq!(simultaneos.load(Ordering::SeqCst), 4);
        assert_eq!(lotes[0]["moradaDistrito"], "Faro");
        assert_eq!(lotes[1]["moradaDistrito"], "Évora");
        assert_eq!(lotes[2]["moradaDistrito"], "Bragança");
        assert_eq!(lotes[0].as_object().unwrap().len(), CAMPOS.len());
        assert!(lotes[0]["area"].is_null());
        assert_eq!(lotes[0].get("valorMinimo"), Some(&Value::Null));
        assert!(lotes[0].get("campoExtra").is_none());
    }

    #[test]
    fn lista_vazia_e_paginas_incoerentes() {
        assert!(
            listar_com(&|_| Ok(resposta_pagina(0, 0)))
                .unwrap()
                .is_empty()
        );
        for falha in 0..7 {
            let resultado = listar_com(&|caminho| {
                let inicio = parametros(caminho)["first"].as_u64().unwrap() as usize;
                let mut resposta = resposta_pagina(inicio, 13);
                if inicio == 12 {
                    match falha {
                        0 => resposta["list"][0]["referencia"] = json!("0"),
                        1 => resposta["pagination"]["total"] = json!(14),
                        2 => resposta["pagination"]["first"] = json!(13),
                        3 => resposta["list"] = json!([]),
                        4 => resposta["list"][0]["referencia"] = Value::Null,
                        5 => resposta["errors"] = json!(["falha"]),
                        _ => bail!("Pedido em falta."),
                    }
                }
                Ok(resposta)
            });
            assert!(
                resultado.is_err(),
                "Falha {falha} devia invalidar a recolha"
            );
        }
        assert!(
            listar_com(&|_| Ok(json!({"list": [], "pagination": {"first": 0, "total": 5}})))
                .is_err()
        );
    }

    #[test]
    fn reutiliza_fichas_e_repete_falhas_apos_24_horas() {
        let pasta = tempfile::tempdir().unwrap();
        let base = pasta.path().join("fichas.db");
        let lotes: Vec<_> = ["A", "B", "C"]
            .into_iter()
            .map(|r| json!({"referencia": r}))
            .collect();
        let pedidos = Mutex::new(Vec::new());
        let obter = |caminho: &str| {
            let r = caminho.trim_end_matches('/').rsplit('/').next().unwrap();
            pedidos.lock().unwrap().push(r.to_owned());
            if r == "C" {
                bail!("Pedido em falta.");
            }
            Ok(json!({"item": {"referencia": "A", "areaUtilPrivativa": 95}}))
        };
        let agora = 100000;
        assert_eq!(enriquecer_com(&lotes, &base, agora, &obter).unwrap(), 2);
        pedidos.lock().unwrap().sort();
        assert_eq!(*pedidos.lock().unwrap(), ["A", "B", "C"]);
        pedidos.lock().unwrap().clear();
        assert_eq!(
            enriquecer_com(&lotes, &base, agora + 86399, &obter).unwrap(),
            2
        );
        pedidos.lock().unwrap().sort();
        assert_eq!(*pedidos.lock().unwrap(), ["B", "C"]);
        let db = Connection::open(&base).unwrap();
        let dados: String = db
            .query_row("SELECT dados FROM detalhes WHERE ref='A'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(&dados).unwrap()["area"], 95);
        let total: i64 = db
            .query_row("SELECT COUNT(*) FROM detalhes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total, 1);
        drop(db);
        pedidos.lock().unwrap().clear();
        assert_eq!(
            enriquecer_com(&lotes[..1], &base, agora + 86400, &obter).unwrap(),
            0
        );
        assert_eq!(*pedidos.lock().unwrap(), ["A"]);
        assert_eq!(
            caminho_ficha("Nº A/B+%"),
            "/api/Eventos/N%C2%BA%20A%2FB%2B%25/"
        );
    }

    #[test]
    fn transacoes_por_blocos_fora_dos_pedidos() {
        let pasta = tempfile::tempdir().unwrap();
        let base = pasta.path().join("fichas.db");
        let lotes: Vec<_> = (0..97)
            .map(|n| json!({"referencia": n.to_string()}))
            .collect();
        let obter = |caminho: &str| {
            let r = caminho.trim_end_matches('/').rsplit('/').next().unwrap();
            let n = r.parse::<usize>().unwrap();
            let db = Connection::open(&base).unwrap();
            db.busy_timeout(Duration::from_secs(5)).unwrap();
            db.execute_batch("BEGIN IMMEDIATE").unwrap();
            let total: i64 = db
                .query_row("SELECT COUNT(*) FROM detalhes", [], |linha| linha.get(0))
                .unwrap();
            assert_eq!(total, (n / 48 * 48) as i64);
            db.execute_batch("ROLLBACK").unwrap();
            Ok(json!({"item": {"referencia": r}}))
        };
        assert_eq!(enriquecer_com(&lotes, &base, 100000, &obter).unwrap(), 0);
        let db = Connection::open(&base).unwrap();
        let total: i64 = db
            .query_row("SELECT COUNT(*) FROM detalhes", [], |linha| linha.get(0))
            .unwrap();
        assert_eq!(total, 97);
    }
}
