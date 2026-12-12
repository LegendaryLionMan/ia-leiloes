# Desenvolvimento

Use Python 3.11 ou superior e uma cópia do repositório. Crie um ambiente virtual e instale as dependências de desenvolvimento.

```sh
python -m venv .venv
```

Ative o ambiente no terminal. Em PowerShell use `.venv\Scripts\Activate.ps1`. Em macOS ou Linux use `. .venv/bin/activate`.

```sh
python -m pip install -e ".[dev]"
python -m playwright install chromium
python tools/project.py hooks
python tools/project.py status
python tools/project.py doctor
python tools/project.py verify
```

A instalação editável disponibiliza `ia-leiloes` e `python -m ia_leiloes`. Os comandos `python servidor.py recolher` e `python servidor.py servir` continuam disponíveis sem instalar o pacote. Para trabalhar sem acesso ao GitHub use `--offline` em status e doctor. O teste completo usa exemplos locais.
