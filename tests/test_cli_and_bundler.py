import json

import pytest
from playwright.sync_api import expect, sync_playwright

from ia_leiloes import bundler
from ia_leiloes.cli import main


def test_comandos_e_exportacao_segura(tmp_path, monkeypatch):
    assert main(["status"]) == main(["doctor"]) == 0
    lote = {"referencia": "LO000", "titulo": "</script><script>throw 1</script>"}
    monkeypatch.setattr(bundler, "painel", lambda: {"lotes": [lote]})
    destino = tmp_path / "teste.html"
    assert main(["build", "--catalogo-local", "--out", str(destino)]) == 0
    html = destino.read_text(encoding="utf8")
    assert lote["titulo"] not in html
    pacote = json.loads(html.split('id="pacote">')[1].split("</script>")[0])
    assert pacote["dados"]["lotes"] == [lote]
    assert main(["build", "--out", str(destino)]) == 0
    assert "LO000" not in destino.read_text(encoding="utf8")


@pytest.mark.browser
@pytest.mark.parametrize("largura", [360, 768, 1440])
def test_html_autonomo(tmp_path, largura):
    url = bundler.construir(tmp_path / "painel.html").as_uri()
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
