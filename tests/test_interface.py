import threading
from functools import partial
from http.server import ThreadingHTTPServer
import pytest
from playwright.sync_api import sync_playwright
from servidor import Pedido, RAIZ

@pytest.mark.parametrize("largura", [360, 768, 1440])
def test_explorar(largura):
    servidor = ThreadingHTTPServer(("127.0.0.1", 0), partial(Pedido, directory=RAIZ/"site"))
    threading.Thread(target=servidor.serve_forever, daemon=True).start()
    try:
        with sync_playwright() as motor:
            navegador = motor.chromium.launch()
            pagina = navegador.new_page(viewport={"width": largura, "height": 900})
            pagina.route("**/api/catalogo", lambda rota: rota.fulfill(json={"atualizado":None,"lotes":[{
                "referencia":"LO1517032026","titulo":"Imóvel de teste","moradaDistrito":"Porto","moradaConcelho":"Maia",
                "valorMinimo":100000,"valorBase":120000,"dataFim":"2027-01-01"}]}))
            pagina.goto(f"http://127.0.0.1:{servidor.server_port}")
            pagina.locator("#lista button").wait_for()
            assert pagina.locator("#mapa path").count() == 18
            assert pagina.evaluate("document.documentElement.scrollWidth <= innerWidth")
            pasta = RAIZ/".tmp"/"qa"
            pasta.mkdir(parents=True,exist_ok=True)
            pagina.screenshot(path=pasta/f"explorar-{largura}.png")
            pagina.locator("#lista button").click()
            assert pagina.locator("article a").get_attribute("href") == "https://www.e-leiloes.pt/evento/LO1517032026"
            pagina.get_by_role("button",name="Acompanhar imóvel").click()
            pagina.get_by_role("button",name="Fechar").click()
            pagina.locator("[name=zona]").select_option("Lisboa")
            assert pagina.locator("#lista button").count() == 0
            pagina.locator("[name=zona]").select_option("Faro")
            assert pagina.locator("#mapa path").count() == 16
            pagina.locator("[name=concelho]").select_option("Loulé")
            assert pagina.locator("#regiao").inner_text() == "Loulé"
            pagina.reload()
            pagina.get_by_role("heading", name="Loulé").wait_for()
            pagina.locator("#continente").click()
            pagina.locator("#metrica").select_option("preco")
            pagina.locator("#zonas-destaque button").first.click()
            assert pagina.locator("[name=zona]").input_value() == "Porto"
            navegador.close()
    finally:
        servidor.shutdown()
        servidor.server_close()

