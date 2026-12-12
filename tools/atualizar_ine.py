"""Atualizar as medianas municipais do indicador 0012241."""

import argparse
import json
import math
import sys
from collections import defaultdict
from pathlib import Path
from tempfile import NamedTemporaryFile
from urllib.request import urlopen

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from ia_leiloes.analise import INE, normal


def converter(dados):
    serie = dados[0]
    if serie["IndicadorCod"] != "0012241":
        raise ValueError("Indicador inesperado")
    descricao = "".join(normal(serie.get("IndicadorDsg", "")).split())
    if "€/m²" not in descricao or "12meses" not in descricao:
        raise ValueError("Esperava vendas em euros por m² nos últimos 12 meses")
    periodo = serie["UltimoPref"]
    zonas = defaultdict(dict)
    codigos = defaultdict(set)
    tipos = {"1": "T0/T1", "2": "T2", "3": "T3", "4": "T4+"}
    for linha in serie["Dados"][periodo]:
        codigo = linha["geocod"]
        if len(codigo) != 7 or not codigo[-4:].isdigit():
            continue
        nome = normal(linha["geodsg"])
        codigos[nome].add(codigo)
        tipo = tipos.get(linha["dim_3"])
        if tipo and linha.get("valor"):
            valor = float(linha["valor"])
            if math.isfinite(valor) and valor > 0:
                zonas[nome][tipo] = valor
    unicas = {n: t for n, t in zonas.items() if len(codigos[n]) == 1}
    if not unicas:
        raise ValueError("Resposta sem referências municipais")
    return {
        "indicador": "0012241",
        "fonte": INE,
        "periodo": periodo,
        "zonas": unicas,
        "territorios": {n: next(iter(codigos[n])) for n in unicas},
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ficheiro", type=Path)
    args = parser.parse_args()
    if args.ficheiro:
        dados = json.loads(args.ficheiro.read_text(encoding="utf-8-sig"))
    else:
        with urlopen(INE, timeout=30) as resposta:
            dados = json.load(resposta)
    saida = Path(__file__).resolve().parents[1] / "dados" / "medianas.json"
    saida.parent.mkdir(exist_ok=True)
    conteudo = converter(dados)
    with NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=saida.parent, delete=False
    ) as temp:
        json.dump(conteudo, temp, ensure_ascii=False, sort_keys=True)
    Path(temp.name).replace(saida)
    print(f"Referências disponíveis em {len(conteudo['zonas'])} concelhos.")
