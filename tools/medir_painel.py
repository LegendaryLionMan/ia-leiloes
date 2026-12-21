"""Medir a API e as interações da tabela no catálogo local, sem pedidos externos."""

import argparse
import gzip
import json
import subprocess
import sys
import threading
import time
from functools import partial
from http.server import ThreadingHTTPServer
from pathlib import Path
from statistics import median
from urllib.parse import urlsplit
from urllib.request import ProxyHandler, Request, build_opener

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
    catalogo = json.loads(dados)
    lotes = catalogo["lotes"]
    if not lotes:
        raise SystemExit("É preciso recolher o catálogo antes da medição.")
    print(f"{len(lotes)} imóveis · {len(corpo)} bytes transferidos")
    print(f"Recolha · {catalogo['atualizado']}")
    print(f"Primeiro pedido · {tempos[0]:.2f} ms")
    print(f"Pedidos seguintes · {median(tempos[2:]):.2f} ms")


def memoria(pid):
    """Obter a memória residente do processo de servidor, fora dos tempos HTTP."""
    if sys.platform == "win32":
        comando = [
            "powershell", "-NoProfile", "-NonInteractive", "-Command",
            f"(Get-Process -Id {pid} -ErrorAction Stop).WorkingSet64",
        ]
        fator = 1024**2
    else:
        comando = ["ps", "-o", "rss=", "-p", str(pid)]
        fator = 1024
    resultado = subprocess.run(comando, check=True, capture_output=True, text=True)
    return int(resultado.stdout.strip()) / fator


def medir_tabela(url):
    from playwright.sync_api import sync_playwright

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


def medir(url, pid=None, so_api=False):
    print(f"Servidor · {url}")
    if pid is not None:
        print(f"Memória residente antes da API · {memoria(pid):.2f} MiB")
    medir_api(url)
    if pid is not None:
        print(f"Memória residente após a API · {memoria(pid):.2f} MiB")
    else:
        print("Memória residente · indique o PID de um servidor separado.")
    if not so_api:
        medir_tabela(url)
        if pid is not None:
            print(f"Memória residente após a tabela · {memoria(pid):.2f} MiB")
    print("Fonte externa · medição separada da recolha, sem pedidos nesta execução.")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", help="Endereço de um servidor local recém-iniciado")
    parser.add_argument("--pid", type=int, help="PID do servidor para medir memória residente")
    parser.add_argument("--so-api", action="store_true", help="Medir apenas os pedidos HTTP")
    op = parser.parse_args(argv)
    if op.pid is not None and (not op.url or op.pid <= 0):
        parser.error("--pid exige --url e um PID positivo.")
    if op.url:
        url = urlsplit(op.url)
        if (
            url.scheme != "http"
            or url.hostname != "127.0.0.1"
            or url.username is not None
            or url.path not in ("", "/")
            or url.query
            or url.fragment
        ):
            parser.error("--url deve indicar um servidor HTTP em 127.0.0.1.")
        medir(op.url.rstrip("/"), op.pid, op.so_api)
        return

    pedido = partial(Medicao, directory=RAIZ / "site")
    with ThreadingHTTPServer(("127.0.0.1", 0), pedido) as servidor:
        tarefa = threading.Thread(target=servidor.serve_forever, daemon=True)
        tarefa.start()
        try:
            url = f"http://127.0.0.1:{servidor.server_port}"
            medir(url, so_api=op.so_api)
        finally:
            servidor.shutdown()
            tarefa.join()


if __name__ == "__main__":
    main()
