"""Catálogo local de vendas públicas."""
import argparse
import json
import sqlite3
from datetime import datetime, timezone
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlencode
from urllib.request import Request, urlopen

RAIZ = Path(__file__).resolve().parent
BASE = RAIZ / ".tmp" / "catalogo.db"


def recolher(base=BASE, paginas=5):
    parametros = {"rows": 12, "sortField": "dataFim", "sortOrder": 1,
                  "filters": {"tipoId": {"value": 1, "matchMode": "equals"}}}
    lotes = {}
    for pagina in range(paginas):
        parametros["first"] = pagina * 12
        url = "https://www.e-leiloes.pt/api/Eventos/?" + urlencode({"tableParams": json.dumps(parametros)})
        with urlopen(Request(url, headers={"Accept": "application/json"}), timeout=20) as resposta:
            itens = json.load(resposta)["list"]
        for item in itens:
            if item["tipoId"] == 1 and not (item["terminado"] or item["cancelado"]):
                lote = {k: item.get(k) for k in ("referencia", "titulo", "moradaDistrito", "moradaConcelho", "valorBase", "valorMinimo", "lanceAtual", "dataFim")}
                lotes[lote["referencia"]] = lote
        if len(itens) < 12:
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
