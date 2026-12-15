# ARA 615 · Relatórios Programados

![Demonstração do ARA 615 — o carimbo do próximo envio assentando no boletim](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="96" alt="Logo do ARA 615: boletim telegráfico com carimbo de horário"></p>

**O boletim telegráfico que chega na hora certa — agendado e impresso na sua máquina.**

O ARA 615 faz parte da família **6xx Automação & Integrações**: ele lê a sua
agenda de relatórios (diários, semanais e mensais, para e-mail ou chat),
calcula as próximas execuções com calendário civil próprio e monta o
boletim-resumo a partir das suas métricas locais em CSV. Tudo local e
privado, em Rust só com a biblioteca padrão (nenhuma crate externa):
nenhum dado sai da máquina e a demonstração é 100% offline e determinística
(simulação rotulada, sem envio real).

![Interface do ARA 615: folha de boletim telegráfico com furos laterais e carimbo](assets/print.png)

## O que ele faz

- **Agenda de verdade**: frequências diária, semanal (dia da semana) e
  mensal (dia 1–28), com próxima execução estritamente depois da
  referência — virando semana, mês e ano corretamente (o fechamento mensal
  da demo cai em 01/01/2027).
- **Boletim telegráfico**: soma, média, mínimo, máximo e variação percentual
  de cada métrica do CSV, seguidos da agenda de próximos envios, no formato
  que iria para o e-mail/chat.
- **Destinos mascarados**: `e••••@vendas.example`, `#estoque-••••3456` e
  tokens `••••9876` em toda saída, UI e log.
- **Envio só com a sua URL**: o comando `enviar` só acessa a rede se você
  indicar `--url http://...` do seu serviço (a stdlib do Rust não traz TLS,
  então use um webhook local ou um túnel seu) e, opcionalmente,
  `--token-env` com o nome da variável de ambiente do token. Sem URL, nada
  é enviado. Demo, testes e CI nunca acessam a rede.

## Exemplo conferido (demo)

Com os arquivos de [`exemplo/`](exemplo/) e referência em 15/12/2026 às
06:00 (terça-feira), `./bin/ara615 demo` imprime exatamente:

```text
ARA 615 · Relatórios Programados — referência 2026-12-15 06:00 (terça) · simulação local, sem envio real
relatórios: 5 (4 ativos)
  2026-12-15 07:30 (terça) resumo-vendas [diária às 07:30] → e••••@vendas.example (email)
  2026-12-15 18:45 (terça) alertas-operacao [diária às 18:45] → #operacao-••••7654 (chat)
  2026-12-21 08:00 (segunda) estoque-semanal [semanal (segunda) às 08:00] → #estoque-••••3456 (chat)
  2027-01-01 09:00 (sexta) fechamento-mensal [mensal (dia 1) às 09:00] → f••••@empresa.example (email)
  métrica erros: soma 25 · média 3,57 · variação -60.0%
  métrica pedidos: soma 342 · média 48,86 · variação +42.9%
  métrica vendas: soma 9920 · média 1417,14 · variação +45.8%
```

E `./bin/ara615 boletim` expede o boletim completo: vendas somando 9920 em
7 dias (média 1417,14, de 1100 a 1750), pedidos 342, erros 25 — com a
agenda dos próximos envios e o aviso de que nenhum envio real foi feito.

![Gráfico gerado pelo próprio agente](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — sem crates externas, nada é baixado.

```bash
./bin/ara615 demo                                  # demonstração offline determinística
./bin/ara615 agenda --quantidade 3                 # próximas 3 execuções de cada ativo
./bin/ara615 agenda --referencia "2026-12-15 06:00"
./bin/ara615 boletim                               # boletim telegráfico completo
./bin/ara615 grafico                               # regenera assets/grafico.svg
./bin/ara615 serve                                 # interface web em http://127.0.0.1:6150
./bin/ara615 enviar --url http://127.0.0.1:9000/boletim --token-env MEU_TOKEN
./bin/ara615 --help
```

### Formato da agenda

`relatorios.conf`, uma linha por relatório, campos separados por `|`:

```text
# nome|frequencia|hora|dia|canal|destino|fonte|ativo
resumo-vendas|diaria|07:30|-|email|equipe@vendas.example|metricas.csv|sim
estoque-semanal|semanal|08:00|segunda|chat|#estoque-123456|metricas.csv|sim
fechamento-mensal|mensal|09:00|1|email|financeiro@empresa.example|metricas.csv|sim
```

`metricas.csv` — `data,metrica,valor`, uma linha por ponto da série.

## Interface web

`./bin/ara615 serve` sobe **somente em `127.0.0.1:6150`** a folha do
boletim telegráfico: furos de formulário contínuo nas laterais, linhas
pautadas, tabela de expedição, o boletim do período e o carimbo redondo
com o horário do próximo envio. Cole sua agenda no formulário, ajuste a
referência e aperte “Carimbar agenda” para recalcular — tudo localmente.

### API JSON local

| Rota | Descrição |
|---|---|
| `GET /` | folha do boletim |
| `GET /api/health` | `{"status":"ok","agente":"ara615","porta":6150}` |
| `GET /api/demo` | agenda + métricas + boletim dos dados de `exemplo/` |
| `POST /api/agenda` | corpo `{"relatorios": "...", "referencia": "2026-12-15 06:00"}` |

## Testes

```bash
cargo test     # 7 testes de integração, 100% offline
make check     # testes + gráfico byte a byte
```

Os testes cobrem o calendário civil (bissexto, dia da semana), a agenda da
demo, próximas execuções, métricas e boletim, máscaras, validações,
gráfico determinístico e o servidor (health via socket local).

## Privacidade

Local e privado por construção: sem nuvem, sem CDN, sem telemetria, sem
crates externas. O servidor escuta só em `127.0.0.1`. A única saída de rede
possível é o `enviar` com a URL que **você** indicar — e mesmo aí os
destinos vão mascarados no boletim e o token nunca aparece na saída.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
