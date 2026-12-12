# Publicação de versões

1. Confirmar com o responsável a versão SemVer, o envio de main e a publicação da etiqueta. A primeira versão prevista consta de project-status.json.
2. Atualizar a versão no manifesto e descrever as alterações em CHANGELOG.md. Executar testes, auditoria e a verificação local `python tools/versao.py v0.1.0`, substituindo o número pelo aprovado.
3. Após aprovação, enviar main ao origin, criar a etiqueta anotada vX.Y.Z no commit verificado e enviá-la. O fluxo de release confirma a versão, repete testes e auditoria, empacota o código rastreado e cria uma GitHub Release com o arquivo e a soma SHA-256.
4. Conferir os anexos e o histórico da release no GitHub. Para corrigir uma versão publicada, preparar uma nova versão.

Quando mudar a descrição ou os tópicos do manifesto, executar `python tools/about.py` para os sincronizar com [LegendaryLionMan/ia-leiloes](https://github.com/LegendaryLionMan/ia-leiloes). O comando valida o destino e requer GitHub CLI autenticado com acesso de administração.
