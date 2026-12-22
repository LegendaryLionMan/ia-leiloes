//! Resumo de fichas e comparação com a referência estatística da habitação.

use anyhow::{Result, bail};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const DISTRITOS: [&str; 18] = [
    "Aveiro",
    "Beja",
    "Braga",
    "Bragança",
    "Castelo Branco",
    "Coimbra",
    "Évora",
    "Faro",
    "Guarda",
    "Leiria",
    "Lisboa",
    "Portalegre",
    "Porto",
    "Santarém",
    "Setúbal",
    "Viana do Castelo",
    "Vila Real",
    "Viseu",
];

static PADROES: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    [
        ("Direito parcial", r"\b(?:indivis\w*|usufrut\w*|nua propriedade|quinh[aã]o|quota.parte|meação|metade|\d+\s*/\s*\d+\s+(?:d[aeo]|indivis)|parte indivisa|direito e a[çc][ãa]o)\b"),
        ("Ocupação mencionada", r"\b(?:ocupad[oa]s?|arrendad[oa]s?)\b"),
        ("Licenciamento", r"\b(?:sem licen[çc]a|aus[êe]ncia de licen[çc]a)\b"),
        ("Lote conjunto", r"\b(?:venda (?:em conjunto|conjunta)|conjunto de im[oó]veis|venda em bloco)\b"),
    ]
    .into_iter()
    .map(|(nome, regra)| (nome, Regex::new(&format!("(?i){regra}")).expect("Padrão fixo inválido")))
    .collect()
});

static TIPOLOGIA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\AT(\d+)(?:\+\d+| ou superior)?\z").expect("Padrão fixo inválido")
});

pub(crate) fn verdadeiro(valor: &Value) -> bool {
    match valor {
        Value::Null => false,
        Value::Bool(v) => *v,
        Value::Number(v) => v.as_f64() != Some(0.0),
        Value::String(v) => !v.is_empty(),
        Value::Array(v) => !v.is_empty(),
        Value::Object(v) => !v.is_empty(),
    }
}

fn normal(texto: &Value) -> String {
    texto
        .as_str()
        .unwrap_or_default()
        .to_lowercase()
        .nfd()
        .filter(|&c| !is_combining_mark(c))
        .collect()
}

pub(crate) fn resumir(item: &Value) -> Result<Value> {
    let texto = ["titulo", "descricao", "observacoes"]
        .into_iter()
        .map(|campo| {
            let valor = &item[campo];
            if verdadeiro(valor) {
                valor
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| valor.to_string())
            } else {
                String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut sinais = Map::new();
    for (nome, regra) in PADROES.iter() {
        if let Some(m) = regra.find(&texto) {
            let inicio = texto[..m.start()].chars().count().saturating_sub(38);
            let fim = texto[..m.end()].chars().count() + 54;
            let excerto: String = texto.chars().skip(inicio).take(fim - inicio).collect();
            sinais.insert((*nome).to_owned(), json!(excerto.trim()));
        }
    }
    let varios = match &item["descPredial"] {
        Value::Array(v) => v.len() > 1,
        Value::Object(v) => v.len() > 1,
        Value::String(v) => v.chars().count() > 1,
        v if !verdadeiro(v) => false,
        _ => bail!("Descrição predial inválida."),
    };
    Ok(json!({
        "area": item["areaUtilPrivativa"],
        "subtipo": item["subtipo"],
        "tipologia": item["tipologia"],
        "sinais": sinais,
        "variosPredios": varios,
    }))
}

fn tipo_ine(tipo: &Value) -> Option<&'static str> {
    let captura = TIPOLOGIA.captures(tipo.as_str()?)?;
    // O grupo estatístico T4+ inclui todas as tipologias acima de T3.
    let numero = captura[1].parse::<usize>().unwrap_or(4).min(4);
    Some(["T0/T1", "T0/T1", "T2", "T3", "T4+"][numero])
}

fn positivo(valor: &Value) -> Option<f64> {
    valor.as_f64().filter(|v| v.is_finite() && *v > 0.0)
}

fn motivo(texto: &str) -> Value {
    json!({"motivo": texto})
}

fn taxa_municipal<'a>(lote: &Value, dados: &'a Value, tipo: &str) -> Option<&'a Value> {
    let nome = normal(&lote["moradaConcelho"]);
    if let Some(codigo) = dados["territorios"][&nome]
        .as_str()
        .filter(|v| !v.is_empty())
    {
        let prefixo = codigo
            .get(codigo.len().checked_sub(4)?..codigo.len().checked_sub(2)?)?
            .parse::<usize>()
            .ok()?;
        let distrito = normal(&lote["moradaDistrito"]);
        let esperado = match prefixo {
            1..=18 => Some(DISTRITOS[prefixo - 1]),
            31 => Some("Ilha da Madeira"),
            _ => None,
        };
        if esperado.is_some_and(|v| distrito != normal(&json!(v))) {
            return None;
        }
    }
    let taxa = &dados["zonas"][&nome][tipo];
    positivo(taxa)?;
    Some(taxa)
}

