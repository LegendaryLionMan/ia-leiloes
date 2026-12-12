"""Ponto de entrada compatível com as primeiras versões do IA Leilões."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "src"))
from ia_leiloes.cli import main

if __name__ == "__main__":
    raise SystemExit(main())
