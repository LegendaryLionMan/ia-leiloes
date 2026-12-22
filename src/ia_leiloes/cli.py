"""Operações da aplicação e produção do HTML autónomo."""

import argparse
import json
import os
from contextlib import contextmanager
from pathlib import Path

from . import __version__
from .analise import enriquecer
from .bundler import construir
from .paths import BASE, DIST, MANIFESTO, MEDIANAS, SITE
from .servidor import recolher, servir


@contextmanager
def reservar(base):
    """Partilhar a reserva de escrita com o executável Rust."""
    base.parent.mkdir(parents=True, exist_ok=True)
    with Path(str(base) + ".lock").open("a+b") as ficheiro:
        try:
            if os.name == "nt":
                import msvcrt

                ficheiro.seek(0)
                msvcrt.locking(ficheiro.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl

                fcntl.flock(ficheiro, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError as erro:
            raise SystemExit("Já existe uma recolha em curso.") from erro
        yield


def main(argv=None):
    parser = argparse.ArgumentParser(prog="ia-leiloes", description=__doc__)
    parser.add_argument("--version", action="version", version=__version__)
    sub = parser.add_subparsers(dest="acao", required=True)
    sub.add_parser("recolher", help="Atualizar o catálogo local")
    web = sub.add_parser("servir", aliases=["serve"], help="Abrir o servidor local")
    web.add_argument("--porta", "--port", type=int, default=8765)
    gerar = sub.add_parser("build", help="Gerar um HTML autónomo com exemplos")
    gerar.add_argument(
        "--catalogo-local",
        action="store_true",
        help="Incluir dados locais no ficheiro privado",
    )
    gerar.add_argument("--out", type=Path)
    sub.add_parser("doctor", help="Validar a instalação")
    sub.add_parser("status", help="Apresentar a fase e a versão")
    op = parser.parse_args(argv)
    if op.acao == "recolher":
        with reservar(BASE):
            falhas = enriquecer(recolher(), BASE)
        if falhas:
            print(f"Fichas por atualizar na próxima recolha: {falhas}.")
    elif op.acao in ("serve", "servir"):
        servir(op.porta)
    elif op.acao == "build":
        nome = "ia-leiloes-local.html" if op.catalogo_local else "ia-leiloes.html"
        print(construir(op.out or DIST / nome, local=op.catalogo_local))
    else:
        estado = json.loads(MANIFESTO.read_bytes())
        print(f"IA Leilões {__version__} · {estado['fase']} · {estado['focus']}")
        if op.acao == "doctor":
            for recurso in (
                MEDIANAS,
                SITE / "index.html",
                SITE / "app.js",
                SITE / "estilo.css",
                SITE / "mapa.js",
                SITE / "territorio.json",
                SITE / "leaflet/leaflet.js",
                SITE / "leaflet/leaflet.css",
            ):
                if not recurso.is_file():
                    raise SystemExit(f"Recurso em falta — {recurso.name}")
            if estado["versao"] != __version__:
                raise SystemExit("Versão incoerente com o manifesto.")
            print("Instalação verificada.")
    return 0
