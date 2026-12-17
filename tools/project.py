"""Manutenção do repositório IA Leilões."""

import argparse
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path
from tempfile import TemporaryDirectory

RAIZ = Path(__file__).resolve().parents[1]
ESTADO = RAIZ / "project-status.json"
RESERVA = RAIZ / ".tmp" / "sessao.json"


def executar(*args):
    subprocess.run(args, cwd=RAIZ, check=True)


def saida(*args):
    return subprocess.check_output(
        args, cwd=RAIZ, text=True, encoding="utf8", timeout=20
    ).strip()


def modelos(estado, offline, plano):
    for fonte in estado["boilerplate"]:
        nome = fonte.get("repo") or fonte["repositorio"]
        atual = fonte.get("version") or fonte["versao"]
        revisao = fonte.get("revision") or fonte.get("revisao", "")
        print(f"{nome} · {atual} · {revisao[:8]}")
        if not offline:
            recente = saida(
                "gh",
                "release",
                "view",
                "-R",
                nome,
                "--json",
                "tagName",
                "--jq",
                ".tagName",
            )
            if recente.lstrip("v") != atual.lstrip("v"):
                print(
                    f"Versão publicada {recente} · https://github.com/{nome}/compare/{atual}...{recente}"
                )
            if plano and revisao:
                print(
                    saida(
                        "gh",
                        "api",
                        f"repos/{nome}/compare/{revisao}...main",
                        "--jq",
                        ".files[].filename",
                    )
                )


def reserva(op):
    if op.status:
        print(
            RESERVA.read_text(encoding="utf8")
            if RESERVA.exists()
            else "Sem reserva local."
        )
    elif not op.owner:
        raise SystemExit("Indique o responsável em --owner.")
    elif op.acao == "lock":
        RESERVA.parent.mkdir(exist_ok=True)
        try:
            with RESERVA.open("x", encoding="utf8") as f:
                json.dump(
                    {
                        "responsavel": op.owner,
                        "tarefa": op.note,
                        "inicio": datetime.now(timezone.utc).isoformat(),
                    },
                    f,
                    ensure_ascii=False,
                )
        except FileExistsError:
            raise SystemExit("Já existe uma reserva. Consulte lock --status.") from None
    elif RESERVA.exists():
        if json.loads(RESERVA.read_bytes())["responsavel"] != op.owner:
            raise SystemExit("A reserva pertence a outra sessão.")
        RESERVA.unlink()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    acoes = parser.add_subparsers(dest="acao", required=True)
    for nome in ("lock", "unlock"):
        p = acoes.add_parser(nome)
        p.add_argument("--status", action="store_true")
        p.add_argument("--owner")
        p.add_argument("--note", default="")
    for nome in (
        "status",
        "doctor",
        "upgrade",
        "version",
        "check",
        "verify",
        "sync-github",
        "hooks",
        "build",
    ):
        p = acoes.add_parser(nome)
        if nome in ("doctor", "status", "version", "upgrade"):
            p.add_argument("--offline", action="store_true")
        if nome == "upgrade":
            grupo = p.add_mutually_exclusive_group()
            grupo.add_argument("--check", action="store_true")
            grupo.add_argument("--plan", action="store_true")
    op = parser.parse_args()
    estado = json.loads(ESTADO.read_bytes())
    py = sys.executable
    if op.acao in ("lock", "unlock"):
        reserva(op)
    elif op.acao in ("status", "doctor", "version", "upgrade"):
        executar(py, "servidor.py", "doctor" if op.acao == "doctor" else "status")
        if op.acao == "doctor":
            executar(py, "tools/versao.py", "v" + estado["versao"])
        if RESERVA.exists():
            print(RESERVA.read_text(encoding="utf8"))
        if not op.offline and op.acao in ("status", "doctor"):
            origem = saida("git", "ls-remote", "origin", "refs/heads/main").split()[0]
            print("Ramo remoto ·", origem[:8])
            if origem != saida("git", "rev-parse", "HEAD"):
                print(
                    "HEAD difere de origin/main. Confira a base do ramo antes de editar."
                )
            print(
                saida(
                    "gh",
                    "issue",
                    "list",
                    "-R",
                    estado["github"]["repositorio"],
                    "--label",
                    "in-work",
                    "--json",
                    "number,title",
                    "--jq",
                    ".[] | [.number,.title] | @tsv",
                )
                or "Sem reservas no GitHub."
            )
        modelos(estado, op.offline, getattr(op, "plan", False))
    elif op.acao == "sync-github":
        executar(py, "tools/about.py")
    elif op.acao == "hooks":
        executar("git", "config", "--local", "core.hooksPath", ".githooks")
    elif op.acao == "build":
        executar(py, "servidor.py", "build")
    else:
        executar(py, "tools/versao.py", "v" + estado["versao"])
        executar(py, "tools/security_audit.py")
        if op.acao == "verify":
            executar(py, "servidor.py", "build")
        testes = ["tests/test_project_hygiene.py"] if op.acao == "check" else ["tests"]
        with TemporaryDirectory(prefix="ia-leiloes-testes-") as pasta:
            executar(py, "-m", "pytest", *testes, "-q", f"--basetemp={pasta}/pytest")


if __name__ == "__main__":
    main()
