# CONTRATO — cortex9-log-squash

## Dolor
Un job de CI que falla deja 5 000–50 000 líneas: descargas, `Compiling …`, barras de progreso, `test … ok`.
El error está en algún lado, rodeado de líneas que también dicen "error" (`Compiling error-chain`, `test errors::parse ... ok`).

## Dominio (puro)
- `normalize(line)`: quita códigos ANSI, prefijo de timestamp de GitHub Actions y marcadores `##[group]`; `##[error]`/`##[warning]` pasan a `error:`/`warning:`.
- `tokenize + mask`: separa por espacios; tokens con dígitos, hex largos o UUID pasan a `<*>`.
- **Drain en streaming** (He et al., 2017) con árbol de profundidad fija: (cantidad de tokens, primer token) → grupos;
  similitud = posiciones iguales / largo (dos `<*>` cuentan como iguales: los tokens variables ya llegan enmascarados); si supera el umbral se une al grupo y las posiciones distintas se vuelven `<*>`;
  si no, nace una plantilla nueva. El modelo ocupa O(plantillas); el análisis además guarda las líneas normalizadas para el contexto y `--squash`.
- **Puntaje de cada línea** = peso de palabras de falla (`error`, `failed`, `panicked`, `exception`, `fatal`, `ERR`, `Traceback`…; palabra completa,
  `error_handling` o `error-chain` no cuentan; mínimo 0,5 si la plantilla es nueva) × rareza de su plantilla (1/√frecuencia) × novedad (×4 si la plantilla no existe en la corrida verde de referencia).
  Sólo compiten líneas con palabras de falla o plantilla nueva y puntaje ≥ 0,25. Las palabras de falla en plantillas frecuentes pesan poco: así `test errors::parse ... ok` repetido no tapa el error real.
- **Vista comprimida**: líneas destacadas (top-K por puntaje, una por plantilla, con la línea siguiente como contexto) + tabla de plantillas con conteo.

## Puertos
- `LineSource`: líneas de entrada (archivo, stdin o `gh run view --log-failed`).
- `Renderer`.

## CLI
`log-squash [ARCHIVO|-] [--baseline VERDE] [--gh-run ID] [--top N] [--table N] [--threshold X] [--squash] [--fail-if-new] [--format text|json]`
Código 0 si pudo leer y analizar, 1 ante error de lectura o argumentos; `--fail-if-new` sale con 2 si aparecen plantillas de falla nuevas respecto del baseline.

## Aceptación
- 10 logs sintéticos de CI (cargo, npm, pytest, jest, docker, go, maven, tsc) de 2 000–6 000 líneas con un error sembrado y señuelos con "error":
  el error sembrado aparece entre las 5 primeras destacadas en 10/10; compresión de lectura ≥ 20× (líneas de entrada / líneas mostradas).
- Tests de dominio de Drain: convergencia de plantillas, enmascarado y conservación (la suma de conteos es igual a las líneas no vacías).
