"""Produzir uma página única sem dependências de rede."""

import json
from pathlib import Path

from .analise import comparar
from .paths import DIST, MEDIANAS, SITE
from .servidor import indice_zonas, painel, versao_ficheiro


def demonstracao():
    """Anúncios inventados, isolados da base pessoal e sem ligações fictícias."""
    serie = json.loads(MEDIANAS.read_bytes())
    locais = [
        ("Porto", "Gondomar"),
        ("Faro", "Tavira"),
        ("Lisboa", "Cascais"),
        ("Braga", "Braga"),
        ("Porto", "Vila Nova de Gaia"),
        ("Setúbal", "Almada"),
        ("Faro", "Lagos"),
        ("Coimbra", "Coimbra"),
        ("Lisboa", "Lisboa"),
        ("Faro", "Olhão"),
        ("Porto", "Porto"),
        ("Leiria", "Leiria"),
        ("Aveiro", "Espinho"),
        ("Faro", "Loulé"),
        ("Lisboa", "Sintra"),
        ("Porto", "Matosinhos"),
        ("Faro", "Faro"),
        ("Porto", "Maia"),
    ]
    lotes = []
    for n, (distrito, nome) in enumerate(locais * 2):
        tipo = "Moradia" if n % 3 == 1 else "Apartamento"
        t = f"T{1 + (n * 7) % 4}"
        minimo = 89500 + (n * 23700) % 210000
        lote = {
            "referencia": f"DEMO-{n + 1:02}",
            "titulo": f"{tipo} {t} em {nome}",
            "subtipo": tipo,
            "tipologia": t,
            "moradaConcelho": nome,
            "moradaDistrito": distrito,
            "area": 54 + (n * 13) % 104,
            "valorMinimo": minimo,
            "valorBase": round(minimo / 0.85, 2),
            "lanceAtual": minimo + 3250 if n % 3 == 0 else None,
            "modalidadeId": 1 + int(n % 4 == 2),
            "dataFim": f"2027-03-{n % 28 + 1:02}T{10 + n % 8}:30:00",
            "sinais": {"Direito parcial": "Venda de metade indivisa."}
            if n == 8
            else {},
        }
        lote["mercado"] = comparar(lote, serie)
        lotes.append(lote)
    return {"atualizado": None, "lotes": lotes, "demonstracao": True}


def construir(destino: Path = DIST / "ia-leiloes.html", *, local=False):
    dados = painel() if local else demonstracao()
    if not dados["lotes"]:
        raise ValueError("Recolha o catálogo antes da exportação local.")
    ficheiro = SITE / "territorio.json"
    zonas, _, _ = indice_zonas(ficheiro, versao_ficheiro(ficheiro))
    agregado = {
        "dados": dados,
        "zonas": json.loads(zonas),
        "limites": json.loads(ficheiro.read_bytes()),
    }
    # Impedir que um título da fonte feche a etiqueta de dados do HTML.
    conteudo = json.dumps(agregado, ensure_ascii=False, separators=(",", ":")).replace(
        "<", r"\u003c"
    )

    def ler(nome):
        return (SITE / nome).read_text(encoding="utf-8")

    documento = ler("index.html")
    estilos = ler("leaflet/leaflet.css") + "\n" + ler("estilo.css")
    documento = documento.replace(
        '<link rel="stylesheet" href="estilo.css" />', "<style>" + estilos + "</style>"
    )
    for ficheiro_js in ("app.js", "mapa.js"):
        documento = documento.replace(
            f'<script defer src="{ficheiro_js}"></script>', ""
        )
    scripts = "".join(
        "<script>\n" + ler(nome) + "\n</script>"
        for nome in ("leaflet/leaflet.js", "mapa.js", "app.js")
    )
    bloco = '<script type="application/json" id="pacote">' + conteudo + "</script>"
    destino.parent.mkdir(exist_ok=True, parents=True)
    destino.write_text(
        documento.replace("</body>", bloco + scripts + "</body>"), encoding="utf-8"
    )
    return destino
