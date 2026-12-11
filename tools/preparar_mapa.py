"""Simplificar os limites distritais da CAOP para consulta local."""
import json
import sys
from pathlib import Path

def converter(origem):
    zonas = []
    for f in json.loads(origem.read_text(encoding="utf-8"))["features"]:
        partes = []
        for poligono in f["geometry"]["coordinates"]:
            anel = poligono[0]
            pontos = []
            for lon, lat, *_ in anel:
                x, y = round((lon+9.55)*75), round((42.18-lat)*96)
                if not pontos or abs(x-pontos[-1][0])+abs(y-pontos[-1][1]) >= 2:
                    pontos.append((x,y))
            if len(pontos) >= 3:
                partes.append("M"+" ".join(f"{x},{y}" for x,y in pontos)+"Z")
        zonas.append({"nome": f["properties"]["Distrito"].title().replace(" Do "," do "), "tracado": "".join(partes)})
    return zonas

if __name__ == "__main__":
    destino = Path(__file__).resolve().parents[1] / "site" / "distritos.json"
    destino.write_text(json.dumps(converter(Path(sys.argv[1])),ensure_ascii=False), encoding="utf-8")
