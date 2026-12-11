"""Validar a etiqueta de publicação e as notas da versão."""
import json
import re
import sys
from pathlib import Path

raiz = Path(__file__).resolve().parents[1]
versao = json.loads((raiz / "project-status.json").read_text(encoding="utf-8"))["versao"]
numero = r"(?:0|[1-9][0-9]*)"
if not re.fullmatch(rf"{numero}\.{numero}\.{numero}", versao) or sys.argv[1:] != ["v" + versao]:
    raise SystemExit("Etiqueta incompatível com a versão do manifesto.")
historico = (raiz / "CHANGELOG.md").read_text(encoding="utf-8")
if not re.search(r"^## " + re.escape(versao) + r"(?:\s|$)", historico, re.M):
    raise SystemExit("Falta uma entrada para a versão no histórico.")
print(f"Versão {versao} verificada.")
