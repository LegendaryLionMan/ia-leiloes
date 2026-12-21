"""Paridade com a implementação Python através do executável e da API reais."""

import gzip
import json
import sqlite3
from contextlib import closing
from datetime import datetime
from http.client import HTTPConnection
from urllib.parse import urlsplit

import pytest

from ia_leiloes import __version__, servidor
from ia_leiloes.paths import SITE

ANTERIOR = "2026-12-19T13:00:00+00:00"
ATUAL = "2026-12-21T13:00:00+00:00"
INSTANTE = int(datetime.fromisoformat(ATUAL).timestamp())
MERCADO = {
    "periodo": "2.º trimestre de 2026",
    "zonas": {
        "tavira": {"T0/T1": 3310, "T2": 3478, "T3": 2960},
        "lagoa": {"T4+": 1400},
        "evora": {"T2": 2310},
    },
    "territorios": {"lagoa": "1500806", "evora": "1500705"},
}
LOTE = {
    "titulo": "Habitação em Tavira",
    "moradaConcelho": "Tavira",
    "moradaDistrito": "Faro",
    "subtipo": "Apartamento",
    "tipologia": "T2",
    "area": 83.5,
    "valorMinimo": 180000.25,
    "lanceAtual": 210000.75,
    "sinais": {},
}


def recolha(db, lotes, instante):
    db.execute(
        "CREATE TABLE IF NOT EXISTS recolhas (id INTEGER PRIMARY KEY, instante TEXT, dados TEXT)"
    )
    db.execute(
        "INSERT INTO recolhas(instante,dados) VALUES (?,?)",
        (instante, json.dumps(lotes, ensure_ascii=False)),
    )


def pedido(url, rota="/api/catalogo", **cabecalhos):
    endereco = urlsplit(url)
    with closing(HTTPConnection(endereco.hostname, endereco.port, timeout=5)) as http:
        http.request("GET", rota, headers=cabecalhos)
        resposta = http.getresponse()
        return resposta.status, resposta.headers, resposta.read()


@pytest.fixture
def referencia_python(monkeypatch, medianas, base):
    medianas.write_text(json.dumps(MERCADO, ensure_ascii=False), encoding="utf-8")
    monkeypatch.setattr(servidor, "MEDIANAS", medianas)
    return lambda: servidor.painel(base)


def test_rust_comandos_portateis(executar_rust):
    for argumento in ("status", "doctor", "--version"):
        resultado = executar_rust(argumento)
        assert resultado.returncode == 0, resultado.stderr
        assert __version__ in resultado.stdout


@pytest.mark.parametrize("conteudo", ["ausente", "sem_recolhas", "recolha_vazia"])
def test_rust_catalogo_vazio(iniciar_rust, base, referencia_python, conteudo):
    if conteudo == "sem_recolhas":
        with closing(sqlite3.connect(base)) as db:
            db.execute(
                "CREATE TABLE recolhas (id INTEGER PRIMARY KEY, instante TEXT, dados TEXT)"
            )
    elif conteudo == "recolha_vazia":
        with closing(sqlite3.connect(base)) as db:
            recolha(db, [], ATUAL)
            db.commit()
    original = base.read_bytes() if base.exists() else None
    with iniciar_rust("serve", "--port") as url:
        estado, _, corpo = pedido(url)
        assert estado == 200
        assert json.loads(corpo) == referencia_python() == {
            "atualizado": ATUAL if conteudo == "recolha_vazia" else None,
            "lotes": [],
        }
    assert (base.read_bytes() if base.exists() else None) == original


def test_rust_base_invalida(iniciar_rust, base):
    original = b"A base de dados esta danificada."
    base.write_bytes(original)
    with iniciar_rust() as url:
        estado, _, corpo = pedido(url)
        assert estado == 500
        assert str(base).encode() not in corpo
        assert pedido(url, "/api/zonas")[0] == 200
    assert base.read_bytes() == original


