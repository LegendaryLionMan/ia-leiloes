"""Catálogo local de vendas públicas."""
import argparse
import json
import sqlite3
import time
from urllib.error import URLError
from datetime import datetime, timezone
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlencode
from urllib.request import Request, urlopen

RAIZ = Path(__file__).resolve().parent
BASE = RAIZ / ".tmp" / "catalogo.db"


def recolher(base=BASE):
    parametros = {"rows": 12, "sortField": "dataFim", "sortOrder": 1,
                  "filters": {"tipoId": {"value": 1, "matchMode": "equals"}}}
    lotes = {}
    deslocamento = 0
    while True:
        parametros["first"] = deslocamento
        url = "https://www.e-leiloes.pt/api/Eventos/?" + urlencode({"tableParams": json.dumps(parametros)})
        for tentativa in range(4):
            try:
                with urlopen(Request(url, headers={"Accept": "application/json"}), timeout=25) as resposta:
                    pagina = json.load(resposta)
                break
            except (URLError, TimeoutError):
                if tentativa == 3:
                    raise
                time.sleep(2 ** tentativa)
        itens = pagina["list"]
        info = pagina["pagination"]
        if info["first"] != deslocamento or (not itens and deslocamento < info["total"]):
            raise ValueError("Paginação incompleta. Recolha anterior preservada.")
        for item in itens:
            if item["tipoId"] == 1 and not (item["terminado"] or item["cancelado"]):
                lote = {k: item.get(k) for k in ("referencia", "titulo", "moradaDistrito", "moradaConcelho", "valorBase", "valorMinimo", "lanceAtual", "dataFim")}
                lotes[lote["referencia"]] = lote
        deslocamento += len(itens)
        if deslocamento >= info["total"]:
            break
    guardar(list(lotes.values()), base)
    print(f"Recolha concluída com {len(lotes)} imóveis.")


def guardar(lotes, base):
    base.parent.mkdir(parents=True, exist_ok=True)
    agora = datetime.now(timezone.utc).isoformat()
    with sqlite3.connect(base) as db:
        db.execute("CREATE TABLE IF NOT EXISTS recolhas (id INTEGER PRIMARY KEY, instante TEXT, dados TEXT)")
        db.execute("INSERT INTO recolhas(instante,dados) VALUES (?,?)", (agora, json.dumps(lotes)))


def catalogo(base=BASE):
    if base.exists():
        with sqlite3.connect(base) as db:
            linha = db.execute("SELECT instante,dados FROM recolhas ORDER BY id DESC LIMIT 1").fetchone()
            if linha:
                return {"atualizado": linha[0], "lotes": json.loads(linha[1])}
    return {"atualizado": None, "lotes": []}


class Pedido(SimpleHTTPRequestHandler):
    def do_GET(self):
        if self.path != "/api/catalogo":
            return super().do_GET()
        dados = json.dumps(catalogo()).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(dados)


if __name__ == "__main__":
    argumentos = argparse.ArgumentParser(description=__doc__)
    argumentos.add_argument("acao", choices=["recolher", "servir"])
    argumentos.add_argument("--porta", type=int, default=8765)
    opcoes = argumentos.parse_args()
    if opcoes.acao == "recolher":
        recolher()
    else:
        ThreadingHTTPServer(("127.0.0.1", opcoes.porta), partial(Pedido, directory=RAIZ / "site")).serve_forever()
