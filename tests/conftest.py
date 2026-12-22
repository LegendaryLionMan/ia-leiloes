import os
import re
import shutil
import subprocess
import threading
from contextlib import contextmanager
from functools import partial
from http.server import ThreadingHTTPServer
from pathlib import Path
from queue import Empty, Queue

import pytest

from ia_leiloes import bundler, servidor
from ia_leiloes.cli import main
from ia_leiloes.paths import MEDIANAS, RAIZ


@pytest.fixture(scope="session")
def rust_bin():
    nome = os.environ.get("IA_LEILOES_BIN")
    if not nome:
        pytest.skip("Defina IA_LEILOES_BIN para testar o executável Rust.")
    ficheiro = Path(nome).resolve()
    assert ficheiro.is_file(), f"Executável Rust inexistente: {ficheiro}"
    return ficheiro


@pytest.fixture(params=["python", "rust"])
def programa(request):
    if request.param == "rust":
        request.getfixturevalue("rust_bin")
    return request.param


@pytest.fixture
def base(tmp_path):
    return tmp_path / "catálogo.db"


@pytest.fixture
def medianas(tmp_path):
    destino = tmp_path / "medianas.json"
    shutil.copyfile(MEDIANAS, destino)
    return destino


@pytest.fixture
def ambiente_rust(rust_bin, tmp_path, base, medianas):
    pasta = tmp_path / "Aplicação portátil"
    pasta.mkdir()
    return {
        "cwd": pasta,
        "env": {
            **os.environ,
            "IA_LEILOES_DB": str(base),
            "IA_LEILOES_MEDIANAS": str(medianas),
        },
    }


@pytest.fixture
def executar_rust(rust_bin, ambiente_rust):
    def executar(*argumentos):
        return subprocess.run(
            [str(rust_bin), *argumentos],
            capture_output=True,
            encoding="utf-8",
            timeout=30,
            **ambiente_rust,
        )

    return executar


@pytest.fixture
def iniciar_rust(rust_bin, ambiente_rust):
    @contextmanager
    def iniciar(comando="servir", opcao="--porta"):
        with subprocess.Popen(
            [str(rust_bin), comando, opcao, "0"],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            encoding="utf-8",
            **ambiente_rust,
        ) as processo:
            saida = Queue()

            def ler():
                for linha in processo.stdout:
                    saida.put(linha)
                saida.put(None)

            tarefa = threading.Thread(target=ler, daemon=True)
            tarefa.start()
            try:
                linha = saida.get(timeout=15)
                assert linha is not None, "O servidor terminou antes de escutar."
                endereco = re.search(r"http://127\.0\.0\.1:[1-9]\d*/?", linha)
                assert endereco, linha
                yield endereco.group().rstrip("/")
            except Empty:
                pytest.fail("O servidor Rust não apresentou o endereço local.")
            finally:
                if processo.poll() is None:
                    processo.terminate()
                try:
                    processo.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    processo.kill()
                    processo.wait(timeout=5)
                tarefa.join(timeout=5)

    return iniciar


@pytest.fixture
def iniciar_painel(programa, request, monkeypatch, base, medianas):
    if programa == "rust":
        return request.getfixturevalue("iniciar_rust")

    resposta = servidor.resposta_catalogo
    monkeypatch.setattr(servidor, "MEDIANAS", medianas)
    monkeypatch.setattr(servidor, "resposta_catalogo", partial(resposta, base))

    @contextmanager
    def iniciar():
        pedido = partial(servidor.Pedido, directory=RAIZ / "site")
        with ThreadingHTTPServer(("127.0.0.1", 0), pedido) as http:
            tarefa = threading.Thread(target=http.serve_forever, daemon=True)
            tarefa.start()
            try:
                yield f"http://127.0.0.1:{http.server_port}"
            finally:
                http.shutdown()
                tarefa.join()

    return iniciar


@pytest.fixture
def executar(programa, request, monkeypatch, base, medianas):
    if programa == "rust":
        processo = request.getfixturevalue("executar_rust")

        def comando(*argumentos):
            return processo(*argumentos).returncode

        return comando

    monkeypatch.setattr(servidor, "MEDIANAS", medianas)
    monkeypatch.setattr(bundler, "MEDIANAS", medianas)
    monkeypatch.setattr(bundler, "painel", partial(servidor.painel, base))
    return lambda *argumentos: main(list(argumentos))
