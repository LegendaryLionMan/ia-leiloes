"""Criar os anexos de uma versão validada a partir do Git."""

import argparse
import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path
from zipfile import ZipFile

RAIZ = Path(__file__).resolve().parents[1]


def empacotar(etiqueta, rust_bin=None, windows_exe=None):
    def executar(*args):
        subprocess.run(args, cwd=RAIZ, check=True)

    executar(sys.executable, "tools/versao.py", etiqueta)
    binarios = RAIZ / "src/rust/target/release"
    nome_binario = "ia-leiloes.exe" if sys.platform == "win32" else "ia-leiloes"
    rust_bin = Path(rust_bin or binarios / nome_binario).resolve()
    windows_exe = Path(windows_exe or binarios / "ia-leiloes.exe").resolve()
    versao = subprocess.check_output(
        [str(rust_bin), "--version"], cwd=RAIZ, text=True, encoding="utf-8"
    ).strip().split()
    if not versao or versao[-1] != etiqueta.removeprefix("v"):
        raise ValueError("Versão do executável incompatível com a etiqueta.")
    with windows_exe.open("rb") as ficheiro:
        if ficheiro.read(2) != b"MZ":
            raise ValueError("Executável Windows inválido.")
        # A posição do cabeçalho PE está nos quatro bytes a partir de 0x3c.
        ficheiro.seek(0x3C)
        ficheiro.seek(int.from_bytes(ficheiro.read(4), "little"))
        if ficheiro.read(6) != b"PE\x00\x00\x64\x86":
            raise ValueError("Esperava um executável Windows x64.")
    saida = RAIZ / "dist"
    saida.mkdir(exist_ok=True)
    nome = f"ia-leiloes-{etiqueta}"
    zipfile = saida / (nome + ".zip")
    html = saida / (nome + ".html")
    exe = saida / (nome + "-windows-x64.exe")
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
        ficheiros = arquivo.namelist()
        if arquivo.testzip() or any(
            "/.tmp/" in n
            or "/target/" in n
            or n.endswith((".db", ".db-shm", ".db-wal", ".sqlite", ".sqlite3", ".env"))
            for n in ficheiros
        ):
            raise ValueError("Conteúdo do ZIP inválido.")
        if any(
            f"{nome}/src/rust/{f}" not in ficheiros for f in ("Cargo.toml", "Cargo.lock")
        ):
            raise ValueError("Falta o código Rust no ZIP.")
    executar(str(rust_bin), "build", "--out", str(html))
    documento = html.read_text(encoding="utf-8")
    pacote = json.loads(documento.split('id="pacote">', 1)[1].split("</script>", 1)[0])
    demo = pacote["dados"]
    referencias = {lote["referencia"] for lote in demo["lotes"]}
    if (
        demo.get("demonstracao") is not True
        or len(demo["lotes"]) != 36
        or referencias != {f"DEMO-{n:02}" for n in range(1, 37)}
    ):
        raise ValueError("A demonstração tem conteúdo inesperado.")
    shutil.copyfile(windows_exe, exe)
    somas = "".join(
        f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n"
        for p in (zipfile, html, exe)
    )
    (saida / "SHA256SUMS.txt").write_text(somas, encoding="utf-8", newline="\n")
    (saida / "notas.md").write_text(
        f"## IA Leilões {etiqueta}\n\n"
        "Explore imóveis por distrito e concelho, compare o valor por metro quadrado com a mediana do INE e consulte as condições de cada venda.\n\n"
        f"- **{html.name}** — demonstração autónoma com 36 anúncios fictícios. Abra o ficheiro no navegador.\n"
        f"- **{exe.name}** — executável autónomo para Windows x64. No PowerShell, execute `.\\{exe.name} recolher` e `.\\{exe.name} servir`.\n"
        f"- **{zipfile.name}** — código-fonte Rust e Python. Para usar a versão Python 3.11 ou superior, extraia o ZIP e execute `python servidor.py recolher` e depois `python servidor.py servir`.\n"
        "- **SHA256SUMS.txt** — somas de verificação dos três ficheiros.\n\n"
        "[Demonstração no navegador](https://legendarylionman.github.io/ia-leiloes/) · "
        f"[Histórico](https://github.com/LegendaryLionMan/ia-leiloes/blob/{etiqueta}/CHANGELOG.md)\n",
        encoding="utf-8",
    )
    print(somas)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("etiqueta")
    parser.add_argument("--rust-bin", type=Path, help="Executável Rust para gerar a demonstração")
    parser.add_argument("--windows-exe", type=Path, help="Executável Windows verificado")
    op = parser.parse_args()
    empacotar(op.etiqueta, op.rust_bin, op.windows_exe)
