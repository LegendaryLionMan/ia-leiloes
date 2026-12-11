"""Preparar os limites CAOP para consulta local (requer Shapely 2)."""
import json
import sys
from pathlib import Path

from shapely.geometry import shape
from shapely import to_geojson, set_precision


def nome(valor):
    return valor.title().replace(" Do ", " do ").replace(" Da ", " da ").replace(" De ", " de ")


def preparar(origem, campo):
    zonas = []
    for f in json.loads(Path(origem).read_text(encoding="utf-8"))["features"]:
        geometria = shape(f["geometry"]).simplify(0.002)
        zonas.append({
            "type": "Feature",
            "properties": {"nome": nome(f["properties"][campo]), "distrito": nome(f["properties"]["Distrito"])},
            "geometry": json.loads(to_geojson(set_precision(geometria, 0.0001))),
        })
    return zonas


if __name__ == "__main__":
    dados = {chave: preparar(origem, campo) for chave, origem, campo in [
        ("distritos", sys.argv[1], "Distrito"), ("concelhos", sys.argv[2], "Concelho")]}
    (Path(__file__).resolve().parents[1] / "site" / "territorio.json").write_text(
        json.dumps(dados, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
