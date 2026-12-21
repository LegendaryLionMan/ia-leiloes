import json

import pytest
from playwright.sync_api import expect, sync_playwright

from ia_leiloes import bundler
from ia_leiloes.servidor import guardar


LOTE_PRIVADO = {
    "referencia": "LO000-PRIVADO",
    "titulo": "</script><script>throw 1</script>",
    "moradaDistrito": "Faro",
    "moradaConcelho": "Tavira",
    "valorMinimo": 120000,
}


def pacote_html(html):
    return json.loads(html.split('id="pacote">')[1].split("</script>")[0])


def test_comandos_e_exportacao_segura(tmp_path, base, executar):
    assert executar("status") == executar("doctor") == 0
    guardar([LOTE_PRIVADO], base)
    destino = tmp_path / "teste.html"
    assert executar("build", "--catalogo-local", "--out", str(destino)) == 0
    html = destino.read_text(encoding="utf8")
    assert LOTE_PRIVADO["titulo"] not in html
    pacote = pacote_html(html)
    lote = pacote["dados"]["lotes"][0]
    assert {chave: lote[chave] for chave in LOTE_PRIVADO} == LOTE_PRIVADO
    assert len(pacote["dados"]["lotes"]) == 1
    assert executar("build", "--out", str(destino)) == 0
    html = destino.read_text(encoding="utf8")
    assert LOTE_PRIVADO["referencia"] not in html
    assert pacote_html(html)["dados"] == bundler.demonstracao()


def test_exportacao_local_sem_catalogo(tmp_path, executar, programa):
    destino = tmp_path / "vazio.html"
    argumentos = ("build", "--catalogo-local", "--out", str(destino))
    if programa == "python":
        with pytest.raises(ValueError):
            executar(*argumentos)
    else:
        assert executar(*argumentos) != 0
    assert not destino.exists()


@pytest.mark.browser
@pytest.mark.parametrize("largura", [360, 768, 1440])
def test_html_autonomo(tmp_path, largura, executar):
    destino = tmp_path / "painel.html"
    assert executar("build", "--out", str(destino)) == 0
    url = destino.as_uri()
    with sync_playwright() as motor:
        b = motor.chromium.launch()
        g = b.new_page(viewport={"width": largura, "height": 900})
        erros = []
        pedidos = []
        g.on("request", lambda r: pedidos.append(r.url))
        g.on("pageerror", lambda e: erros.append(str(e)))
        g.context.set_offline(True)
        g.goto(url)
        expect(g.locator("#aviso-demo")).to_be_visible()
        expect(g.locator(".titulo")).to_have_count(25)
        assert g.locator("a.acao").count() == 0
        g.locator('[data-vista="mercado"]').click()
        g.locator("#comparaveis").check()
        g.reload()
        expect(g.locator("#comparaveis")).to_be_checked()
        g.locator("#ver-mapa").click()
        expect(g.locator("#mapa path")).to_have_count(18)
        g.locator(".titulo").first.click()
        expect(g.locator(".detalhes")).to_be_visible()
        assert not erros
        assert not [u for u in pedidos if u.startswith("http")]
        assert g.evaluate("document.documentElement.scrollWidth<=innerWidth")
        b.close()


@pytest.mark.browser
def test_html_local_autonomo(tmp_path, base, executar):
    guardar([LOTE_PRIVADO], base)
    destino = tmp_path / "painel privado.html"
    assert executar("build", "--catalogo-local", "--out", str(destino)) == 0
    with sync_playwright() as motor:
        navegador = motor.chromium.launch()
        pagina = navegador.new_page(viewport={"width": 1440, "height": 900})
        erros = []
        pedidos = []
        pagina.on("pageerror", lambda e: erros.append(str(e)))
        pagina.on("request", lambda r: pedidos.append(r.url))
        pagina.context.set_offline(True)
        pagina.goto(destino.as_uri())
        expect(pagina.locator("#aviso-demo")).to_be_hidden()
        expect(pagina.locator(".titulo")).to_have_count(1)
        expect(pagina.locator(".titulo")).to_have_text(LOTE_PRIVADO["titulo"])
        pagina.locator(".titulo").click()
        expect(pagina.locator(".detalhes")).to_contain_text(LOTE_PRIVADO["referencia"])
        assert pagina.locator("a.acao").first.get_attribute("href").endswith(
            "/evento/" + LOTE_PRIVADO["referencia"]
        )
        pagina.locator("#ver-mapa").click()
        expect(pagina.locator("#mapa path")).to_have_count(18)
        assert not erros
        assert not [url for url in pedidos if url.startswith("http")]
        navegador.close()
