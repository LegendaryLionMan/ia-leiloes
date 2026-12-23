use super::{
    browser::{Browser, Network},
    build, root, serve,
};
use anyhow::{Result, ensure};
use ia_leiloes::catalogo::guardar;
use serde_json::{Value, json};

const WIDTHS: [u32; 3] = [360, 768, 1440];
const TITLE: &str = "document.querySelector('.titulo')";
const LAST_TITLE: &str = "[...document.querySelectorAll('.titulo')].at(-1)";
const OVERFLOW: &str = "document.documentElement.scrollWidth <= innerWidth";

fn private_lot() -> Value {
    json!({
        "referencia":"LO000-PRIVADO",
        "titulo":"</script><script>throw 1</script>",
        "moradaDistrito":"Faro",
        "moradaConcelho":"Tavira",
        "valorMinimo":120000,
    })
}

fn lots() -> Vec<Value> {
    let mut lots = (0..28)
        .map(|j| {
            json!({
                "referencia":format!("LO{j:03}"),
                "titulo":format!("Apartamento {j:02}"),
                "moradaDistrito":"Faro",
                "moradaConcelho":"Tavira",
                "valorMinimo":100000 + j * 250,
                "valorBase":150000,
                "dataFim":"2027-01-01"
            })
        })
        .collect::<Vec<_>>();
    lots[0]["valorMinimo"] = Value::Null;
    lots[27]["subtipo"] = "Apartamento".into();
    lots[27]["area"] = 80.into();
    lots[27]["tipologia"] = "T2".into();
    lots[27]["sinais"] = json!({});
    lots[27]["capa"] = "files/imóveis/foto do lote.jpg".into();
    lots
}

fn selector(css: &str) -> String {
    format!("document.querySelector({})", json!(css))
}

fn count(browser: &mut Browser, css: &str, expected: usize) -> Result<()> {
    browser.until(&format!(
        "document.querySelectorAll({}).length === {expected}",
        json!(css)
    ))
}

fn visible(browser: &mut Browser, css: &str, expected: bool) -> Result<()> {
    browser.check(&format!(
        "Boolean({}?.getClientRects().length) === {expected}",
        selector(css)
    ))
}

fn click(browser: &mut Browser, css: &str) -> Result<()> {
    browser.click(&selector(css))
}

fn compare(browser: &mut Browser, expression: &str, expected: &str) -> Result<()> {
    browser.check(&format!("{expression} === {}", json!(expected)))
}

