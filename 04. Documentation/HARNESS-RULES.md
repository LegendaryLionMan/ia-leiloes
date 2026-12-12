# Colaboração entre assistentes

Codex, Claude, Gemini, Copilot e outros assistentes consultam [AGENTS.md](../AGENTS.md) e a mesma política de estrutura. O projeto é autónomo e não altera definições globais de outras ferramentas.

Para coordenar sessões na mesma pasta, verifique e reserve a tarefa.

```sh
python tools/project.py lock --status
python tools/project.py lock --owner sessao-01 --note "Rever tipologias"
python tools/project.py unlock --owner sessao-01
```

A reserva é local. Se houver várias máquinas, consulte também os problemas com a etiqueta `in-work` através de status. Identifique o responsável e a tarefa no problema da equipa. Termine a sessão com testes, estado do Git, limitações e próximo passo no documento da fase afetada.
