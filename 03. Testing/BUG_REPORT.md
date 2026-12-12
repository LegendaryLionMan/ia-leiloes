# Registo de problemas

## SEG-01 · Conteúdo sensível na saída da auditoria

Em 12 de dezembro de 2026, o CodeQL identificou uma saída que podia incluir parte de uma sequência detetada. A correção mantém regra, caminho e linha. O teste `test_auditoria_omite_valores` usa uma amostra sintética para verificar a redação. Rever o [alerta no GitHub](https://github.com/LegendaryLionMan/ia-leiloes/security/code-scanning/1) após a integração.

## INE-01 · Acesso direto intermitente

O pedido ao INE excedeu o tempo limite durante a atualização de 12 de dezembro de 2026. A série guardada permanece utilizável. Para repetir, executar `python tools/atualizar_ine.py`, verificar o período e comparar o número de municípios. Registar a origem de qualquer resposta importada com `--ficheiro`.

## CI-01 · Diretório de testes em ambiente limpo

Na revisão 2b772de, o primeiro ensaio em Ubuntu falhou ao preparar os ficheiros temporários em Python 3.11 e 3.13. O comando verify passou a criar a pasta de trabalho e a reservar um diretório temporário por execução. Repetir em cópia limpa, sem dados locais. O relatório da auditoria usa uma categoria fixa para possíveis credenciais.

## Próxima investigação

Acrescente o identificador, a revisão, o ambiente, os passos, o resultado observado, a evidência da correção e a próxima verificação ao problema correspondente. Use referências de exemplo e omita dados pessoais.
