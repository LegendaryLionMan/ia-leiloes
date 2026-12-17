import threading
from functools import partial
from http.server import ThreadingHTTPServer

import pytest
from playwright.sync_api import expect, sync_playwright

from ia_leiloes.servidor import RAIZ, Pedido

pytestmark = pytest.mark.browser


@pytest.mark.parametrize("largura", [360, 768, 1440])
def test_explorar(largura):
    lotes = [
        {
            "referencia": f"LO{j:03}",
            "titulo": f"Apartamento {j:02}",
            "moradaDistrito": "Faro",
            "moradaConcelho": "Tavira",
            "valorMinimo": 100000 + j * 250,
            "valorBase": 150000,
            "dataFim": "2027-01-01",
            "mercado": {"motivo": "Sem área"},
        }
        for j in range(28)
    ]
    lotes[-1]["mercado"] = {"desvio": 25, "preco": 110000, "taxa": 3200}
    lotes[-1]["capa"] = "files/imóveis/foto do lote.jpg"
    lotes[0]["valorMinimo"] = None
    servidor = ThreadingHTTPServer(
        ("127.0.0.1", 0), partial(Pedido, directory=RAIZ / "site")
    )
    threading.Thread(target=servidor.serve_forever, daemon=True).start()
    try:
        with sync_playwright() as motor:
            navegador = motor.chromium.launch()
            pagina = navegador.new_page(viewport={"width": largura, "height": 900})
            pedidos = []
            erros = []
            pagina.on("pageerror", lambda e: erros.append(str(e)))
            pagina.on("request", lambda r: pedidos.append(r.url))
            pagina.route(
                "https://www.e-leiloes.pt/**",
                lambda rota: rota.fulfill(
                    content_type="image/svg+xml",
                    body='<svg xmlns="http://www.w3.org/2000/svg" width="64" height="50"/>',
                ),
            )
            pagina.route(
                "**/api/catalogo",
                lambda rota: rota.fulfill(json={"atualizado": None, "lotes": lotes}),
            )
            pagina.goto(
                f"http://127.0.0.1:{servidor.server_port}/?zona=Faro&concelho=Tavira"
            )
            linhas = pagina.locator(".titulo")
            linhas.first.wait_for()
            assert linhas.count() == 25
            assert not any(
                u.endswith(("territorio.json", "leaflet.js")) for u in pedidos
            )
            assert pagina.evaluate("document.documentElement.scrollWidth <= innerWidth")
            pasta = RAIZ / ".tmp" / "qa"
            pasta.mkdir(parents=True, exist_ok=True)
            pagina.screenshot(path=pasta / f"explorar-{largura}.png")
            linhas.last.click()
            expect(pagina.locator(".detalhes")).to_contain_text("LO024")
            linhas.last.click()
            ordem = pagina.get_by_role(
                "button", name="Ordenar por Valor mínimo", exact=True
            )
            ordem.press("Enter")
            assert ordem.evaluate("e => document.activeElement === e")
            assert ordem.locator("..").get_attribute("aria-sort") == "ascending"
            assert linhas.first.inner_text() == "Apartamento 01"
            ordem.click()
            assert linhas.first.inner_text() == "Apartamento 27"
            foto = pagina.locator(".abrir-foto").first
            assert (
                foto.get_attribute("href")
                == "https://www.e-leiloes.pt/api/files/im%C3%B3veis/foto%20do%20lote.jpg"
            )
            pagina.wait_for_function(
                "document.querySelector('.mini').naturalWidth === 64"
            )
            pagina.get_by_role("button", name="Seguinte", exact=True).click()
            assert linhas.last.inner_text() == "Apartamento 00"
            pagina.get_by_role("button", name="Análise de mercado").click()
            assert linhas.first.inner_text() == "Apartamento 27"
            pagina.reload()
            assert linhas.first.inner_text() == "Apartamento 27"
            pagina.locator("#comparaveis").check()
            assert linhas.count() == 1
            pagina.locator("#comparaveis").uncheck()
            pagina.locator("#colunas summary").click()
            pagina.locator("#escolhas").get_by_label(
                "Preço comparado", exact=True
            ).check()
            pagina.get_by_role(
                "button", name="Ordenar por Preço comparado", exact=True
            ).wait_for()
            pagina.keyboard.press("Escape")
            assert not pagina.locator("#colunas").evaluate("e => e.open")
            if largura == 360:
                pagina.locator("#ver-filtros").click()
                assert pagina.locator("[name=texto]").is_visible()
            pagina.get_by_role("button", name="Guardar pesquisa").click()
            pagina.locator("[name=texto]").fill("outra cidade")
            assert linhas.count() == 0
            pagina.get_by_role("button", name="Repor pesquisa").click()
            assert linhas.first.inner_text() == "Apartamento 27"
            linhas.first.click()
            assert pagina.locator(".detalhes").is_visible()
            assert (
                pagina.locator("#lista a.acao")
                .first.get_attribute("href")
                .endswith("/evento/LO027")
            )
            pagina.get_by_role("button", name="Acompanhar LO027", exact=True).click()
            assert pagina.locator(".detalhes").is_visible()
            pagina.get_by_role("button", name="A acompanhar", exact=True).click()
            assert linhas.count() == 1
            pagina.get_by_role("button", name="Mapa", exact=True).click()
            expect(pagina.locator("#mapa path")).to_have_count(16)
            assert sum(u.endswith("territorio.json") for u in pedidos) == 1
            pagina.get_by_role("button", name="Ver continente").click()
            expect(pagina.locator("#mapa path")).to_have_count(18)
            pagina.locator("[name=zona]").select_option("Lisboa")
            assert linhas.count() == 0
            expect(pagina.locator("#legenda")).to_contain_text("Sem valores")
            pagina.locator("[name=zona]").select_option("Faro")
            pagina.locator("[name=concelho]").select_option("Tavira")
            expect(pagina.locator("#regiao")).to_have_text("Tavira")
            assert linhas.count() == 1
            assert pagina.evaluate("document.documentElement.scrollWidth <= innerWidth")
            pagina.goto(
                f"http://127.0.0.1:{servidor.server_port}/?vista=leiloes&ordem=base&sentido=desc"
            )
            expect(
                pagina.locator('th[aria-sort="descending"] button')
            ).to_have_attribute("data-ordem", "base")
            pagina.locator("#colunas summary").click()
            pagina.get_by_role("button", name="Repor colunas desta vista").click()
            expect(
                pagina.locator('th[aria-sort="ascending"] button')
            ).to_have_attribute("data-ordem", "fim")
            assert not pagina.locator('[data-ordem="base"]').count()
            assert not erros
            navegador.close()
    finally:
        servidor.shutdown()
        servidor.server_close()
