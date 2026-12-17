[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demostración de ARA 1017](assets/demo.gif)

# <img src="assets/logo.svg" width="44" alt="Logotipo de ARA 1017"> ARA 1017 — Atlas de Clima Urbano

**Mira qué distritos hierven, cuáles respiran y cuáles se inundan — en un solo mapa térmico.**

ARA 1017 mapea el microclima de los distritos de una ciudad: intensidad de
la isla de calor urbana, cobertura verde, riesgo de inundación, población y
albedo de las superficies. Incluye una ciudad ficticia de demostración de
ocho distritos, un mapa térmico clicable en el navegador, consultas con
filtro/ordenación y estadísticas agregadas, una CLI y una pequeña API JSON.
Todo funciona local y privado en tu máquina — Rust con cero crates
externas, sin nube, sin telemetría.

La interfaz es totalmente trilingüe: **inglés por defecto**, con portugués y
español a un clic (selector EN/PT/ES, preferencia guardada en el navegador).

## Qué hace

- **Mapa térmico de distritos** — panel oscuro de cristal con mosaicos de
  calor en magenta→naranja; haz clic en un distrito para abrir su ficha de
  microclima (isla de calor, cobertura verde, riesgo de inundación con
  banda bajo/moderado/alto, población, albedo).
- **Consultas** — filtra por `min_heat`, `max_green` y `min_flood`, ordena
  por `heat`, `green`, `flood`, `population`, `albedo` o `name`
  (`descending`, `limit`), desde los controles de la página o un archivo JSON.
- **Estadísticas agregadas** — número de distritos, isla de calor media,
  cobertura verde media, población total, distrito más caliente/más
  verde/de mayor riesgo de inundación y exposición al calor ponderada por
  la población.
- **Demostración offline determinística** — datos ficticios fijos, fecha de
  referencia 2026-12-17, la misma salida en cada ejecución.

## Ejemplo real (demostración)

```console
$ ./bin/ara1017 demo --lang es
ARA 1017 — Atlas de Clima Urbano (ciudad ficticia de demostración)
fecha de referencia: 2026-12-17

distrito                 isla de calor   verde riesgo de inundación   población  albedo
Polo Industrial                 7.4°C      5%             29        9800    0.15
Centro Velho                    6.8°C      8%             42       48200    0.18
Estação Norte                   6.1°C     10%             51       39800    0.19
Porto Seco                      5.9°C     12%             35       31500    0.22
Morro do Vidro                  4.7°C     19%             18       22100    0.24
Várzea Baixa                    3.4°C     28%             88       27400    0.26
Jardim Córrego                  2.3°C     47%             67       15600    0.29
Parque das Figueiras            1.6°C     64%             22       18900    0.31

8 distritos · isla de calor media · 4.77°C · más caliente: Polo Industrial
```

La tabla de demostración también habla inglés y portugués:
`./bin/ara1017 demo` (inglés, por defecto) o `./bin/ara1017 demo --lang pt`.

Un archivo de consulta (`exemplo/consulta.json`):

```json
{"min_heat": 5.0, "max_green": 15, "sort_by": "heat", "descending": true}
```

```console
$ ./bin/ara1017 map exemplo/consulta.json
{"agent":"ara1017","reference_date":"2026-12-17","fictional_data":true,"query":{"min_heat":5,"max_green":15,"min_flood":null,"sort_by":"heat","descending":true,"limit":null},"districts":[{"name":"Polo Industrial","heat_island_c":7.4,"green_cover_pct":5,"flood_risk":29,"flood_band":"low","population":9800,"albedo":0.15}, …],"stats":{"count":4,"avg_heat_c":6.55,"avg_green_pct":8.75,"total_population":129300,"hottest":"Polo Industrial", …}}
```

![Interfaz del mapa térmico](assets/print.png)

![Isla de calor por distrito](assets/grafico.svg)

## Cómo ejecutar

Requiere la toolchain de Rust (`cargo`). No se descarga ninguna crate externa.

```console
./bin/ara1017 demo                 # tabla de demostración offline (inglés)
./bin/ara1017 demo --lang es       # …o español / portugués (--lang pt)
./bin/ara1017 map exemplo/consulta.json
./bin/ara1017 grafico              # regenera assets/grafico.svg
./bin/ara1017 serve                # interfaz web en http://127.0.0.1:10170
./bin/ara1017 --version
```

O con Make: `make build`, `make test`, `make demo`, `make grafico`,
`make serve`, `make assets`, `make check`, `make clean`.

## API (solo 127.0.0.1:10170)

| Ruta | Descripción |
|---|---|
| `GET /` | Página trilingüe del mapa térmico (EN por defecto / PT / ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1017","porta":10170}` |
| `GET /api/demo` | Todos los distritos, del más caliente al más fresco, con estadísticas |
| `POST /api/map` | JSON de consulta (`min_heat`, `max_green`, `min_flood`, `sort_by`, `descending`, `limit`) → distritos + estadísticas; una consulta inválida devuelve `400` con `{"erro": …}` |

## Pruebas

```console
make check   # cargo test + diff del gráfico byte a byte + demostración + consulta de ejemplo
```

18 pruebas (núcleo, gráfico, integración) cubren los datos de los
distritos, filtros, ordenación, estadísticas, la API HTTP en vivo, los tres
diccionarios i18n con claves equivalentes, el selector de
idioma/`localStorage`/inglés por defecto y los tres README enlazados.
Demostración, pruebas y CI son 100% offline.

## Privacidad

Local y privado por diseño: el servidor escucha solo en `127.0.0.1:10170`,
no hay peticiones externas, CDN, telemetría ni cuentas. Las consultas
nunca salen de tu máquina.

## Límites honestos

- **Todos los datos de los distritos son ficticios de demostración** —
  nombres y números inventados para una ciudad que no existe. No describen
  ningún lugar real.
- Es un atlas educativo, **no sustituye a un organismo oficial de
  meteorología o de planificación urbana**, y no hace pronósticos. Para
  decisiones reales, usa fuentes oficiales de clima, medio ambiente y
  planificación.
- El conjunto de datos es fijo en esta versión; aún no hay importación de
  mediciones reales.

## Licencia

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
