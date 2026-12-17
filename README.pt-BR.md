# ARA 1371 — Guia de Línguas Originárias

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1371 logo">

> Uma trilha de rio de histórias, contadas só com permissão.

**Dados fictícios de demo — rotulados, nunca apresentados como povos, línguas ou vocabulário reais.** Respeito primeiro: as comunidades originárias decidem o que é compartilhado, como e por quem. Busque sempre permissão, credite narradores/falantes como eles desejarem e honre o acesso restrito.

## O que faz

Planeja roteiros de histórias sobre línguas originárias a partir de registros que você fornece, mantendo no roteiro público só itens com consentimento concedido e crédito de quem narra.

## Recursos

- Roteiro com consentimento primeiro: consentimento pendente/desconhecido ou falta de crédito fica retido, nunca publicado por padrão
- Encaixa histórias liberadas num orçamento de minutos, agrupadas por tema
- Checklist de créditos e lista de retidos com motivos
- Demo fictícia e rotulada — nenhum vocabulário, povo ou história real é inventado ou apresentado como fato
- Trilingual interface EN (default) / PT / ES with visible selector and saved preference; READMEs in the three languages.
- Local/private by design: `127.0.0.1:13710` only, Rust standard library, zero dependencies.

## Demo (saída real, dados fictícios)

```console
$ ./bin/ara1371 demo
ARA 1371 — Indigenous Languages Guide (fictional demo, 2026-12-17)
1. The River in the Dry Season (fictional example) — Example Community A (fictional) · river · 35 min · credit: Narrator A (fictional)
2. A Trail Between Villages (fictional example) — Example Community A (fictional) · river · 40 min · credit: Narrator C (fictional)
3. Seeds Kept for Planting (fictional example) — Example Community B (fictional) · seasons · 30 min · credit: Narrator B (fictional)
held back: Songs for a Celebration (fictional example) (consent_not_granted)
held back: Names of Winds (fictional example) (missing_credit)
held back: The Long Rain (fictional example) (over_budget)
3 stops · 105 of 120 min · 3 held back · 2 themes · warnings: fictional_data, consent_not_granted, missing_credit, over_budget
```

Interface (dashboard escuro premium, paleta/layout próprios):

![print](assets/print.png)

Gráfico gerado pelo próprio código (comando `grafico`, determinístico byte a byte):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1371 demo                      # offline demo (fictional, labelled)
./bin/ara1371 plan exemplo/roteiro.json   # main command on the example JSON
./bin/ara1371 grafico assets/grafico.svg
./bin/ara1371 serve                     # http://127.0.0.1:13710
./bin/ara1371 --version                 # ara1371 1.0.0
make check                             # tests + chart diff + demo + example
```

Só local — escuta em `127.0.0.1:13710`, sem rede externa, sem CDN, sem telemetria, zero dependências (só biblioteca padrão de Rust).

## API local

- `GET /` — trilingual page (EN default, PT, ES; preference in localStorage)
- `GET /api/health` → `{"ok":true,"agente":"ara1371","porta":13710}`
- `GET /api/demo` — fictional demo result as JSON
- `POST /api/plan` — main command as JSON (same input as `exemplo/roteiro.json`)

## Testes

```bash
make check
```

Os testes cobrem o núcleo, a API/página local e a regra trilíngue (dicionários EN/PT/ES com chaves idênticas, seletor, preferência salva, READMEs linkados).

## Privacidade

Tudo roda na sua máquina. Nada é enviado para lugar nenhum; a única superfície de rede é a página local em `127.0.0.1:13710`.

## Limites honestos

Limites honestos: organizador local para registros e planos fornecidos por você. Não contém vocabulário, histórias ou fatos linguísticos originários reais, não verifica consentimento por você e não substitui a orientação da comunidade, falantes ou linguistas/arquivistas qualificados. Na dúvida, pergunte à comunidade — e aceite o “não”.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
