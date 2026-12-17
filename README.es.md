# ARA 1371 — Guía de Lenguas Originarias

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1371 logo">

> Un sendero fluvial de historias, contadas solo con permiso.

**Datos ficticios de demo — etiquetados, nunca presentados como pueblos, lenguas o vocabulario reales.** Respeto primero: las comunidades originarias deciden qué se comparte, cómo y por quién. Busca siempre permiso, acredita a narradores/hablantes como deseen y honra el acceso restringido.

## Qué hace

Planifica rutas de historias sobre lenguas originarias a partir de registros que aportas, manteniendo en la ruta pública solo elementos con consentimiento concedido y crédito de quien narra.

## Funciones

- Ruta con consentimiento primero: consentimiento pendiente/desconocido o falta de crédito queda retenido, nunca publicado por defecto
- Ajusta historias autorizadas a un presupuesto de minutos, agrupadas por tema
- Lista de créditos y de retenidos con motivos
- Demo ficticia y etiquetada — ningún vocabulario, pueblo o historia real se inventa ni se presenta como hecho
- Trilingual interface EN (default) / PT / ES with visible selector and saved preference; READMEs in the three languages.
- Local/private by design: `127.0.0.1:13710` only, Rust standard library, zero dependencies.

## Demo (salida real, datos ficticios)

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

Interfaz (panel oscuro premium, paleta/diseño propios):

![print](assets/print.png)

Gráfico generado por el propio código (comando `grafico`, determinista byte a byte):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1371 demo                      # offline demo (fictional, labelled)
./bin/ara1371 plan exemplo/roteiro.json   # main command on the example JSON
./bin/ara1371 grafico assets/grafico.svg
./bin/ara1371 serve                     # http://127.0.0.1:13710
./bin/ara1371 --version                 # ara1371 1.0.0
make check                             # tests + chart diff + demo + example
```

Solo local — escucha en `127.0.0.1:13710`, sin red externa, sin CDN, sin telemetría, cero dependencias (solo biblioteca estándar de Rust).

## API local

- `GET /` — trilingual page (EN default, PT, ES; preference in localStorage)
- `GET /api/health` → `{"ok":true,"agente":"ara1371","porta":13710}`
- `GET /api/demo` — fictional demo result as JSON
- `POST /api/plan` — main command as JSON (same input as `exemplo/roteiro.json`)

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo, la API/página local y la regla trilingüe (diccionarios EN/PT/ES con claves idénticas, selector, preferencia guardada, READMEs enlazados).

## Privacidad

Todo se ejecuta en tu máquina. Nada se envía a ningún sitio; la única superficie de red es la página local en `127.0.0.1:13710`.

## Límites honestos

Límites honestos: organizador local para registros y planes que aportas. No contiene vocabulario, historias ni hechos lingüísticos originarios reales, no verifica el consentimiento por ti y no sustituye la guía de la comunidad, a los hablantes ni a lingüistas/archivistas calificados. Ante la duda, pregunta a la comunidad — y acepta el «no».

## Licencia

MIT — ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
