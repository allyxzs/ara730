# ARA 730 · Chaos Testing

![Demonstração do ARA 730](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 730: alvo e bola de demolição dentro do cordão de isolamento">

**Quebre de propósito, dentro do cordão.** O ARA 730 é o parque de demolição
controlada da família ARA: você escreve um plano de chaos (alvo, hipótese,
falhas com probabilidade, duração e raio de impacto, métricas-limite e
rollback), as travas de segurança conferem se pode detonar e uma simulação
determinística local projeta latência, erros, disponibilidade e queima do
orçamento de erro — antes de qualquer experimento de verdade.

> É um **modelo local rotulado como simulação**: nada é quebrado, nenhum
> serviço é tocado, nada sai da sua máquina. Sem crates externas — só a
> stdlib do Rust.

## O que ele faz

- **Parser de plano** em texto simples (`chave = valor`), com erros que
  apontam a linha. Tipos de falha: `latencia`, `erro`, `queda`, `cpu`, `perda`.
- **Travas de segurança**: sem `rollback` definido ou com raio de impacto
  acima de **50%**, o plano é **BLOQUEADO**. Alertas para raio largo (> 30%),
  probabilidade acima de 0,50, duração maior que metade da janela e queima
  acima de 80% do orçamento.
- **Simulação determinística** minuto a minuto (gerador congruencial próprio,
  seed do plano — sem relógio, sem rede): série temporal de latência e taxa
  de erro, disponibilidade, p95, orçamento de erro, queima (%) e taxa de
  queima, pior minuto e **veredito da hipótese**:
  `CONFIRMADA`, `REFUTADA` ou `BLOQUEADO`.
- **Interface web** em forma de parque de demolição: prédios-alvo das
  réplicas, guindaste com bola balançando, cordões de isolamento e um
  formulário para editar o plano e detonar a simulação pela API local.

## Exemplo real (demo, seed 730)

O plano de demonstração ([`exemplo/plano.txt`](exemplo/plano.txt)) ataca a
`api-pedidos` (3 réplicas) com latência injetada, erros e a queda de uma
réplica, numa janela de 60 min a 600 req/min e SLO de 99,50%:

```console
$ ./bin/ara730 demo
ARA 730 · Chaos Testing — demolição de demonstração
Alvo: api-pedidos (3 réplicas atrás do balanceador)
Hipótese: com uma réplica fora e latência injetada, o p95 fica abaixo de 400 ms e a disponibilidade acima do SLO
Janela: 60 min · 600 req/min · seed 730 · SLO 99,50%
Falhas planejadas:
  1. latencia — prob 0,30, 10 min a partir do min 5, raio 20,0%, intensidade 250,0
  2. erro — prob 0,20, 8 min a partir do min 20, raio 25,0%, intensidade 25,0
  3. queda — prob 0,40, 5 min a partir do min 35, raio 33,0%, intensidade 12,0
Rollback: desligar a flag chaos-api-pedidos, drenar a réplica afetada e confirmar p95 de volta ao normal em 5 min
alerta: falha 3 (queda): raio de 33,0% é largo; considere começar menor
alerta: queima de 91,0% do orçamento de erro da janela: sobra pouca margem
Simulação local (modelo determinístico; nada foi quebrado de verdade):
  requisições: 36000 · erros projetados: 163,7
  disponibilidade: 99,55% (SLO 99,50%)
  latência média: 125,0 ms · p95: 224,5 ms (limiar 400,0 ms)
  taxa de erro: 0,45% (limiar 2,00%)
  orçamento de erro: 180,0 erros · queima: 91,0% · taxa de queima: 0,91x
  pior minuto: min 38 — erro 1,77%, p95 220,1 ms, 1 falha(s) ativa(s)
Veredito da hipótese: CONFIRMADA
```

A hipótese se confirma, mas por pouco: **91,0% do orçamento de erro** da
janela queimaria no experimento. É exatamente esse tipo de susto que o
parque existe para dar antes da demolição de verdade.

E um plano irresponsável ([`exemplo/plano-bloqueado.txt`](exemplo/plano-bloqueado.txt),
sem rollback e raio de 70%) é barrado no cordão:

```console
$ ./bin/ara730 plano exemplo/plano-bloqueado.txt
...
BLOQUEIO: sem rollback definido: defina como desfazer antes de quebrar
BLOQUEIO: falha 1 (erro): raio de impacto 70,0% acima do teto de 50%
Travas: BLOQUEADO — corrija os bloqueios antes de qualquer experimento.
$ echo $?
3
```

![Print do parque de demolição](assets/print.png)

![Gráfico da série temporal da simulação](assets/grafico.svg)

O gráfico acima é gerado pelo próprio código (`./bin/ara730 grafico`),
determinístico byte a byte: p95 em linha, taxa de erro em barras e as
janelas de falha sombreadas.

## Como rodar (CLI)

Requer Rust (cargo). Nenhuma dependência é baixada.

```bash
./bin/ara730 demo                          # plano de demonstração
./bin/ara730 plano exemplo/plano.txt       # valida + travas de segurança
./bin/ara730 simular exemplo/plano.txt     # simula o seu plano
./bin/ara730 simular meu-plano.txt --seed 42
./bin/ara730 grafico assets/grafico.svg    # SVG da série da demo
./bin/ara730 serve                         # http://127.0.0.1:7300/
./bin/ara730 --version
./bin/ara730 --help
```

Saída de `simular`/`plano` com plano bloqueado: código **3** (a projeção é
mostrada, mas rotulada como modelo). Plano inválido ou arquivo ilegível: **2**.

### Formato do plano

```text
alvo = api-pedidos (3 réplicas atrás do balanceador)
hipotese = com uma réplica fora, o p95 fica abaixo de 400 ms
slo_disponibilidade = 99.5
janela_min = 60
requisicoes_por_min = 600
latencia_base_ms = 120
limiar_p95_ms = 400
limiar_erro_pct = 2.0
seed = 730
rollback = desligar a flag chaos-api-pedidos e drenar a réplica afetada
falha = latencia; probabilidade=0.30; duracao_min=10; inicio_min=5; raio_pct=20; intensidade=250
falha = queda; probabilidade=0.40; duracao_min=5; inicio_min=35; raio_pct=33; intensidade=12
```

- `intensidade`: ms extras para `latencia`/`cpu`/`perda`; % de erro entre os
  atingidos para `erro`/`queda`.
- O impacto de cada falha é escalado por `probabilidade × raio_pct`.
- Linha de base do modelo: latência oscila ±8% em torno da base e o erro de
  fundo fica entre 0,10% e 0,20% (sorteio determinístico pela seed).

## Interface web

```bash
./bin/ara730 serve        # ou: make serve
```

Abra <http://127.0.0.1:7300/>: o parque mostra o quadro da obra da demo
(disponibilidade, p95, queima, veredito, série de erro por minuto) e um
formulário com o plano editável — o botão **DETONAR (simular)** chama a API
local e mostra veredito, bloqueios e alertas. Só localhost, sem CDN, sem
fontes externas.

## API JSON

| Rota | Descrição |
| --- | --- |
| `GET /api/health` | `{"status":"ok","agente":"ara730",...}` |
| `GET /api/demo` | resultado completo da demo, com a série minuto a minuto |
| `GET /api/plano` | texto do plano de demonstração |
| `POST /api/simular` | corpo `{"plano":"..."}` ou o plano em texto puro; devolve o mesmo JSON da demo (400 com `{"erro":...}` se o plano for inválido) |

Campos do resultado: `alvo`, `hipotese`, `slo_pct`, `janela_min`, `seed`,
`rollback`, `falhas[]`, `total_requisicoes`, `total_erros`,
`disponibilidade_pct`, `latencia_media_ms`, `p95_ms`, `erro_pct`,
`orcamento_erros`, `queima_pct`, `taxa_queima`, `bloqueado`, `bloqueios[]`,
`alertas[]`, `veredito` e `serie[]` (`minuto`, `latencia_ms`, `p95_ms`,
`erro_pct`, `erros`, `falhas_ativas`).

## Testes

```bash
cargo test        # ou: make test
make check        # testes + grafico + diff byte a byte
make assets       # regenera print.png e demo.gif (PIL)
```

12 testes de integração cobrem parser, travas, simulação determinística,
vereditos, gráfico, CLI (`demo`, `--version`, `simular`, plano bloqueado) e
servidor (`/api/health`, `/api/demo`, `POST /api/simular`, página).

## Privacidade

100% local e privado: o servidor escuta só em `127.0.0.1:7300`, não há rede
externa, contas, telemetria nem crates de terceiros. Seus planos ficam nos
seus arquivos; a simulação não toca em nenhum serviço real.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
