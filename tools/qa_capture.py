"""Galeria de seis capturas reproduzíveis com a demonstração autónoma."""

import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from playwright.sync_api import expect, sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from ia_leiloes.bundler import construir
from ia_leiloes.paths import RAIZ

CENARIOS = [
    ("01_mobile_dark", 390, 844, "dark", "leiloes"),
    ("02_mobile_light", 390, 844, "light", "mercado"),
    ("03_tablet_portrait", 768, 1024, "light", "mapa"),
    ("04_tablet_landscape", 1024, 768, "dark", "territorio"),
    ("05_desktop", 1440, 900, "light", "mercado"),
    ("06_desktop_offline", 1280, 800, "dark", "detalhe"),
]


def capturar():
    destino = RAIZ / "qa_screenshots"
    destino.mkdir(exist_ok=True)
    with TemporaryDirectory() as pasta, sync_playwright() as motor:
        url = construir(Path(pasta) / "exemplo.html").as_uri()
        navegador = motor.chromium.launch()
        for nome, largura, altura, tema, vista in CENARIOS:
            pagina = navegador.new_page(
                viewport={"width": largura, "height": altura},
                color_scheme=tema,
                reduced_motion="reduce",
            )
            pagina.context.set_offline(True)
            pagina.goto(url)
            pagina.locator(".titulo").first.wait_for()
            if vista == "mapa":
                pagina.locator("[name=zona]").select_option("Faro")
                pagina.locator("#ver-mapa").click()
                expect(pagina.locator("#mapa path")).to_have_count(16)
                pagina.locator("#atlas").evaluate(
                    "e=>e.scrollIntoView({block:'center'})"
                )
            elif vista == "detalhe":
                pagina.locator(".titulo").first.click()
                pagina.locator(".detalhes").evaluate(
                    "e=>e.scrollIntoView({block:'center'})"
                )
            else:
                pagina.locator(f"[data-vista={vista}]").click()
                if largura < 500 and vista == "mercado":
                    pagina.locator(".barra").evaluate("e=>e.scrollIntoView()")
            pagina.mouse.move(0, 0)
            assert pagina.evaluate("document.documentElement.scrollWidth<=innerWidth")
            pagina.screenshot(path=str(destino / (nome + ".png")))
            pagina.close()
        navegador.close()


if __name__ == "__main__":
    capturar()
