"""Regras comuns de estrutura, documentação e segurança."""

import json
import re
import struct
import subprocess
import sys
from urllib.parse import unquote

from ia_leiloes.paths import MANIFESTO, RAIZ
from tools import security_audit


def test_raiz_e_fases():
    permitidos = {
        ".agents",
        ".github",
        ".githooks",
        ".gitignore",
        ".gitattributes",
        ".editorconfig",
        "AGENTS.md",
        "README.md",
        "CHANGELOG.md",
        "LICENSE",
        "SECURITY.md",
        ".security-ignore.json",
        "GEMINI.md",
        "CLAUDE.md",
        "servidor.py",
        "project-status.json",
        "pyproject.toml",
        "dados",
        "docs",
        "site",
        "src",
        "tests",
        "tools",
        "qa_screenshots",
    }
    fases = {
        "00. Requirements": ["REQUIREMENTS"],
        "01. Planning": ["IDEAS", "PLAN", "PROJECT-REVIEW"],
        "02. Implementation": ["README", "MODULES"],
        "03. Testing": ["TESTING", "BUG_REPORT"],
        "04. Documentation": [
            "USER_MANUAL",
            "TECHNICAL",
            "SKILLS",
            "STRUCTURE-POLICY",
            "GIT-WORKFLOW",
            "DEVELOPMENT",
            "HARNESS-RULES",
            "BOILERPLATE-UPGRADES",
            "WRITING-GUIDE",
            "VISUAL-GUIDE",
            "GLOSSARY",
        ],
        "05. Go-Live": ["RELEASE"],
    }
    for rel in (
        "tools/check_documentation.py",
        "tools/security_gate.py",
        "tools/deps_check.py",
        "tests/test_documentation.py",
    ):
        assert (RAIZ / rel).is_file(), rel
    ignorados = {
        ".git",
        ".pytest_cache",
        ".venv",
        "venv",
        "__pycache__",
        "build",
        "dist",
        ".tmp",
        ".ruff_cache",
        ".mypy_cache",
        ".coverage",
        ".meta",
        ".idea",
        ".vscode",
        "node_modules",
        ".env",
    }
    assert not {p.name for p in RAIZ.iterdir()} - permitidos - set(fases) - ignorados
    for fase, documentos in fases.items():
        for nome in documentos:
            assert (RAIZ / fase / (nome + ".md")).stat().st_size > 80
    estado = json.loads(MANIFESTO.read_bytes())
    assert estado["fase"] in fases and estado["fase"].startswith(estado["stage"])
    assert len(estado["boilerplate"]) == 2


def test_guias_e_competencias():
    def inventario(pasta):
        return {
            p.relative_to(pasta): p.read_bytes()
            for p in pasta.rglob("*")
            if p.is_file()
        }

    agentes = inventario(RAIZ / ".agents/skills")
    assert agentes and agentes == inventario(RAIZ / ".github/skills")
    for caminho in ("CLAUDE.md", "GEMINI.md", ".github/copilot-instructions.md"):
        texto = (RAIZ / caminho).read_text(encoding="utf8")
        assert "AGENTS.md" in texto and len(texto) < 500
    for doc in [RAIZ / "README.md", *RAIZ.glob("0*/*.md"), *RAIZ.glob(".github/*.md")]:
        for link in re.findall(
            r'\]\(([^)]+)\)|(?:src|href)="([^"]+)"', doc.read_text(encoding="utf8")
        ):
            href = next(filter(bool, link))
            if not href.startswith(("https:", "http:", "#")):
                assert (doc.parent / unquote(href.split("#")[0])).is_file(), (doc, href)


def test_marca_galeria_e_versoes():
    readme = (RAIZ / "README.md").read_text(encoding="utf8")
    assert "04.%20Documentation/header-banner.png" in readme[:180]
    assert struct.unpack(
        ">II", (RAIZ / "04. Documentation/header-banner.png").read_bytes()[16:24]
    ) == (2240, 720)
    imagens = list((RAIZ / "qa_screenshots").glob("0[1-6]_*.png"))
    assert len(imagens) == 6
    assert all(f.name in readme for f in imagens)
    subprocess.run(
        [
            sys.executable,
            "tools/versao.py",
            "v" + json.loads(MANIFESTO.read_bytes())["versao"],
        ],
        cwd=RAIZ,
        check=True,
    )


def test_auditoria_omite_valores(tmp_path, capsys):
    chave = "ghp_" + "b" * 36
    (tmp_path / "amostra.txt").write_text(chave, encoding="utf8")
    assert security_audit.main(["--root", str(tmp_path)]) == 1
    texto = capsys.readouterr().out
    assert chave[:12] not in texto and "amostra.txt:1" in texto
