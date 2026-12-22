use crate::catalogo::{Catalogo, com_sufixo};
use crate::exportar::*;
use anyhow::Result;
use axum::{
    Router,
    body::{Body, Bytes},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use flate2::{Compression, write::GzEncoder};
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

struct Recurso {
    tipo: &'static str,
    dados: Bytes,
    comprimido: Bytes,
    etiqueta: String,
}

impl Recurso {
    fn novo(tipo: &'static str, dados: Bytes) -> Result<Self> {
        let mut gzip = GzEncoder::new(Vec::new(), Compression::new(3));
        gzip.write_all(&dados)?;
        Ok(Self {
            tipo,
            comprimido: gzip.finish()?.into(),
            etiqueta: format!("W/\"{}\"", crate::hexadecimal(&Sha256::digest(&dados))),
            dados,
        })
    }

    fn resposta(&self, headers: &HeaderMap) -> Response {
        let mut resposta = Response::builder()
            .header(header::CACHE_CONTROL, "private, no-cache")
            .header(header::VARY, "Accept-Encoding")
            .header(header::ETAG, &self.etiqueta);
        if headers
            .get_all(header::IF_NONE_MATCH)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(','))
            .map(str::trim)
            .any(|v| {
                v == "*" || v.trim_start_matches("W/") == self.etiqueta.trim_start_matches("W/")
            })
        {
            return resposta
                .status(StatusCode::NOT_MODIFIED)
                .body(Body::empty())
                .unwrap();
        }
        let gzip = headers
            .get_all(header::ACCEPT_ENCODING)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(','))
            .any(|v| v.trim().eq_ignore_ascii_case("gzip"));
        let corpo = if gzip {
            resposta = resposta.header(header::CONTENT_ENCODING, "gzip");
            &self.comprimido
        } else {
            &self.dados
        };
        resposta
            .header(header::CONTENT_TYPE, self.tipo)
            .body(Body::from(corpo.clone()))
            .unwrap()
    }
}

#[derive(PartialEq)]
struct Versao {
    tamanho: u64,
    alterado: SystemTime,
    criado: Option<SystemTime>,
}

fn versao(caminho: &Path) -> io::Result<Option<Versao>> {
    match caminho.metadata() {
        Ok(m) => Ok(Some(Versao {
            tamanho: m.len(),
            alterado: m.modified()?,
            criado: m.created().ok(),
        })),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

const JSON: &str = "application/json; charset=utf-8";

struct Cache {
    catalogo: Catalogo,
    ultima: Option<([Option<Versao>; 3], Recurso)>,
}

impl Cache {
    fn obter(&mut self, headers: &HeaderMap) -> Result<Response> {
        let chave = [
            versao(&self.catalogo.base)?,
            versao(&com_sufixo(&self.catalogo.base, "-wal"))?,
            self.catalogo
                .medianas
                .as_deref()
                .map(versao)
                .transpose()?
                .flatten(),
        ];
        if let Some((anterior, recurso)) = &self.ultima
            && anterior == &chave
        {
            return Ok(recurso.resposta(headers));
        }
        let dados = serde_json::to_vec(&self.catalogo.painel()?)?;
        let recurso = Recurso::novo(JSON, dados.into())?;
        let resposta = recurso.resposta(headers);
        self.ultima = Some((chave, recurso));
        Ok(resposta)
    }
}

pub async fn servir(catalogo: Catalogo, porta: u16, abrir: bool) -> Result<()> {
    let cache = Arc::new(Mutex::new(Cache {
        catalogo,
        ultima: None,
    }));
    let mut app = Router::new().route(
        "/api/catalogo",
        get(move |headers: HeaderMap| {
            let cache = Arc::clone(&cache);
            async move {
                let resultado = tokio::task::spawn_blocking(move || {
                    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
                    cache.obter(&headers)
                })
                .await;
                match resultado {
                    Ok(Ok(resposta)) => resposta,
                    erro => {
                        eprintln!("Erro de leitura do catálogo: {erro:?}");
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "Não foi possível ler o catálogo.",
                        )
                            .into_response()
                    }
                }
            }
        }),
    );
    let limites = serde_json::from_str(TERRITORIO)?;
    let indice = serde_json::to_vec(&zonas(&limites))?;
    let js = "text/javascript; charset=utf-8";
    let css = "text/css; charset=utf-8";
    let html = "text/html; charset=utf-8";
    for (rota, tipo, conteudo) in [
        ("/", html, INDEX.as_bytes()),
        ("/index.html", html, INDEX.as_bytes()),
        ("/api/zonas", JSON, &indice),
        ("/territorio.json", JSON, TERRITORIO.as_bytes()),
        ("/estilo.css", css, ESTILO.as_bytes()),
        ("/app.js", js, APP.as_bytes()),
        ("/mapa.js", js, MAPA.as_bytes()),
        ("/leaflet/leaflet.js", js, LEAFLET.as_bytes()),
        ("/leaflet/leaflet.css", css, LEAFLET_CSS.as_bytes()),
        (
            "/leaflet/LICENSE",
            "text/plain; charset=utf-8",
            LICENCA.as_bytes(),
        ),
    ] {
        let recurso = Arc::new(Recurso::novo(tipo, Bytes::copy_from_slice(conteudo))?);
        app = app.route(
            rota,
            get(move |headers: HeaderMap| {
                let recurso = Arc::clone(&recurso);
                async move { recurso.resposta(&headers) }
            }),
        );
    }
    let socket = tokio::net::TcpListener::bind(("127.0.0.1", porta)).await?;
    let url = format!("http://{}/", socket.local_addr()?);
    println!("IA Leilões em {url}");
    io::stdout().flush()?;
    #[cfg(windows)]
    if abrir {
        let _ = std::process::Command::new("explorer.exe").arg(&url).spawn();
    }
    #[cfg(not(windows))]
    let _ = abrir;
    axum::serve(socket, app).await?;
    Ok(())
}
