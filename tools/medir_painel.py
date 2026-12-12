"""Medir a API e as interações da tabela no catálogo local, sem pedidos externos."""

import gzip
import json
import sys
import threading
import time
from functools import partial
from http.server import ThreadingHTTPServer
from pathlib import Path
from statistics import median
from urllib.request import ProxyHandler, Request, build_opener

from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from ia_leiloes.servidor import RAIZ, Pedido


class Medicao(Pedido):
    def log_message(self, *args):
        pass


def medir_api(url):
    cliente = build_opener(ProxyHandler({}))
    pedido = Request(url + "/api/catalogo", headers={"Accept-Encoding": "gzip"})
    tempos = []
    for _ in range(22):
        inicio = time.perf_counter()
        with cliente.open(pedido, timeout=10) as resposta:
            corpo = resposta.read()
        tempos.append(1000 * (time.perf_counter() - inicio))
    dados = (
        gzip.decompress(corpo)
        if resposta.headers.get("Content-Encoding") == "gzip"
        else corpo
    )
    lotes = json.loads(dados)["lotes"]
    if not lotes:
        raise SystemExit("É preciso recolher o catálogo antes da medição.")
    print(f"{len(lotes)} imóveis · {len(corpo)} bytes transferidos")
    print(f"Primeiro pedido · {tempos[0]:.2f} ms")
    print(f"Pedidos seguintes · {median(tempos[2:]):.2f} ms")


def medir_tabela(url):
    with sync_playwright() as motor:
        navegador = motor.chromium.launch()
        pagina = navegador.new_page(viewport={"width": 1440, "height": 950})
        pagina.route("https://**/*", lambda rota: rota.abort())
        pagina.goto(url, wait_until="domcontentloaded")
        pagina.locator(".titulo").first.wait_for()
        for nome, seletor in [
            ("Concelho", '[data-ordem="local"]'),
            ("Valor mínimo", '[data-ordem="preco"]'),
            ("Pesquisa", "[name=texto]"),
            ("Detalhe", ".titulo"),
            ("Favorito", ".seguir"),
        ]:
            tempos = pagina.evaluate(
                """seletor => {
                  const tempos = [];
                  for (let n=0; n<24; n++) {
                    const inicio = performance.now();
                    const alvo = document.querySelector(seletor);
                    if (alvo.type === 'search') {
                      alvo.value = n % 2 ? '' : 'apart';
                      alvo.dispatchEvent(new Event('input', {bubbles: true}));
                    } else alvo.click();
                    void document.body.offsetHeight;
                    tempos.push(performance.now() - inicio);
                  }
                  return tempos;
                }""",
                seletor,
            )
            print(f"{nome} · {median(tempos[4:]):.2f} ms")
        navegador.close()


if __name__ == "__main__":
    pedido = partial(Medicao, directory=RAIZ / "site")
    with ThreadingHTTPServer(("127.0.0.1", 0), pedido) as servidor:
        tarefa = threading.Thread(target=servidor.serve_forever, daemon=True)
        tarefa.start()
        try:
            url = f"http://127.0.0.1:{servidor.server_port}"
            medir_api(url)
            medir_tabela(url)
        finally:
            servidor.shutdown()
            tarefa.join()
