# cortex9-log-squash

Comprime un log de CI de miles de líneas en **unas 20 líneas que se pueden leer**: el error real arriba, las repeticiones contadas y, si le pasás una corrida verde, marcado lo que es **nuevo**.

```bash
cargo install --git https://github.com/federiconbaez/cortex9-log-squash
log-squash --gh-run 1234567890            # pasos fallidos de un run de GitHub Actions (usa gh)
gh run view 1234567890 --log | log-squash -
```

## El problema

Cuando falla un job, el log tiene 5 000 líneas de `Compiling …`, descargas, barras de progreso y `test … ok`. Buscar "error" no sirve, porque también aparece en `Compiling error-chain`, en `test errors::parse … ok` o en `0 errors, 3 warnings`.

## Resultados (`make demo`, 10 logs sintéticos de 2 000–6 000 líneas)

Cada log tiene un error sembrado (cargo, `panicked`, `npm ERR! ERESOLVE`, pytest, `--- FAIL` de Go, docker, jest, maven, tsc, `ECONNREFUSED`) mezclado con señuelos que dicen "error".

| | resultado |
|---|---|
| error sembrado entre las 5 primeras destacadas | **10/10**, con y sin baseline |
| compresión de lectura (líneas del log / líneas mostradas) | **116× a 326×** |
| `--fail-if-new` contra la corrida verde | sale con 2 en 10/10; con el mismo log verde sale con 0 |

Salida real del primer escenario:

```
2784 líneas → 16 plantillas

líneas destacadas:
    1864  error[E0308]: mismatched types [nueva]
    2784  error: Process completed with exit code 1. [nueva]
    1865    --> src/handlers/pay.rs:88:21 [nueva]
    1866  expected `u64`, found `i32` [nueva]
    1867  │ ok   github.com/org/app/cache  2.0s

plantillas más frecuentes:
      481×  test <*> ... ok
      477×  Downloaded <*> <*>
      459×  Compiling <*> <*>
```

## Cómo funciona

1. **Normaliza** cada línea: quita colores ANSI, hipervínculos OSC, el timestamp de GitHub Actions, las barras de progreso con `\r` y los `##[group]`. `##[error]` pasa a `error:` para no perder el nivel.
2. **Agrupa en plantillas** con Drain (He et al., 2017): los tokens con dígitos o hashes pasan a `<*>` y las líneas del mismo largo y primer token se unen si al menos la mitad de las posiciones coincide. `Compiling serde v1.0.1` y `Compiling tokio v1.38.0` quedan en `Compiling <*> <*>`.
3. **Puntúa** cada línea: peso de las palabras de falla (palabra completa: `error_handling` y `error-chain` no cuentan) × rareza de su plantilla (1/√frecuencia) × 4 si la plantilla no existe en la corrida verde. Un `error` repetido 500 veces pesa poco; uno que aparece una vez, mucho.
4. Muestra la mejor línea de cada plantilla, la siguiente como contexto y la tabla de plantillas más frecuentes.

## Uso

```bash
log-squash build.log                              # vista comprimida
log-squash build.log --baseline green.log         # marca [nueva] lo que no estaba en verde
log-squash build.log --baseline green.log --fail-if-new   # para un paso de CI: sale con 2
log-squash build.log --squash | less              # log entero con bloques repetidos colapsados (⋮ ×N)
log-squash build.log --format json | jq '.highlights[0]'
log-squash --gh-run ID --repo owner/repo
```

| opción | por defecto | |
|---|---|---|
| `--top N` | 8 | líneas destacadas |
| `--table N` | 10 | filas de la tabla de plantillas |
| `--threshold X` | 0.5 | similitud mínima para unir una línea a una plantilla |

Códigos de salida: `0` análisis hecho, `1` no se pudo leer la entrada o los argumentos son inválidos, `2` `--fail-if-new` encontró plantillas de falla nuevas.

## Arquitectura (hexagonal)

```
 main.rs ──► app::run ──► domain (puro): normalize · drain · analysis
                │
     puertos: LineSource            Renderer
                │                      │
 adaptadores: archivo/stdin ·       texto · json
              gh run view --log-failed
```

`scripts/check-hexagonal.sh` falla si `src/domain` hace E/S.

## Desarrollo

```bash
make lint   # fmt + clippy -D warnings + chequeo hexagonal
make test   # dominio, aceptación sobre los 10 logs y CLI de punta a punta
make demo   # genera los logs en demo-out/ y muestra la tabla de resultados
```

## Límites

- Las palabras de falla están en inglés; un mensaje de error sin ninguna de ellas solo sube si hay baseline y su plantilla es nueva.
- Los logs se leen enteros en memoria (un log de CI de 50 000 líneas ocupa unos pocos MB).
- Drain agrupa por largo en tokens: una misma frase con un token extra queda en otra plantilla.
- Los logs de la demo son sintéticos; los pesos se pueden ajustar en `FAILURE_WORDS`.
