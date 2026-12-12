"""Caminhos comuns da aplicação e das ferramentas."""

import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
LOCAL = RAIZ / ".tmp"
if not (RAIZ / "project-status.json").is_file():
    RAIZ = Path(sys.prefix) / "share" / "ia-leiloes"
    LOCAL = Path.home() / ".ia-leiloes"
SITE = RAIZ / "site"
BASE = LOCAL / "catalogo.db"
MEDIANAS = RAIZ / "dados" / "medianas.json"
MANIFESTO = RAIZ / "project-status.json"
DIST = (RAIZ if LOCAL.name == ".tmp" else LOCAL) / "dist"
