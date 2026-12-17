[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demonstração do ARA 1017](assets/demo.gif)

# <img src="assets/logo.svg" width="44" alt="Logo do ARA 1017"> ARA 1017 — Atlas de Clima Urbano

**Veja quais distritos fervem, quais respiram e quais alagam — num único mapa térmico.**

O ARA 1017 mapeia o microclima dos distritos de uma cidade: intensidade da
ilha de calor urbana, cobertura verde, risco de enchente, população e albedo
das superfícies. Vem com uma cidade fictícia de demonstração de oito
distritos, um mapa térmico clicável no navegador, consultas com
filtro/ordenação e estatísticas agregadas, uma CLI e uma pequena API JSON.
Tudo roda local e privado na sua máquina — Rust com zero crates externas,
sem nuvem, sem telemetria.

A interface é totalmente trilíngue: **inglês por padrão**, com português e
espanhol a um clique (seletor EN/PT/ES, preferência salva no navegador).

## O que faz

- **Mapa térmico de distritos** — dashboard escuro de vidro com azulejos de
  calor em magenta→laranja; clique num distrito para abrir a ficha de
  microclima dele (ilha de calor, cobertura verde, risco de enchente com
  faixa baixo/moderado/alto, população, albedo).
- **Consultas** — filtre por `min_heat`, `max_green` e `min_flood`, ordene
  por `heat`, `green`, `flood`, `population`, `albedo` ou `name`
  (`descending`, `limit`), pelos controles da página ou por um arquivo JSON.
- **Estatísticas agregadas** — número de distritos, ilha de calor média,
  cobertura verde média, população total, distrito mais quente/mais
  verde/de maior risco de enchente e exposição ao calor ponderada pela
  população.
- **Demo offline determinística** — dados fictícios fixos, data de
  referência 2026-12-17, mesma saída a cada execução.

## Exemplo real (demo)

```console
$ ./bin/ara1017 demo --lang pt
ARA 1017 — Atlas de Clima Urbano (cidade fictícia de demonstração)
data de referência: 2026-12-17

distrito                 ilha de calor   verde risco de enchente   população  albedo
Polo Industrial                 7.4°C      5%             29        9800    0.15
Centro Velho                    6.8°C      8%             42       48200    0.18
Estação Norte                   6.1°C     10%             51       39800    0.19
Porto Seco                      5.9°C     12%             35       31500    0.22
Morro do Vidro                  4.7°C     19%             18       22100    0.24
Várzea Baixa                    3.4°C     28%             88       27400    0.26
Jardim Córrego                  2.3°C     47%             67       15600    0.29
Parque das Figueiras            1.6°C     64%             22       18900    0.31

8 distritos · ilha de calor média · 4.77°C · mais quente: Polo Industrial
```

A tabela da demo também fala inglês e espanhol: `./bin/ara1017 demo`
(inglês, padrão) ou `./bin/ara1017 demo --lang es`.

Um arquivo de consulta (`exemplo/consulta.json`):

```json
{"min_heat": 5.0, "max_green": 15, "sort_by": "heat", "descending": true}
```

```console
$ ./bin/ara1017 map exemplo/consulta.json
{"agent":"ara1017","reference_date":"2026-12-17","fictional_data":true,"query":{"min_heat":5,"max_green":15,"min_flood":null,"sort_by":"heat","descending":true,"limit":null},"districts":[{"name":"Polo Industrial","heat_island_c":7.4,"green_cover_pct":5,"flood_risk":29,"flood_band":"low","population":9800,"albedo":0.15}, …],"stats":{"count":4,"avg_heat_c":6.55,"avg_green_pct":8.75,"total_population":129300,"hottest":"Polo Industrial", …}}
```

![Interface do mapa térmico](assets/print.png)

![Ilha de calor por distrito](assets/grafico.svg)

## Como rodar

Requer a toolchain do Rust (`cargo`). Nenhuma crate externa é baixada.

```console
./bin/ara1017 demo                 # tabela da demo offline (inglês)
./bin/ara1017 demo --lang pt       # …ou português / espanhol (--lang es)
./bin/ara1017 map exemplo/consulta.json
./bin/ara1017 grafico              # regenera assets/grafico.svg
./bin/ara1017 serve                # interface web em http://127.0.0.1:10170
./bin/ara1017 --version
```

Ou com Make: `make build`, `make test`, `make demo`, `make grafico`,
`make serve`, `make assets`, `make check`, `make clean`.

## API (só 127.0.0.1:10170)

| Rota | Descrição |
|---|---|
| `GET /` | Página trilíngue do mapa térmico (EN padrão / PT / ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1017","porta":10170}` |
| `GET /api/demo` | Todos os distritos, do mais quente ao mais fresco, com estatísticas |
| `POST /api/map` | JSON de consulta (`min_heat`, `max_green`, `min_flood`, `sort_by`, `descending`, `limit`) → distritos + estatísticas; consulta inválida retorna `400` com `{"erro": …}` |

## Testes

```console
make check   # cargo test + diff do gráfico byte a byte + demo + consulta de exemplo
```

18 testes (núcleo, gráfico, integração) cobrem os dados dos distritos,
filtros, ordenação, estatísticas, a API HTTP ao vivo, os três dicionários
i18n com chaves equivalentes, o seletor de idioma/`localStorage`/inglês
padrão e os três READMEs interligados. Demo, testes e CI são 100% offline.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:10170`, não
há requisições externas, CDN, telemetria nem contas. As consultas nunca
saem da sua máquina.

## Limites honestos

- **Todos os dados dos distritos são fictícios de demonstração** — nomes e
  números inventados para uma cidade que não existe. Não descrevem nenhum
  lugar real.
- É um atlas educativo, **não substitui órgão oficial de meteorologia ou de
  planejamento urbano**, e não faz previsão. Para decisões reais, use fontes
  oficiais de clima, meio ambiente e planejamento.
- O conjunto de dados é fixo nesta versão; ainda não há importação de
  medições reais.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
