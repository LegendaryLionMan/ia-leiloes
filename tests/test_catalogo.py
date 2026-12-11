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