pub fn comparar(lote: &Value, dados: &Value) -> Value {
    if !verdadeiro(&lote["subtipo"]) {
        return motivo("Detalhe da origem indisponível");
    }
    if !matches!(lote["subtipo"].as_str(), Some("Apartamento" | "Moradia")) {
        return motivo("Uso sem referência residencial comparável");
    }
    if verdadeiro(&lote["variosPredios"])
        || lote["sinais"].get("Direito parcial").is_some()
        || lote["sinais"].get("Lote conjunto").is_some()
    {
        return motivo("Direito parcial ou lote conjunto");
    }
    let Some(area) = positivo(&lote["area"]) else {
        return motivo("Área privativa por confirmar");
    };
    let Some(minimo) = positivo(&lote["valorMinimo"]) else {
        return motivo("Valor mínimo por confirmar");
    };
    let Some(tipo) = tipo_ine(&lote["tipologia"]) else {
        return motivo("Sem mediana municipal para a tipologia");
    };
    let Some(taxa) = taxa_municipal(lote, dados, tipo) else {
        return motivo("Sem mediana municipal para a tipologia");
    };

    let lance = lote["lanceAtual"]
        .as_f64()
        .filter(|v| v.is_finite())
        .unwrap_or_default();
    let preco = minimo.max(lance);
    let estimativa = taxa.as_f64().expect("Taxa validada") * area;
    json!({
        "taxa": taxa,
        "tipo": tipo,
        "periodo": dados["periodo"],
        "referenciaZona": estimativa,
        "preco": preco,
        "porMetro": preco / area,
        "desvio": 100.0 * (1.0 - preco / estimativa),
        "desvioMinimo": 100.0 * (1.0 - minimo / estimativa),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn mercado() -> Value {
        json!({"periodo": "2.º trimestre de 2026", "zonas": {"tavira": {"T2": 3310}}})
    }

    fn lote() -> Value {
        json!({"subtipo": "Apartamento", "area": 80, "tipologia": "T2", "moradaConcelho": "Tavira", "valorMinimo": 180000, "lanceAtual": 210000, "sinais": {}})
    }

    #[test]
    fn desvio_usa_maior_preco() {
        let mut lote = lote();
        let resultado = comparar(&lote, &mercado());
        assert!((resultado["desvio"].as_f64().unwrap() - 20.69486).abs() < 0.001);
        assert!((resultado["desvioMinimo"].as_f64().unwrap() - 32.024).abs() < 0.01);
        assert_eq!(resultado["referenciaZona"].as_f64(), Some(264800.0));
        assert_eq!(resultado["periodo"], "2.º trimestre de 2026");
        lote["lanceAtual"] = json!(null);
        assert_eq!(
            comparar(&lote, &mercado())["preco"].as_f64(),
            Some(180000.0)
        );
        lote["lanceAtual"] = json!(300000);
        assert!(comparar(&lote, &mercado())["desvio"].as_f64().unwrap() < 0.0);
    }

    #[test]
    fn motivos_de_exclusao_e_prioridade() {
        for (campo, valor, esperado) in [
            ("subtipo", json!(null), "Detalhe da origem indisponível"),
            (
                "subtipo",
                json!("Rústico"),
                "Uso sem referência residencial comparável",
            ),
            (
                "sinais",
                json!({"Direito parcial": "quota"}),
                "Direito parcial ou lote conjunto",
            ),
            (
                "sinais",
                json!({"Lote conjunto": null}),
                "Direito parcial ou lote conjunto",
            ),
            (
                "variosPredios",
                json!(true),
                "Direito parcial ou lote conjunto",
            ),
            ("area", json!(0), "Área privativa por confirmar"),
            ("area", json!("80"), "Área privativa por confirmar"),
            ("valorMinimo", json!(null), "Valor mínimo por confirmar"),
            (
                "moradaConcelho",
                json!("Outro"),
                "Sem mediana municipal para a tipologia",
            ),
            (
                "tipologia",
                json!(null),
                "Sem mediana municipal para a tipologia",
            ),
        ] {
            let mut lote = lote();
            lote[campo] = valor;
            assert_eq!(comparar(&lote, &mercado()), json!({"motivo": esperado}));
        }
        let mut lote = lote();
        lote["subtipo"] = Value::Null;
        lote["area"] = Value::Null;
        assert_eq!(
            comparar(&lote, &mercado())["motivo"],
            "Detalhe da origem indisponível"
        );
    }

    #[test]
    fn sinais_e_campos_desconhecidos() {
        let texto = format!(
            "{}metade indivisa de apartamento ocupado. Venda em conjunto. Sem licença.",
            "é".repeat(50)
        );
        let resultado = resumir(&json!({"descricao": texto, "descPredial": [{}, {}]})).unwrap();
        // A fronteira da palavra é preservada, assim como os caracteres multibyte.
        assert!(
            resultado["sinais"]["Direito parcial"]
                .as_str()
                .unwrap()
                .contains("indivisa")
        );
        assert!(
            resultado["sinais"]["Ocupação mencionada"]
                .as_str()
                .unwrap()
                .contains("ocupado")
        );
        assert!(
            resultado["sinais"]["Lote conjunto"]
                .as_str()
                .unwrap()
                .contains("Venda em conjunto")
        );
        assert!(
            resultado["sinais"]["Licenciamento"]
                .as_str()
                .unwrap()
                .contains("Sem licença")
        );
        assert_eq!(resultado["variosPredios"], true);
        assert!(resultado["area"].is_null());
        assert!(resultado["subtipo"].is_null());
        assert!(resultado["tipologia"].is_null());
    }

    #[test]
    fn tipos_e_concelhos_homonimos() {
        for (entrada, esperado) in [
            ("T0", "T0/T1"),
            ("T1", "T0/T1"),
            ("t2+1", "T2"),
            ("T3", "T3"),
            ("T6 ou superior", "T4+"),
        ] {
            assert_eq!(tipo_ine(&json!(entrada)), Some(esperado));
        }
        assert_eq!(tipo_ine(&json!("não aplicável")), None);
        let mercado = json!({"periodo": "trimestre", "zonas": {"lagoa": {"T4+": 1400}, "sao vicente": {"T2": 900}}, "territorios": {"lagoa": "1500806", "sao vicente": "1803111"}});
        let mut lote = lote();
        lote["moradaConcelho"] = json!("Lagoa");
        lote["tipologia"] = json!("T6 ou superior");
        lote["moradaDistrito"] = json!("Faro");
        assert_eq!(comparar(&lote, &mercado)["taxa"], 1400);
        lote["moradaDistrito"] = json!("Ilha de São Miguel");
        assert_eq!(
            comparar(&lote, &mercado)["motivo"],
            "Sem mediana municipal para a tipologia"
        );
        lote["moradaConcelho"] = json!("SÃO VICENTE");
        lote["tipologia"] = json!("T2");
        lote["moradaDistrito"] = json!("Ilha da Madeira");
        assert_eq!(comparar(&lote, &mercado)["taxa"], 900);
        lote["moradaDistrito"] = json!("Lisboa");
        assert_eq!(
            comparar(&lote, &mercado)["motivo"],
            "Sem mediana municipal para a tipologia"
        );
    }
}
