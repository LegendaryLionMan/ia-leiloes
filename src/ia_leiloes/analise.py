"""Leitura dos anúncios e referência estatística da habitação."""

import json
import math
import re
import sqlite3
import unicodedata
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from http.client import HTTPException
from urllib.parse import quote

from .fonte import consultas

INE = "https://www.ine.pt/ine/json_indicador/pindica.jsp?op=2&varcd=0012241&lang=PT"
DISTRITOS = [
    "Aveiro",
    "Beja",
    "Braga",
    "Bragança",
    "Castelo Branco",
    "Coimbra",
    "Évora",
    "Faro",
    "Guarda",
    "Leiria",
    "Lisboa",
    "Portalegre",
    "Porto",
    "Santarém",
    "Setúbal",
    "Viana do Castelo",
    "Vila Real",
    "Viseu",
]
PADROES = {
    "Direito parcial": r"\b(?:indivis\w*|usufrut\w*|nua propriedade|quinh[aã]o|quota.parte|meação|metade|\d+\s*/\s*\d+\s+(?:d[aeo]|indivis)|parte indivisa|direito e a[çc][ãa]o)\b",
    "Ocupação mencionada": r"\b(?:ocupad[oa]s?|arrendad[oa]s?)\b",
    "Licenciamento": r"\b(?:sem licen[çc]a|aus[êe]ncia de licen[çc]a)\b",
    "Lote conjunto": r"\b(?:venda (?:em conjunto|conjunta)|conjunto de im[oó]veis|venda em bloco)\b",
}


def normal(texto):
    return "".join(
        c
        for c in unicodedata.normalize("NFD", str(texto).casefold())
        if not unicodedata.combining(c)
    )


def resumir(item):
    texto = " ".join(
        str(item.get(k) or "") for k in ("titulo", "descricao", "observacoes")
    )
    sinais = {}
    for nome, regra in PADROES.items():
        m = re.search(regra, texto, re.I)
        if m:
            sinais[nome] = texto[max(0, m.start() - 38) : m.end() + 54].strip()
    return {
        "area": item.get("areaUtilPrivativa"),
        "subtipo": item.get("subtipo"),
        "tipologia": item.get("tipologia"),
        "sinais": sinais,
        "variosPredios": len(item.get("descPredial") or []) > 1,
    }


def enriquecer(lotes, base):
    """Guardar em lotes curtos, sem bloquear a base durante os pedidos à origem."""
    agora = int(datetime.now(timezone.utc).timestamp())
    with sqlite3.connect(base) as db:
        db.execute(
            "CREATE TABLE IF NOT EXISTS detalhes(ref TEXT PRIMARY KEY, instante INTEGER, dados TEXT)"
        )
        existentes = {
            r[0]
            for r in db.execute(
                "SELECT ref FROM detalhes WHERE instante > ?", (agora - 86400,)
            )
        }
    pendentes = [i["referencia"] for i in lotes if i["referencia"] not in existentes]
    if not pendentes:
        return 0

    def consultar(ref):
        try:
            item = obter("/api/Eventos/" + quote(ref, safe="") + "/")["item"]
            if item["referencia"] == ref:
                return ref, agora, json.dumps(resumir(item), ensure_ascii=False)
        except (OSError, HTTPException, ValueError, KeyError, TypeError):
            return None

    falhas = 0
    with consultas() as obter, ThreadPoolExecutor(max_workers=4) as grupo:
        for inicio in range(0, len(pendentes), 48):
            bloco = pendentes[inicio : inicio + 48]
            validos = [d for d in grupo.map(consultar, bloco) if d]
            falhas += len(bloco) - len(validos)
            with sqlite3.connect(base) as db:
                db.executemany(
                    "INSERT OR REPLACE INTO detalhes VALUES (?,?,?)", validos
                )
    return falhas


def tipo_ine(tipo):
    m = re.fullmatch(r"T(\d+)(?:\+\d+| ou superior)?", str(tipo), re.I)
    if m:
        return ["T0/T1", "T0/T1", "T2", "T3", "T4+"][min(4, int(m[1]))]


def comparar(lote, dados):
    area = lote.get("area")
    motivo = None
    if not lote.get("subtipo"):
        motivo = "Detalhe da origem indisponível"
    elif lote["subtipo"] not in ("Apartamento", "Moradia"):
        motivo = "Uso sem referência residencial comparável"
    elif (
        lote.get("variosPredios")
        or {"Direito parcial", "Lote conjunto"} & lote.get("sinais", {}).keys()
    ):
        motivo = "Direito parcial ou lote conjunto"
    elif not isinstance(area, (int, float)) or not math.isfinite(area) or area <= 0:
        motivo = "Área privativa por confirmar"
    elif (
        not isinstance(lote.get("valorMinimo"), (int, float))
        or not math.isfinite(lote["valorMinimo"])
        or lote["valorMinimo"] <= 0
    ):
        motivo = "Valor mínimo por confirmar"
    else:
        nome = normal(lote.get("moradaConcelho"))
        zona = dados["zonas"].get(nome, {})
        codigo = dados.get("territorios", {}).get(nome)
        if codigo:
            prefixo = int(codigo[-4:-2])
            distrito = normal(lote.get("moradaDistrito"))
            if 1 <= prefixo <= 18 and distrito != normal(DISTRITOS[prefixo - 1]):
                zona = {}
            elif prefixo == 31 and distrito != "ilha da madeira":
                zona = {}
        tipo = tipo_ine(lote.get("tipologia"))
        taxa = zona.get(tipo)
        if not taxa:
            motivo = "Sem mediana municipal para a tipologia"
    if motivo:
        return {"motivo": motivo}
    preco = max(lote["valorMinimo"], lote.get("lanceAtual") or 0)
    estimativa = taxa * area
    return {
        "taxa": taxa,
        "tipo": tipo,
        "periodo": dados["periodo"],
        "referenciaZona": estimativa,
        "preco": preco,
        "porMetro": preco / area,
        "desvio": 100 * (1 - preco / estimativa),
        "desvioMinimo": 100 * (1 - lote["valorMinimo"] / estimativa),
    }
