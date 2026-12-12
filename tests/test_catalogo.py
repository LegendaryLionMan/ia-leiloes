import gzip
import json
import sqlite3
import threading
import time
from functools import partial
from http.client import HTTPConnection
from http.server import ThreadingHTTPServer
from urllib.parse import parse_qs, urlparse

import pytest

from ia_leiloes import servidor
from ia_leiloes.fonte import listar
from ia_leiloes.servidor import catalogo, guardar, resposta_catalogo


def test_historico_e_ultima_recolha(tmp_path):
    base = tmp_path / "catalogo.db"
    assert catalogo(base)["lotes"] == []
    guardar([{"referencia": "A"}], base)
    guardar([{"referencia": "B"}], base)
    assert catalogo(base)["lotes"] == [{"referencia": "B"}]
    with sqlite3.connect(base) as db:
        assert db.execute("SELECT COUNT(*) FROM recolhas").fetchone()[0] == 2


def test_recolha_percorre_todas_as_paginas():

    def resposta(caminho):
        consulta = parse_qs(urlparse(caminho).query)
        parametros = json.loads(consulta["tableParams"][0])
        assert parametros["filters"]["tipo"]["value"] == 1
        inicio = parametros["first"]
        itens = [
            {"referencia": str(i), "tipoId": 1, "cancelado": False, "terminado": False}
            for i in range(inicio, min(inicio + 12, 73))
        ]
        return {"list": itens, "pagination": {"first": inicio, "total": 73}}

    resultado = listar(resposta)
    assert [i["referencia"] for i in resultado] == [str(i) for i in range(73)]


@pytest.mark.parametrize("ref, total", [("lote1", 2), ("lote2", 3)])
def test_impedir_recolha_incoerente(ref, total):
    def resposta(caminho):
        primeira = (
            json.loads(parse_qs(urlparse(caminho).query)["tableParams"][0])["first"]
            == 0
        )
        return {
            "list": [{"referencia": "lote1" if primeira else ref}],
            "pagination": {
                "first": 0 if primeira else 1,
                "total": 2 if primeira else total,
            },
        }

    with pytest.raises(ValueError):
        listar(resposta)


def test_cache_acompanha_detalhes_e_recolhas(tmp_path):
    base = tmp_path / "teste.db"
    lote = {"referencia": "A", "valorMinimo": 90000}
    assert not json.loads(resposta_catalogo(base)[0])["lotes"]
    guardar([lote], base)
    dados, comprimido, etiqueta = resposta_catalogo(base)
    assert gzip.decompress(comprimido) == dados
    assert resposta_catalogo(base)[0] is dados
    with sqlite3.connect(base) as db:
        db.execute(
            "CREATE TABLE detalhes(ref TEXT PRIMARY KEY, instante INTEGER, dados TEXT)"
        )
        db.execute(
            "INSERT INTO detalhes VALUES (?, ?, ?)",
            ("A", int(time.time()), '{"area": 95}'),
        )
    nova = resposta_catalogo(base)
    assert nova[2] != etiqueta
    assert json.loads(nova[0])["lotes"][0]["area"] == 95
    guardar([{**lote, "valorMinimo": 80000}], base)
    atualizado = json.loads(resposta_catalogo(base)[0])["lotes"][0]
    assert atualizado["valorMinimo"] == 80000
    assert atualizado["anterior"]["valorMinimo"] == 90000
    with sqlite3.connect(base) as db:
        db.execute("UPDATE detalhes SET instante=1")
    assert "area" not in json.loads(resposta_catalogo(base)[0])["lotes"][0]


def test_api_comprimida_revalidacao_e_indice(tmp_path, monkeypatch):
    base = tmp_path / "teste.db"
    guardar([{"referencia": "LO01"}], base)
    monkeypatch.setattr(servidor, "resposta_catalogo", lambda: resposta_catalogo(base))
    pedido = partial(servidor.Pedido, directory=servidor.RAIZ / "site")
    with ThreadingHTTPServer(("127.0.0.1", 0), pedido) as http:
        tarefa = threading.Thread(target=http.serve_forever, daemon=True)
        tarefa.start()
        cliente = HTTPConnection("127.0.0.1", http.server_port, timeout=5)

        def pedir(rota="/api/catalogo", **cabecalhos):
            cliente.request("GET", rota, headers=cabecalhos)
            resposta = cliente.getresponse()
            return resposta.status, resposta.headers, resposta.read()

        try:
            estado, cab, corpo = pedir()
            assert estado == 200 and not cab.get("Content-Encoding")
            estado, gzip_cab, comprimido = pedir(**{"Accept-Encoding": "br, gzip"})
            assert estado == 200 and gzip_cab["Content-Encoding"] == "gzip"
            assert gzip.decompress(comprimido) == corpo
            assert gzip_cab["Vary"] == "Accept-Encoding"
            assert cab["ETag"] == gzip_cab["ETag"]
            verificar = {"If-None-Match": cab["ETag"]}
            estado, _, vazio = pedir(**verificar)
            assert estado == 304 and vazio == b""
            guardar([{"referencia": "LO02"}], base)
            estado, novo, novos_dados = pedir(**verificar)
            assert estado == 200 and novo["ETag"] != cab["ETag"]
            assert json.loads(novos_dados)["lotes"][0]["referencia"] == "LO02"
            estado, _, dados = pedir("/api/zonas")
            zonas = json.loads(dados)
            assert estado == 200 and len(zonas) == 18
            assert sum(map(len, zonas.values())) == 278
            assert "Tavira" in zonas["Faro"]
        finally:
            cliente.close()
            http.shutdown()
            tarefa.join()