fn explore(width: u32) -> Result<()> {
    let temp = tempfile::tempdir()?;
    let base = temp.path().join("catálogo.db");
    guardar(&base, &lots())?;
    let (_server, address) = serve(&base)?;
    let mut browser = Browser::new(width, 900, "light", Network::Photos)?;
    browser.open(&format!("{address}/?zona=Faro&concelho=Tavira"))?;
    count(&mut browser, ".titulo", 25)?;
    for api in ["catalogo", "zonas"] {
        ensure!(
            browser.requests.contains(&format!("{address}/api/{api}")),
            "Pedido inicial em falta: {api}"
        );
    }
    ensure!(
        !browser
            .requests
            .iter()
            .any(|url| url.ends_with("territorio.json") || url.ends_with("leaflet.js")),
        "Cartografia carregada antes de abrir o mapa"
    );
    browser.check(OVERFLOW)?;
    let evidence = root().join(".tmp/qa");
    std::fs::create_dir_all(&evidence)?;
    browser.screenshot(&evidence.join(format!("explorar-{width}-rust.png")))?;
    browser.press(LAST_TITLE, "Enter", 13)?;
    browser.until("document.querySelector('.detalhes')?.innerText.includes('LO024') === true")?;
    browser.click(LAST_TITLE)?;
    let order = selector("[data-ordem=preco]");
    browser.press(&order, "Enter", 13)?;
    browser.check(&format!("document.activeElement === {order}"))?;
    compare(
        &mut browser,
        &format!("{order}.parentElement.getAttribute('aria-sort')"),
        "ascending",
    )?;
    compare(
        &mut browser,
        &format!("{TITLE}.innerText"),
        "Apartamento 01",
    )?;
    browser.click(&order)?;
    compare(
        &mut browser,
        &format!("{TITLE}.innerText"),
        "Apartamento 27",
    )?;
    compare(
        &mut browser,
        "document.querySelector('.abrir-foto').getAttribute('href')",
        "https://www.e-leiloes.pt/api/files/im%C3%B3veis/foto%20do%20lote.jpg",
    )?;
    browser.until("document.querySelector('.mini')?.naturalWidth === 64")?;
    click(&mut browser, "#seguinte")?;
    compare(
        &mut browser,
        &format!("{LAST_TITLE}.innerText"),
        "Apartamento 00",
    )?;
    click(&mut browser, "[data-vista=mercado]")?;
    compare(
        &mut browser,
        &format!("{TITLE}.innerText"),
        "Apartamento 27",
    )?;
    browser.reload()?;
    count(&mut browser, ".titulo", 25)?;
    compare(
        &mut browser,
        &format!("{TITLE}.innerText"),
        "Apartamento 27",
    )?;
    click(&mut browser, "#comparaveis")?;
    count(&mut browser, ".titulo", 1)?;
    click(&mut browser, "#comparaveis")?;
    click(&mut browser, "#colunas summary")?;
    let checkbox = "[...document.querySelectorAll('#escolhas label')].find(l => l.textContent === 'Preço comparado').querySelector('input')";
    browser.click(checkbox)?;
    count(
        &mut browser,
        "button[aria-label='Ordenar por Preço comparado']",
        1,
    )?;
    browser.key("Escape", 27)?;
    browser.check("!document.querySelector('#colunas').open")?;
    if width == 360 {
        click(&mut browser, "#ver-filtros")?;
        visible(&mut browser, "[name=texto]", true)?;
    }
    click(&mut browser, "#guardar")?;
    browser.set(&selector("[name=texto]"), "outra cidade")?;
    count(&mut browser, ".titulo", 0)?;
    click(&mut browser, "#recuperar")?;
    compare(
        &mut browser,
        &format!("{TITLE}.innerText"),
        "Apartamento 27",
    )?;
    browser.click(TITLE)?;
    visible(&mut browser, ".detalhes", true)?;
    browser.check(
        "document.querySelector('#lista a.acao').getAttribute('href').endsWith('/evento/LO027')",
    )?;
    click(&mut browser, "button[aria-label='Acompanhar LO027']")?;
    visible(&mut browser, ".detalhes", true)?;
    click(&mut browser, "#favoritos")?;
    count(&mut browser, ".titulo", 1)?;
    click(&mut browser, "#ver-mapa")?;
    count(&mut browser, "#mapa path", 16)?;
    for asset in ["territorio.json", "leaflet.js"] {
        ensure!(
            browser
                .requests
                .iter()
                .filter(|url| url.ends_with(asset))
                .count()
                == 1,
            "{asset}: esperado um único pedido"
        );
    }
    click(&mut browser, "#continente")?;
    count(&mut browser, "#mapa path", 18)?;
    count(&mut browser, "[name=zona] option", 19)?;
    browser.set(&selector("[name=zona]"), "Lisboa")?;
    count(&mut browser, ".titulo", 0)?;
    browser.until("document.querySelector('#legenda').innerText.includes('Sem valores')")?;
    browser.set(&selector("[name=zona]"), "Faro")?;
    browser.set(&selector("[name=concelho]"), "Tavira")?;
    browser.until("document.querySelector('#regiao').innerText === 'Tavira'")?;
    count(&mut browser, ".titulo", 1)?;
    browser.check(OVERFLOW)?;
    browser.open(&format!("{address}/?vista=leiloes&ordem=base&sentido=desc"))?;
    browser.until(
        "document.querySelector('th[aria-sort=descending] button')?.dataset.ordem === 'base'",
    )?;
    click(&mut browser, "#colunas summary")?;
    browser.click("[...document.querySelectorAll('#escolhas button')].find(b => b.textContent === 'Repor colunas desta vista')")?;
    browser.until(
        "document.querySelector('th[aria-sort=ascending] button')?.dataset.ordem === 'fim'",
    )?;
    count(&mut browser, "[data-ordem=base]", 0)?;
    browser.clean()?;
    Ok(())
}

fn offline(browser: &mut Browser) -> Result<()> {
    browser.clean()?;
    ensure!(
        !browser.requests.iter().any(|url| url.starts_with("http")),
        "Pedidos externos no HTML autónomo: {:?}",
        browser.requests
    );
    browser.check(OVERFLOW)
}

