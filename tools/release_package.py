"""Criar os anexos de uma versão validada a partir do Git."""

import hashlib
import subprocess
import sys
from pathlib import Path
from zipfile import ZipFile

RAIZ = Path(__file__).resolve().parents[1]


def empacotar(etiqueta):
    def executar(*args):
        subprocess.run(args, cwd=RAIZ, check=True)

    executar(sys.executable, "tools/versao.py", etiqueta)
    saida = RAIZ / "dist"
    saida.mkdir(exist_ok=True)
    nome = f"ia-leiloes-{etiqueta}"
    zipfile = saida / (nome + ".zip")
    html = saida / (nome + ".html")
    executar(
        "git",
        "archive",
        "--format=zip",
        f"--prefix={nome}/",
        "-o",
        str(zipfile),
        "HEAD",
    )
    with ZipFile(zipfile) as arquivo:
        if arquivo.testzip() or any(
            "/.tmp/" in n or n.endswith((".db", ".env")) for n in arquivo.namelist()
        ):
            raise ValueError("Conteúdo do ZIP inválido.")
    executar(sys.executable, "servidor.py", "build", "--out", str(html))
    somas = "".join(
        f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n"
        for p in (zipfile, html)
    )
    (saida / "SHA256SUMS.txt").write_text(somas, encoding="utf-8", newline="\n")
    (saida / "notas.md").write_text(
        f"## IA Leilões {etiqueta}\n\n"
        "Explore imóveis por distrito e concelho, compare o valor por metro quadrado com a mediana do INE e consulte as condições de cada venda.\n\n"
        f"- **{html.name}** — demonstração autónoma com 36 anúncios fictícios. Abra o ficheiro no navegador.\n"
        f"- **{zipfile.name}** — aplicação completa para Python 3.11 ou superior. Para anúncios reais, extraia o ZIP, execute `python servidor.py recolher` e depois `python servidor.py servir`.\n"
        "- **SHA256SUMS.txt** — somas de verificação dos dois ficheiros.\n\n"
        "[Demonstração no navegador](https://legendarylionman.github.io/ia-leiloes/) · "
        f"[Histórico](https://github.com/LegendaryLionMan/ia-leiloes/blob/{etiqueta}/CHANGELOG.md)\n",
        encoding="utf-8",
    )
    print(somas)


if __name__ == "__main__":
    empacotar(sys.argv[1])
