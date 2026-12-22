use super::{
    browser::{Browser, Network},
    root,
};
use anyhow::{Context, Result};
use serde_json::Value;
use std::{fmt::Write, fs};

fn mapa(limites: &Value) -> Result<String> {
    let mut svg = String::new();
    let cores = ["#20685c", "#43846d", "#2e7e69", "#619f79", "#3c937c"];
    for (n, zona) in limites["distritos"]
        .as_array()
        .context("Distritos em falta")?
        .iter()
        .enumerate()
    {
        let g = &zona["geometry"];
        let cor = match zona["properties"]["nome"].as_str() {
            Some("Faro" | "Porto" | "Lisboa") => "#b9dc83",
            _ => cores[n % cores.len()],
        };
        let coords = &g["coordinates"];
        let polys = if g["type"] == "MultiPolygon" {
            coords.as_array().context("Polígonos")?.as_slice()
        } else {
            std::slice::from_ref(coords)
        };
        for poly in polys {
            svg.push_str("<polygon points=\"");
            for xy in poly[0].as_array().context("Limites")? {
                let x = 828.0 + (xy[0].as_f64().context("Longitude")? + 8.0) * 43.;
                let y = 19.0 + (42.15 - xy[1].as_f64().context("Latitude")?) * 60.;
                write!(svg, "{x:.1},{y:.1} ")?;
            }
            write!(
                svg,
                r##"" fill="{cor}" stroke="#b3e5bf" stroke-width=".65"/>"##
            )?;
        }
    }
    for (nome, x, y, d) in [
        ("Porto", 801, 78, 153),
        ("Lisboa", 783, 224, -108),
        ("Faro", 829, 320, 121),
    ] {
        let ancora = if d > 0 { "start" } else { "end" };
        let apoio = x + d + if d > 0 { 9 } else { -9 };
        write!(
            svg,
            r##"<path d="M{x} {y}h{d}" stroke="#d9efaa" stroke-width="1.2"/><circle cx="{x}" cy="{y}" r="10" fill="#effaaa55"/><circle cx="{x}" cy="{y}" r="5" fill="#102c29" stroke="#e1ff9e" stroke-width="2.5"/><text x="{apoio}" y="{}" text-anchor="{ancora}" fill="#f4f8dd" font-size="14">{nome}</text>"##,
            y + 5
        )?;
    }
    Ok(svg)
}
fn texto(v: &Value) -> Result<String> {
    Ok(v.as_str()
        .context("Texto em falta")?
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
}
pub fn renderizar() -> Result<()> {
    let raiz = root();
    let cfg: Value = serde_json::from_slice(&fs::read(raiz.join("tools/branding.json"))?)?;
    let limites: Value = serde_json::from_slice(&fs::read(raiz.join("site/territorio.json"))?)?;
    let mut html =
        fs::read_to_string(raiz.join("tools/banner.html"))?.replace("{{mapa}}", &mapa(&limites)?);
    for k in [
        "eyebrow",
        "title_white",
        "title_gold",
        "subtitle",
        "description",
    ] {
        html = html.replace(&format!("{{{{{k}}}}}"), &texto(&cfg[k])?);
    }
    let mut pills = String::new();
    for p in cfg["pills"].as_array().context("Destaques")? {
        write!(pills, "<small>{}</small>", texto(p)?)?;
    }
    write!(pills, "<small>v{}</small>", texto(&cfg["version"])?)?;
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("banner.html");
    fs::write(&file, html.replace("{{pills}}", &pills))?;
    let mut browser = Browser::new(2240, 720, "light", Network::Offline)?;
    browser.open(
        url::Url::from_file_path(file)
            .ok()
            .context("URL local")?
            .as_str(),
    )?;
    browser.clean()?;
    browser.screenshot(&raiz.join("04. Documentation/header-banner.png"))
}
