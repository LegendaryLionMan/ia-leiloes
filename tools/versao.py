"""Validar a etiqueta de publicação e as notas da versão."""

import json
import re
import sys
import tomllib
from pathlib import Path

raiz = Path(__file__).resolve().parents[1]
versao = json.loads((raiz / "project-status.json").read_text(encoding="utf-8"))[
    "versao"
]
numero = r"(?:0|[1-9][0-9]*)"
if not re.fullmatch(rf"{numero}\.{numero}\.{numero}", versao) or sys.argv[1:] != [
    "v" + versao
]:
    raise SystemExit("Etiqueta incompatível com a versão do manifesto.")
historico = (raiz / "CHANGELOG.md").read_text(encoding="utf-8")
if not re.search(r"^## " + re.escape(versao) + r"(?:\s|$)", historico, re.M):
    raise SystemExit("Falta uma entrada para a versão no histórico.")
metadados = tomllib.loads((raiz / "pyproject.toml").read_text(encoding="utf-8"))
cargo = tomllib.loads((raiz / "src/rust/Cargo.toml").read_text(encoding="utf-8"))
lock = tomllib.loads((raiz / "src/rust/Cargo.lock").read_text(encoding="utf-8"))
marca = json.loads((raiz / "tools/branding.json").read_bytes())
if marca["version"] != versao or metadados["project"]["version"] != versao:
    raise SystemExit(
        "O manifesto, a identidade visual e o pacote têm versões diferentes."
    )
if cargo["package"]["name"] != "ia-leiloes" or cargo["package"]["version"] != versao:
    raise SystemExit("O pacote Rust tem uma versão incompatível com o manifesto.")
versoes_lock = [p["version"] for p in lock["package"] if p["name"] == "ia-leiloes"]
if versoes_lock != [versao]:
    raise SystemExit("O Cargo.lock tem uma versão incompatível com o manifesto.")
for nome, trecho in {
    "src/ia_leiloes/__init__.py": f'__version__ = "{versao}"',
    "site/index.html": f'name="version" content="{versao}"',
    "README.md": f"v{versao}",
}.items():
    if trecho not in (raiz / nome).read_text(encoding="utf-8"):
        raise SystemExit(f"Falta a versão {versao} em {nome}.")
print(f"Versão {versao} verificada.")