fn demo(width: u32, address: &str) -> Result<()> {
    let mut browser = Browser::new(width, 900, "light", Network::Offline)?;
    browser.open(address)?;
    visible(&mut browser, "#aviso-demo", true)?;
    count(&mut browser, ".titulo", 25)?;
    count(&mut browser, "a.acao", 0)?;
    click(&mut browser, "[data-vista=mercado]")?;
    click(&mut browser, "#comparaveis")?;
    browser.reload()?;
    browser.until("document.querySelector('#comparaveis').checked")?;
    click(&mut browser, "#ver-mapa")?;
    count(&mut browser, "#mapa path", 18)?;
    browser.click(TITLE)?;
    visible(&mut browser, ".detalhes", true)?;
    offline(&mut browser)
}

fn private(address: &str) -> Result<()> {
    let mut browser = Browser::new(1440, 900, "light", Network::Offline)?;
    browser.open(address)?;
    visible(&mut browser, "#aviso-demo", false)?;
    count(&mut browser, ".titulo", 1)?;
    compare(
        &mut browser,
        &format!("{TITLE}.innerText"),
        private_lot()["titulo"].as_str().unwrap(),
    )?;
    browser.click(TITLE)?;
    browser.until(
        "document.querySelector('.detalhes')?.innerText.includes('LO000-PRIVADO') === true",
    )?;
    browser.check(
        "document.querySelector('a.acao').getAttribute('href').endsWith('/evento/LO000-PRIVADO')",
    )?;
    click(&mut browser, "#ver-mapa")?;
    count(&mut browser, "#mapa path", 18)?;
    offline(&mut browser)
}

pub fn test() -> Result<()> {
    use anyhow::Context;
    let temp = tempfile::tempdir()?;
    let base = temp.path().join("catálogo.db");
    for width in WIDTHS {
        explore(width).with_context(|| format!("Explorar {width} px"))?;
        println!("Explorar · {width} px · OK");
    }
    // O catálogo já contém o lote privado quando se gera o ficheiro público.
    guardar(&base, &[private_lot()])?;
    let public = temp.path().join("painel.html");
    let address = build(&base, &public, false)?;
    ensure!(
        !std::fs::read_to_string(public)?.contains("LO000-PRIVADO"),
        "A demonstração contém dados do catálogo privado"
    );
    for width in WIDTHS {
        demo(width, &address).with_context(|| format!("HTML autónomo {width} px"))?;
        println!("HTML autónomo · {width} px · OK");
    }
    let address = build(&base, &temp.path().join("painel privado.html"), true)?;
    private(&address).context("HTML privado autónomo")?;
    println!("HTML privado autónomo · OK");
    Ok(())
}

pub fn capture() -> Result<()> {
    let output = root().join("qa_screenshots");
    std::fs::create_dir_all(&output)?;
    let temp = tempfile::tempdir()?;
    let address = build(
        &temp.path().join("catálogo.db"),
        &temp.path().join("exemplo.html"),
        false,
    )?;
    let scenarios = [
        ("01_mobile_dark", 390, 844, "dark", "leiloes"),
        ("02_mobile_light", 390, 844, "light", "mercado"),
        ("03_tablet_portrait", 768, 1024, "light", "mapa"),
        ("04_tablet_landscape", 1024, 768, "dark", "territorio"),
        ("05_desktop", 1440, 900, "light", "mercado"),
        ("06_desktop_offline", 1280, 800, "dark", "detalhe"),
    ];
    for (name, width, height, theme, view) in scenarios {
        let mut browser = Browser::new(width, height, theme, Network::Offline)?;
        browser.open(&address)?;
        count(&mut browser, ".titulo", 25)?;
        match view {
            "mapa" => {
                browser.set(&selector("[name=zona]"), "Faro")?;
                click(&mut browser, "#ver-mapa")?;
                count(&mut browser, "#mapa path", 16)?;
                browser
                    .eval("document.querySelector('#atlas').scrollIntoView({block:'center'})")?;
            }
            "detalhe" => {
                browser.click(TITLE)?;
                browser
                    .eval("document.querySelector('.detalhes').scrollIntoView({block:'center'})")?;
            }
            view => {
                click(&mut browser, &format!("[data-vista={view}]"))?;
                if width < 500 && view == "mercado" {
                    browser.eval("document.querySelector('.barra').scrollIntoView()")?;
                }
            }
        }
        offline(&mut browser)?;
        browser.screenshot(&output.join(format!("{name}.png")))?;
        println!("Captura · {name}");
    }
    Ok(())
}