@pytest.mark.parametrize("com_detalhes", [False, True])
def test_rust_catalogo_equivalente(iniciar_rust, base, referencia_python, com_detalhes):
    casos = [
        ("A", {}),
        ("B", {"lanceAtual": 0, "tipologia": "T1"}),
        ("C", {"lanceAtual": None, "tipologia": "T3"}),
        ("D", {"sinais": {"Direito parcial": "metade indivisa"}}),
        ("E", {"variosPredios": True}),
        ("F", {"sinais": {"Lote conjunto": "conjunto de imóveis"}}),
        ("G", {"area": None}),
        ("H", {"area": 0}),
        ("I", {"area": "80"}),
        ("J", {"valorMinimo": None}),
        ("K", {"valorMinimo": -1}),
        ("L", {"valorMinimo": "100000"}),
        ("M", {"subtipo": "Rústico"}),
        ("N", {"tipologia": "T6 ou superior", "moradaConcelho": "Lagoa"}),
        (
            "O",
            {
                "tipologia": "T6 ou superior",
                "moradaConcelho": "Lagoa",
                "moradaDistrito": "Ilha de São Miguel",
            },
        ),
        ("P", {"moradaConcelho": "Évora", "moradaDistrito": "Évora"}),
        ("Q", {"moradaConcelho": "Outro"}),
        ("R", {"tipologia": None}),
    ]
    lotes = [{**LOTE, **campos, "referencia": ref} for ref, campos in casos]
    lotes.extend(
        [
            {"referencia": "S", "titulo": "Ficha recente"},
            {"referencia": "T", "titulo": "Ficha expirada"},
        ]
    )
    with closing(sqlite3.connect(base)) as db:
        recolha(
            db, [{"referencia": "A", "valorMinimo": 200000}, {"referencia": "X"}], ANTERIOR
        )
        recolha(db, lotes, ATUAL)
        if com_detalhes:
            db.execute("CREATE TABLE detalhes(ref TEXT PRIMARY KEY, instante INTEGER, dados TEXT)")
            campos = json.dumps({**LOTE, "area": 92, "titulo": "Ficha enriquecida"})
            db.executemany(
                "INSERT INTO detalhes VALUES (?,?,?)",
                [("S", INSTANTE, campos), ("T", INSTANTE - 86400, campos)],
            )
        db.commit()
    original = base.read_bytes()
    esperado = referencia_python()
    with iniciar_rust() as url:
        estado, _, corpo = pedido(url)
        assert estado == 200
        dados = json.loads(corpo)
        assert dados == esperado
        assert dados["lotes"][0]["anterior"] == {
            "valorMinimo": 200000,
            "lanceAtual": None,
            "instante": ANTERIOR,
        }
        assert "area" not in dados["lotes"][-1]
        assert dados["lotes"][-2].get("area") == (92 if com_detalhes else None)
    assert base.read_bytes() == original


def test_rust_api_revalida_base_wal_mediana_e_recursos(
    iniciar_rust, base, medianas, referencia_python
):
    with closing(sqlite3.connect(base)) as db:
        recolha(db, [{**LOTE, "referencia": "A"}], ANTERIOR)
        db.commit()
    with iniciar_rust() as url:
        estado, cabecalhos, corpo = pedido(url)
        assert estado == 200 and not cabecalhos.get("Content-Encoding")
        assert json.loads(corpo) == referencia_python()
        assert cabecalhos["Cache-Control"] == "private, no-cache"
        etiqueta = cabecalhos["ETag"]
        estado, cab, comprimido = pedido(url, **{"Accept-Encoding": "br, gzip"})
        assert estado == 200 and cab["Content-Encoding"] == "gzip"
        assert gzip.decompress(comprimido) == corpo
        assert cab["Vary"] == "Accept-Encoding"
        assert cab["ETag"] == etiqueta
        estado, cab, vazio = pedido(url, **{"If-None-Match": etiqueta})
        assert estado == 304 and vazio == b""
        assert cab["ETag"] == etiqueta

        def revalidar(antiga):
            estado, cab, corpo = pedido(url, **{"If-None-Match": antiga})
            assert estado == 200 and cab["ETag"] != antiga
            assert json.loads(corpo) == referencia_python()
            return cab["ETag"]

        with closing(sqlite3.connect(base)) as db:
            recolha(db, [{**LOTE, "referencia": "A", "valorMinimo": 190000}], ATUAL)
            db.commit()
            etiqueta = revalidar(etiqueta)
            assert db.execute("PRAGMA journal_mode=WAL").fetchone()[0] == "wal"
            db.execute("CREATE TABLE detalhes(ref TEXT PRIMARY KEY, instante INTEGER, dados TEXT)")
            db.commit()
            # Manter a transação seguinte no WAL, sem fechar o escritor.
            db.execute("PRAGMA wal_autocheckpoint=0")
            antes = base.read_bytes()
            db.execute(
                "INSERT INTO detalhes VALUES (?,?,?)", ("A", INSTANTE, '{"area": 97}')
            )
            db.commit()
            assert base.with_name(base.name + "-wal").is_file()
            assert base.read_bytes() == antes
            etiqueta = revalidar(etiqueta)
            db.execute("UPDATE detalhes SET instante=1")
            db.commit()
            etiqueta = revalidar(etiqueta)

        mercado = json.loads(medianas.read_bytes())
        mercado["periodo"] = "3.º trimestre de 2026"
        mercado["zonas"]["tavira"]["T2"] = 3900
        medianas.write_text(json.dumps(mercado), encoding="utf-8")
        revalidar(etiqueta)

        estado, _, corpo = pedido(url, "/api/zonas")
        zonas = json.loads(corpo)
        territorio = SITE / "territorio.json"
        esperado = servidor.indice_zonas(
            territorio, servidor.versao_ficheiro(territorio)
        )[0]
        assert estado == 200 and zonas == json.loads(esperado)
        assert len(zonas) == 18 and sum(map(len, zonas.values())) == 278
        for rota in (
            "territorio.json",
            "leaflet/leaflet.js",
            "leaflet/leaflet.css",
            "app.js",
            "estilo.css",
            "mapa.js",
        ):
            estado, cab, corpo = pedido(url, f"/{rota}", **{"Accept-Encoding": "gzip"})
            assert estado == 200 and cab["Content-Encoding"] == "gzip"
            assert gzip.decompress(corpo) == (SITE / rota).read_bytes()
            estado, _, vazio = pedido(url, f"/{rota}", **{"If-None-Match": cab["ETag"]})
            assert estado == 304 and vazio == b""
        estado, _, corpo = pedido(url, "/")
        assert estado == 200 and corpo == (SITE / "index.html").read_bytes()
