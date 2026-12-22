use crate::analise::comparar;
use crate::catalogo::ler_serie;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;

pub const INDEX: &str = include_str!("../../../site/index.html");
pub const APP: &str = include_str!(concat!(env!("OUT_DIR"), "/app.js"));
pub const MAPA: &str = include_str!("../../../site/mapa.js");
pub const ESTILO: &str = include_str!("../../../site/estilo.css");
pub const TERRITORIO: &str = include_str!("../../../site/territorio.json");
pub const LEAFLET: &str = include_str!("../../../site/leaflet/leaflet.js");
pub const LEAFLET_CSS: &str = include_str!("../../../site/leaflet/leaflet.css");
pub const LICENCA: &str = include_str!("../../../site/leaflet/LICENSE");

pub fn zonas(limites: &Value) -> Value {
    let mut zonas = json!({});
    for distrito in limites["distritos"].as_array().unwrap() {
        zonas[distrito["properties"]["nome"].as_str().unwrap()] = json!([]);
    }
    for concelho in limites["concelhos"].as_array().unwrap() {
        let p = &concelho["properties"];
        zonas[p["distrito"].as_str().unwrap()]
            .as_array_mut()
            .unwrap()
            .push(p["nome"].clone());
    }
    zonas
}

pub fn demonstracao() -> Result<Value> {
    let serie = ler_serie(None)?;
    let locais = [
        ("Porto", "Gondomar"),
        ("Faro", "Tavira"),
        ("Lisboa", "Cascais"),
        ("Braga", "Braga"),
        ("Porto", "Vila Nova de Gaia"),
        ("Setúbal", "Almada"),
        ("Faro", "Lagos"),
        ("Coimbra", "Coimbra"),
        ("Lisboa", "Lisboa"),
        ("Faro", "Olhão"),
        ("Porto", "Porto"),
        ("Leiria", "Leiria"),
        ("Aveiro", "Espinho"),
        ("Faro", "Loulé"),
        ("Lisboa", "Sintra"),
        ("Porto", "Matosinhos"),
        ("Faro", "Faro"),
        ("Porto", "Maia"),
    ];
    let mut lotes = Vec::new();
    for (n, (distrito, nome)) in locais.into_iter().cycle().take(36).enumerate() {
        let tipo = if n % 3 == 1 { "Moradia" } else { "Apartamento" };
        let t = format!("T{}", 1 + (n * 7) % 4);
        let minimo = 89500 + n * 23700 % 210000;
        let mut lote = json!({
            "referencia": format!("DEMO-{:02}", n+1),
            "titulo": format!("{tipo} {t} em {nome}"), "subtipo": tipo,
            "tipologia": t, "moradaConcelho":nome, "moradaDistrito":distrito,
            "area":54+n*13%104, "valorMinimo":minimo, "valorBase": (minimo as f64/0.85*100.).round()/100.,
            "lanceAtual": (n%3 == 0).then_some(minimo+3250), "modalidadeId":1+usize::from(n%4==2),
            "dataFim":format!("2027-03-{:02}T{:02}:30:00", n%28+1, 10+n%8),
            "sinais":if n==8 {json!({"Direito parcial":"Venda de metade indivisa."})} else {json!({})}
        });
        lote["mercado"] = comparar(&lote, &serie);
        lotes.push(lote);
    }
    Ok(json!({"atualizado":null,"lotes":lotes,"demonstracao":true}))
}

pub fn construir(destino: &Path, dados: Value) -> Result<()> {
    ensure!(
        dados["lotes"].as_array().is_some_and(|v| !v.is_empty()),
        "Recolha o catálogo antes da exportação local."
    );
    let limites: Value = serde_json::from_str(TERRITORIO)?;
    let pacote = json!({"dados":dados, "zonas":zonas(&limites),"limites":limites});
    let conteudo = serde_json::to_string(&pacote)?.replace('<', r"\u003c");
    let mut html = INDEX.replace(
        r#"<link rel="stylesheet" href="estilo.css" />"#,
        &format!("<style>{LEAFLET_CSS}\n{ESTILO}</style>"),
    );
    for ficheiro in ["app.js", "mapa.js"] {
        html = html.replace(&format!(r#"<script defer src="{ficheiro}"></script>"#), "");
    }
    let bloco = format!(
        r#"<script type="application/json" id="pacote">{conteudo}</script>
<script>/* {LICENCA} */
{LEAFLET}
</script><script>{MAPA}
</script><script>{APP}
</script></body>"#
    );
    let pasta = destino
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(pasta)?;
    let mut tmp = tempfile::NamedTempFile::new_in(pasta)?;
    tmp.write_all(html.replace("</body>", &bloco).as_bytes())?;
    tmp.persist(destino)?;
    Ok(())
}
