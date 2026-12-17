[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1017 demo](assets/demo.gif)

# <img src="assets/logo.svg" width="44" alt="ARA 1017 logo"> ARA 1017 — Urban Climate Atlas

**See which districts bake, which breathe, and which flood — on one thermal map.**

ARA 1017 maps the microclimate of a city's districts: urban heat-island
intensity, green cover, flood risk, population and surface albedo. It ships
with a fictional demonstration city of eight districts, a clickable thermal
map in the browser, filter/sort queries with aggregate statistics, a CLI and
a small JSON API. Everything runs locally and privately on your machine —
Rust with zero external crates, no cloud, no telemetry.

The interface is fully trilingual: **English by default**, with Portuguese
and Spanish one click away (EN/PT/ES selector, preference saved in the
browser).

## What it does

- **Thermal map of districts** — dark glass dashboard with magenta→orange
  heat tiles; click a district to open its microclimate card (heat island,
  green cover, flood risk with low/moderate/high band, population, albedo).
- **Queries** — filter by `min_heat`, `max_green` and `min_flood`, sort by
  `heat`, `green`, `flood`, `population`, `albedo` or `name`
  (`descending`, `limit`), from the page sliders or a JSON file.
- **Aggregate statistics** — district count, average heat island, average
  green cover, total population, hottest/greenest/highest-flood-risk
  district and population-weighted heat exposure.
- **Deterministic offline demo** — fixed fictional data, reference date
  2026-12-17, same output every run.

## Real example (demo)

```console
$ ./bin/ara1017 demo
ARA 1017 — Urban Climate Atlas (fictional demonstration city)
reference date: 2026-12-17

district                  heat island   green     flood risk  population  albedo
Polo Industrial                 7.4°C      5%             29        9800    0.15
Centro Velho                    6.8°C      8%             42       48200    0.18
Estação Norte                   6.1°C     10%             51       39800    0.19
Porto Seco                      5.9°C     12%             35       31500    0.22
Morro do Vidro                  4.7°C     19%             18       22100    0.24
Várzea Baixa                    3.4°C     28%             88       27400    0.26
Jardim Córrego                  2.3°C     47%             67       15600    0.29
Parque das Figueiras            1.6°C     64%             22       18900    0.31

8 districts · average heat island · 4.77°C · hottest: Polo Industrial
```

The demo table also speaks Portuguese and Spanish: `./bin/ara1017 demo --lang pt`
or `--lang es`.

A query file (`exemplo/consulta.json`):

```json
{"min_heat": 5.0, "max_green": 15, "sort_by": "heat", "descending": true}
```

```console
$ ./bin/ara1017 map exemplo/consulta.json
{"agent":"ara1017","reference_date":"2026-12-17","fictional_data":true,"query":{"min_heat":5,"max_green":15,"min_flood":null,"sort_by":"heat","descending":true,"limit":null},"districts":[{"name":"Polo Industrial","heat_island_c":7.4,"green_cover_pct":5,"flood_risk":29,"flood_band":"low","population":9800,"albedo":0.15}, …],"stats":{"count":4,"avg_heat_c":6.55,"avg_green_pct":8.75,"total_population":129300,"hottest":"Polo Industrial", …}}
```

![Thermal map interface](assets/print.png)

![Heat island by district](assets/grafico.svg)

## How to run

Requires a Rust toolchain (`cargo`). No external crates are downloaded.

```console
./bin/ara1017 demo                 # offline demo table (English)
./bin/ara1017 demo --lang pt       # …or Portuguese / Spanish (--lang es)
./bin/ara1017 map exemplo/consulta.json
./bin/ara1017 grafico              # regenerates assets/grafico.svg
./bin/ara1017 serve                # web interface on http://127.0.0.1:10170
./bin/ara1017 --version
```

Or with Make: `make build`, `make test`, `make demo`, `make grafico`,
`make serve`, `make assets`, `make check`, `make clean`.

## API (127.0.0.1:10170 only)

| Route | Description |
|---|---|
| `GET /` | Trilingual thermal-map page (EN default / PT / ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1017","porta":10170}` |
| `GET /api/demo` | All districts, hottest first, with statistics |
| `POST /api/map` | Query JSON (`min_heat`, `max_green`, `min_flood`, `sort_by`, `descending`, `limit`) → districts + statistics; invalid queries return `400` with `{"erro": …}` |

## Tests

```console
make check   # cargo test + chart byte-for-byte diff + demo + example query
```

18 tests (core, chart, integration) cover the district data, filters,
sorting, statistics, the live HTTP API, the three i18n dictionaries with
equivalent keys, the language selector/`localStorage`/English default, and
the three cross-linked READMEs. Demo, tests and CI are 100% offline.

## Privacy

Local and private by design: the server binds only to `127.0.0.1:10170`,
there are no external requests, no CDN, no telemetry and no accounts.
Queries never leave your machine.

## Honest limits

- **All district data is fictional demonstration data** — invented names and
  numbers for a city that does not exist. It describes no real place.
- This is an educational atlas, **not a substitute for an official
  meteorology or urban-planning body**, and it makes no forecast. For real
  decisions, use official weather, environment and planning sources.
- The dataset is fixed in this version; there is no import of real
  measurements yet.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
