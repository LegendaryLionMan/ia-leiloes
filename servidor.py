"""Catálogo local de vendas públicas."""

import argparse
import gzip
import hashlib
import json
import sqlite3
from datetime import datetime, timezone
from functools import lru_cache, partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Lock
from urllib.parse import urlsplit

from analise import comparar, enriquecer
from fonte import consultas, listar

RAIZ = Path(__file__).resolve().parent
BASE = RAIZ / ".tmp" / "catalogo.db"
MEDIANAS = RAIZ / "dados" / "medianas.json"


def recolher(base=BASE):
    with consultas() as obter:
        lotes = listar(obter)
    guardar(lotes, base)
    print(f"Recolha concluída com {len(lotes)} imóveis.")
    return lotes


def guardar(lotes, base):
    base.parent.mkdir(parents=True, exist_ok=True)
    agora = datetime.now(timezone.utc).isoformat()
    with sqlite3.connect(base) as db:
        db.execute(
            "CREATE TABLE IF NOT EXISTS recolhas (id INTEGER PRIMARY KEY, instante TEXT, dados TEXT)"
        )
        db.execute(
            "INSERT INTO recolhas(instante,dados) VALUES (?,?)",
            (agora, json.dumps(lotes)),
        )


def catalogo(base=BASE):
    if base.exists():
        with sqlite3.connect(base) as db:
            linha = db.execute(
                "SELECT instante,dados FROM recolhas ORDER BY id DESC LIMIT 1"
            ).fetchone()
            if linha:
                return {"atualizado": linha[0], "lotes": json.loads(linha[1])}
    return {"atualizado": None, "lotes": []}


def painel(base=BASE):
    dados = catalogo(base)
    if not dados["lotes"]:
        return dados
    mercado = json.loads(MEDIANAS.read_text(encoding="utf-8"))
    with sqlite3.connect(base) as db:
        tem_detalhes = db.execute(
            "SELECT 1 FROM sqlite_master WHERE name='detalhes'"
        ).fetchone()
        limite = int(datetime.fromisoformat(dados["atualizado"]).timestamp()) - 86400
        detalhes = (
            dict(
                db.execute(
                    "SELECT ref,dados FROM detalhes WHERE instante > ?", (limite,)
                )
            )
            if tem_detalhes
            else {}
        )
        anterior = db.execute(
            "SELECT instante,dados FROM recolhas WHERE instante < ? ORDER BY id DESC LIMIT 1",
            (dados["atualizado"],),
        ).fetchone()
    antigos = {i["referencia"]: i for i in json.loads(anterior[1])} if anterior else {}
    for lote in dados["lotes"]:
        ref = lote["referencia"]
        if ref in detalhes:
            lote.update(json.loads(detalhes[ref]))
        lote["mercado"] = comparar(lote, mercado)
        if ref in antigos:
            lote["anterior"] = {
                k: antigos[ref].get(k) for k in ("valorMinimo", "lanceAtual")
            }
            lote["anterior"]["instante"] = anterior[0]
    return dados


def versao_ficheiro(caminho):
    try:
        estado = caminho.stat()
        return estado.st_mtime_ns, estado.st_size, estado.st_ino
    except FileNotFoundError:
        return None


@lru_cache(maxsize=1)
def preparar_resposta(base, versao):
    """A chave inclui as alterações ao catálogo, aos detalhes e à série municipal."""
    dados = json.dumps(painel(base), ensure_ascii=False, separators=(",", ":")).encode()
    return codificar(dados)


def codificar(dados):
    etiqueta = 'W/"' + hashlib.sha256(dados).hexdigest() + '"'
    return dados, gzip.compress(dados, compresslevel=3, mtime=0), etiqueta


@lru_cache(maxsize=8)
def recurso(caminho, versao):
    return codificar(caminho.read_bytes())


@lru_cache(maxsize=1)
def indice_zonas(caminho, versao):
    """Disponibilizar todos os filtros territoriais sem enviar os polígonos."""
    limites = json.loads(caminho.read_bytes())
    zonas = {f["properties"]["nome"]: [] for f in limites["distritos"]}
    for f in limites["concelhos"]:
        zona = f["properties"]
        zonas[zona["distrito"]].append(zona["nome"])
    return codificar(json.dumps(zonas, ensure_ascii=False).encode())


bloqueio = Lock()


def resposta_catalogo(base=BASE):
    with bloqueio:
        versao = tuple(
            versao_ficheiro(f) for f in (base, Path(str(base) + "-wal"), MEDIANAS)
        )
        return preparar_resposta(base, versao)


class Pedido(SimpleHTTPRequestHandler):
    def do_GET(self):
        caminho = urlsplit(self.path).path
        if caminho == "/api/catalogo":
            dados, comprimidos, etiqueta = resposta_catalogo()
            formato = "application/json; charset=utf-8"
        elif caminho == "/api/zonas":
            ficheiro = Path(self.directory) / "territorio.json"
            dados, comprimidos, etiqueta = indice_zonas(
                ficheiro, versao_ficheiro(ficheiro)
            )
            formato = "application/json; charset=utf-8"
        elif caminho in {
            "/territorio.json",
            "/leaflet/leaflet.js",
            "/leaflet/leaflet.css",
            "/mapa.js",
            "/app.js",
            "/estilo.css",
        }:
            ficheiro = Path(self.directory) / caminho[1:]
            dados, comprimidos, etiqueta = recurso(ficheiro, versao_ficheiro(ficheiro))
            formato = self.guess_type(str(ficheiro))
        else:
            return super().do_GET()
        recente = etiqueta in (
            tag.strip() for tag in self.headers.get("If-None-Match", "").split(",")
        )
        self.send_response(304 if recente else 200)
        self.send_header("Cache-Control", "private, no-cache")
        self.send_header("ETag", etiqueta)
        self.send_header("Vary", "Accept-Encoding")
        if recente:
            self.end_headers()
            return
        if "gzip" in self.headers.get("Accept-Encoding", "").replace(" ", "").split(
            ","
        ):
            dados = comprimidos
            self.send_header("Content-Encoding", "gzip")
        self.send_header("Content-Type", formato)
        self.send_header("Content-Length", str(len(dados)))
        self.end_headers()
        self.wfile.write(dados)


if __name__ == "__main__":
    argumentos = argparse.ArgumentParser(description=__doc__)
    argumentos.add_argument("acao", choices=["recolher", "servir"])
    argumentos.add_argument("--porta", type=int, default=8765)
    opcoes = argumentos.parse_args()
    if opcoes.acao == "recolher":
        lotes = recolher()
        falhas = enriquecer(lotes, BASE)
        if falhas:
            print(f"Fichas por atualizar na próxima recolha: {falhas}.")
    else:
        ThreadingHTTPServer(
            ("127.0.0.1", opcoes.porta), partial(Pedido, directory=RAIZ / "site")
        ).serve_forever()
