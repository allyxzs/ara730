# Changelog

## 1.0.0 — 2026-12-15

- Lançamento inicial do ARA 730 · Chaos Testing.
- Parser de plano de chaos em texto (`alvo`, `hipotese`, SLO, janela,
  `rollback` e linhas `falha = tipo; probabilidade=…; duracao_min=…;
  inicio_min=…; raio_pct=…; intensidade=…`), com tipos `latencia`, `erro`,
  `queda`, `cpu` e `perda` e erros com número da linha.
- Travas de segurança: sem rollback ou raio de impacto acima de 50% =
  BLOQUEADO; alertas para raio largo, probabilidade alta e duração longa.
- Simulação determinística local (LCG próprio, seed do plano): série
  temporal de latência/erro por minuto, disponibilidade, p95, queima do
  orçamento de erro e veredito da hipótese (CONFIRMADA/REFUTADA/BLOQUEADO).
- CLI `demo`, `plano`, `simular [--seed N]`, `grafico`, `serve`,
  `--version`/`--help`; servidor só em 127.0.0.1:7300 com parque de
  demolição controlada, `GET /api/health`, `GET /api/demo`,
  `GET /api/plano` e `POST /api/simular`.
- README pt-BR com demo.gif, logo, print e grafico.svg gerado pelo
  próprio código; testes de núcleo, CLI e servidor.
