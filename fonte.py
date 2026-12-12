"""Consultas públicas do e-Leilões com ligações HTTPS reutilizáveis."""

import json
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from http.client import HTTPException, HTTPSConnection
from queue import SimpleQueue
from urllib.parse import urlencode

CAMPOS = (
    "referencia",
    "titulo",
    "moradaDistrito",
    "moradaConcelho",
    "moradaFreguesia",
    "capa",
    "modalidadeId",
    "dataInicio",
    "valorBase",
    "valorMinimo",
    "lanceAtual",
    "dataFim",
)


@contextmanager
def consultas():
    """Reservar uma ligação por pedido, com um máximo de quatro em curso."""
    ligacoes = SimpleQueue()
    for _ in range(4):
        ligacoes.put(HTTPSConnection("www.e-leiloes.pt", timeout=20))

    def obter(caminho):
        ligacao = ligacoes.get()
        try:
            for tentativa in range(3):
                try:
                    ligacao.request(
                        "GET", caminho, headers={"Accept": "application/json"}
                    )
                    resposta = ligacao.getresponse()
                    corpo = resposta.read()
                    if resposta.status == 200:
                        return json.loads(corpo)
                    if resposta.status < 500:
                        raise ValueError(
                            f"Consulta recusada pela origem (HTTP {resposta.status})."
                        )
                    raise OSError(f"Origem indisponível (HTTP {resposta.status}).")
                except (OSError, HTTPException):
                    ligacao.close()
                    if tentativa == 2:
                        raise
                    time.sleep(2**tentativa)
        finally:
            ligacoes.put(ligacao)

    try:
        yield obter
    finally:
        while not ligacoes.empty():
            ligacoes.get().close()


def listar(obter):
    def pagina(inicio):
        parametros = {
            "first": inicio,
            "rows": 12,
            "sortField": "dataFim",
            "sortOrder": 1,
            "filters": {"tipo": {"value": 1, "matchMode": "equals"}},
        }
        consulta = urlencode({"tableParams": json.dumps(parametros)})
        resposta = obter("/api/Eventos/?" + consulta)
        info = resposta["pagination"]
        if (
            info["first"] != inicio
            or resposta.get("errors")
            or resposta.get("exception")
        ):
            raise ValueError(
                "Resposta inválida do e-Leilões. A recolha anterior foi preservada."
            )
        return resposta["list"], info["total"]

    primeira, total = pagina(0)
    if not primeira and total == 0:
        return []
    tamanho = len(primeira)
    if not tamanho or tamanho > total:
        raise ValueError("A primeira página está incompleta.")
    itens = list(primeira)
    with ThreadPoolExecutor(max_workers=4) as grupo:
        for parte, anunciado in grupo.map(pagina, range(tamanho, total, tamanho)):
            if anunciado != total or len(parte) != min(tamanho, total - len(itens)):
                raise ValueError(
                    "A listagem mudou durante a consulta. Repita a recolha."
                )
            itens.extend(parte)

    referencias = {item["referencia"] for item in itens}
    if len(referencias) != total or not all(referencias):
        raise ValueError("Existem referências repetidas ou em falta. Repita a recolha.")
    return [
        {campo: item.get(campo) for campo in CAMPOS}
        for item in itens
        if item["tipoId"] == 1 and not (item["terminado"] or item["cancelado"])
    ]
