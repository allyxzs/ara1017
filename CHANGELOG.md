# Changelog

## 1.0.0 — 2026-12-17

- First release of ARA 1017 Urban Climate Atlas: a fictional demonstration
  city of eight districts with heat-island intensity, green cover, flood
  risk, population and albedo; filter/sort queries (`min_heat`, `max_green`,
  `min_flood`, `sort_by`, `descending`, `limit`) with aggregate statistics,
  CLI (`demo`, `map`, `grafico`, `serve`, `--version`, `--lang en|pt|es`)
  and a dark magenta/orange thermal-map web interface on 127.0.0.1:10170.
- Fully trilingual interface (English default, Portuguese, Spanish) with a
  visible EN/PT/ES selector and saved preference; READMEs in the three
  languages.
- Demo, tests and CI are 100% offline; zero external crates; all district
  data is invented demonstration data.
