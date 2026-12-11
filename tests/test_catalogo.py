from servidor import catalogo, guardar

def test_historico_e_ultima_recolha(tmp_path):
    base = tmp_path / "catalogo.db"
    assert catalogo(base)["lotes"] == []
    guardar([{"referencia": "A"}], base)
    guardar([{"referencia": "B"}], base)
    assert catalogo(base)["lotes"] == [{"referencia": "B"}]
    import sqlite3
    with sqlite3.connect(base) as db:
        assert db.execute("SELECT COUNT(*) FROM recolhas").fetchone()[0] == 2
def test_recolha_percorre_todas_as_paginas(monkeypatch, tmp_path):
    import io
    import json
    from urllib.parse import parse_qs, urlparse
    import servidor

    def resposta(pedido, timeout):
        consulta = parse_qs(urlparse(pedido.full_url).query)
        parametros = json.loads(consulta["tableParams"][0])
        assert parametros["filters"]["tipo"]["value"] == 1
        inicio = parametros["first"]
        itens = [{"referencia": str(i), "tipoId": 1, "cancelado": False, "terminado": False}
                 for i in range(inicio, min(inicio + 12, 73))]
        return io.BytesIO(json.dumps({"list": itens, "pagination": {"first": inicio, "total": 73}}).encode())

    monkeypatch.setattr(servidor, "urlopen", resposta)
    base = tmp_path / "catalogo.db"
    servidor.recolher(base)
    assert len(catalogo(base)["lotes"]) == 73

