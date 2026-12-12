import sqlite3
from contextlib import nullcontext

import pytest

from ia_leiloes import analise
from ia_leiloes.analise import comparar, resumir

MERCADO = {"periodo": "2.º trimestre de 2026", "zonas": {"tavira": {"T2": 3310}}}
LOTE = {
    "subtipo": "Apartamento",
    "area": 80,
    "tipologia": "T2",
    "moradaConcelho": "Tavira",
    "valorMinimo": 180000,
    "lanceAtual": 210000,
    "sinais": {},
}


def test_desvio_usa_maior_preco():
    r = comparar(LOTE, MERCADO)
    assert r["desvio"] == pytest.approx(20.69486, abs=0.001)
    assert r["desvioMinimo"] == pytest.approx(32.024, abs=0.01)
    assert r["referenciaZona"] == 264800
    assert comparar(dict(LOTE, lanceAtual=0), MERCADO)["preco"] == 180000
    assert comparar(dict(LOTE, lanceAtual=300000), MERCADO)["desvio"] < 0


@pytest.mark.parametrize(
    "campos",
    [
        {"sinais": {"Direito parcial": "quota"}},
        {"area": 0},
        {"variosPredios": True},
        {"subtipo": "Rústico"},
        {"moradaConcelho": "Outro"},
        {"tipologia": None},
    ],
)
def test_bloquear_comparacao_inadequada(campos):
    assert "motivo" in comparar(dict(LOTE, **campos), MERCADO)


def test_sinais_com_excerto():
    r = resumir({"descricao": "Venda de metade indivisa de apartamento ocupado."})
    assert "metade" in r["sinais"]["Direito parcial"]
    assert "ocupado" in r["sinais"]["Ocupação mencionada"]


def test_fichas_reutilizadas_falhas_e_referencia_errada(tmp_path, monkeypatch):
    base = tmp_path / "fichas.db"
    lotes = [{"referencia": r} for r in ("A", "B", "C")]
    pedidos = []

    def obter(caminho):
        ref = caminho.split("/")[-2]
        pedidos.append(ref)
        if ref == "C":
            raise TimeoutError()
        return {"item": {"referencia": "A", "areaUtilPrivativa": 95}}

    monkeypatch.setattr(analise, "consultas", lambda: nullcontext(obter))
    assert analise.enriquecer(lotes, base) == 2
    assert sorted(pedidos) == ["A", "B", "C"]
    pedidos.clear()
    assert analise.enriquecer(lotes, base) == 2
    assert sorted(pedidos) == ["B", "C"]
    with sqlite3.connect(base) as db:
        assert db.execute("SELECT ref FROM detalhes").fetchall() == [("A",)]
        db.execute("UPDATE detalhes SET instante = 1")
    assert analise.enriquecer(lotes[:1], base) == 0
    assert pedidos[-1] == "A"


def test_tipologias_e_concelhos_homonimos():
    from ia_leiloes.analise import tipo_ine

    assert tipo_ine("T6 ou superior") == "T4+"
    assert tipo_ine("T1") == "T0/T1"
    assert tipo_ine("não aplicável") is None
    dados = {
        "periodo": "2.º trimestre de 2026",
        "zonas": {"lagoa": {"T4+": 1400}},
        "territorios": {"lagoa": "1500806"},
    }
    lote = dict(LOTE, moradaConcelho="Lagoa", tipologia="T6 ou superior")
    assert comparar(dict(lote, moradaDistrito="Faro"), dados)["taxa"] == 1400
    assert "motivo" in comparar(dict(lote, moradaDistrito="Ilha de São Miguel"), dados)


def test_ine_ignora_totais_freguesias_e_valores_invalidos():
    from tools.atualizar_ine import converter

    linha = {"geocod": "1500814", "geodsg": "Tavira", "dim_3": "2", "valor": "3310"}
    linhas = [
        linha,
        dict(linha, geocod="150081401", valor="100"),
        dict(linha, dim_3="T"),
        dict(linha, dim_3="3", valor="NaN"),
    ]
    indicador = [
        {
            "IndicadorCod": "0012241",
            "IndicadorDsg": "Vendas nos últimos 12 meses (€/ m²)",
            "UltimoPref": "trimestre",
            "Dados": {"trimestre": linhas},
        }
    ]
    assert converter(indicador)["zonas"] == {"tavira": {"T2": 3310}}
    with pytest.raises(ValueError):
        converter([{**indicador[0], "IndicadorCod": "0000000"}])
    with pytest.raises(ValueError):
        converter([{**indicador[0], "IndicadorDsg": "Valor total em euros"}])
