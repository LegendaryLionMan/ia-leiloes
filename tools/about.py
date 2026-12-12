"""Sincronizar a secção About do novo repositório."""

import json
import subprocess
from pathlib import Path

raiz = Path(__file__).resolve().parents[1]
dados = json.loads((raiz / "project-status.json").read_text(encoding="utf-8"))["github"]
destino = dados["repositorio"]
origem = subprocess.check_output(
    ["git", "remote", "get-url", "origin"], cwd=raiz, text=True
).strip()
if origem.removesuffix(".git") not in {
    f"https://github.com/{destino}",
    f"git@github.com:{destino}",
}:
    raise SystemExit(
        "O origin deve apontar para o novo repositório indicado no manifesto."
    )
argumentos = [
    "gh",
    "repo",
    "edit",
    destino,
    "--description",
    dados["descricao"],
    "--homepage",
    dados["homepage"],
]
for topico in dados["topicos"]:
    argumentos.extend(["--add-topic", topico])
subprocess.run(argumentos, check=True)
