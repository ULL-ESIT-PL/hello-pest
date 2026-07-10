# Debilidades y errores en `hello-pest` para el commit 9b8d76d

Revisión de [`src/main.rs`](../main.rs) y [`src/grammar.pest`](../grammar.pest).
Todos los casos siguientes se han comprobado ejecutando el binario, no son solo lectura de código.

## Bugs confirmados

### 1. Falta `EOI` en la gramática — entrada basura se acepta silenciosamente

`grammar.pest:10`
```pest
expr = { term ~ ((op_add | op_mul) ~ term)* }
```

```
$ cargo run -- "3 + 4 garbage"
Resultado calculado: 7   ← debería ser error de sintaxis
```

`pest::Parser::parse` no exige consumir toda la entrada salvo que la regla
termine en `EOI`. Cualquier cosa después de una expresión válida se ignora
en vez de producir un error.

**Fix propuesto:**
```pest
expr = { term ~ ((op_add | op_mul) ~ term)* }
programa = { SOI ~ expr ~ EOI }
```
y en `main.rs` parsear `Rule::programa` en vez de `Rule::expr`.

### 2. División por cero → panic

`main.rs:36`
```
$ cargo run -- "5 / 0"
thread 'main' panicked at 'attempt to divide by zero'
```

`i32 / 0` provoca un panic que tumba el programa entero en vez de dar un
error controlado al usuario. Habría que comprobar `der == 0` antes de
dividir y devolver un `Result`/mensaje de error en vez de dejar que
Rust haga panic.

### 3. Overflow aritmético → panic (y wraparound silencioso en release)

`main.rs:33-36`
```
$ cargo run -- "2000000000 * 3"
thread 'main' panicked at 'attempt to multiply with overflow'
```

En modo debug hace panic; compilado en `--release` haría wraparound
silencioso (resultado numéricamente incorrecto sin avisar). Se recomienda
usar `checked_add` / `checked_mul` / `checked_sub` / `checked_div` y
propagar el error, o cambiar la representación interna a `i64`.

### 4. `unwrap()` en el parseo de números → panic con números grandes

`main.rs:27`
```rust
Rule::num => primario.as_str().parse::<i32>().unwrap(),
```

```
$ cargo run -- "99999999999999999999 + 1"
thread 'main' panicked at Result::unwrap() on an Err value: ParseIntError { kind: PosOverflow }
```

La gramática (`num = @{ ASCII_DIGIT+ }`) acepta dígitos ilimitados, pero
`i32::parse` no. El `.unwrap()` convierte un caso perfectamente
predecible (número demasiado grande) en un crash en vez de un mensaje de
error legible.

### 5. No hay soporte de menos unario

```
$ cargo run -- "-5 + 3"
Error de sintaxis: expected num
```

Puede ser intencional (alcance del ejercicio), pero es una limitación a
documentar: no se pueden escribir literales negativos directamente, solo
resultado de restas.

## Otras observaciones (menores / de diseño)

- **Regla `expr` "plana" + Pratt parser**: el enfoque es correcto — `term`
  es una regla silenciosa (`_{...}`) por lo que sus hijos (`num` o `expr`
  anidado entre paréntesis) aparecen directamente como primarios del
  `PrattParser`. Es el patrón idiomático de pest + pratt, no hay fallo
  aquí.
- **Sin tests**: no hay ningún `#[test]` ni carpeta `tests/`. Con un
  parser + evaluador, este es justo el sitio donde más valen los tests de
  casos límite (paréntesis anidados, precedencia, errores de sintaxis).
- **`evaluar` usa `unreachable!()` para "operador desconocido"**: correcto
  hoy porque la gramática garantiza que solo puede ser `+ - * /`, pero es
  un acoplamiento implícito entre `grammar.pest` (`op_add`/`op_mul`) y el
  `match` de `map_infix` — si se añade un operador nuevo a la gramática
  sin tocar `evaluar`, el fallo se descubre en tiempo de ejecución
  (panic) en vez de en compilación.
- **`env::args().nth(1)`**: solo toma el primer argumento de la CLI. Si el
  usuario no cita la expresión (`cargo run -- 4 * 2` sin comillas), el
  shell la trocea y solo se usa `"4"`, ignorando el resto sin ningún
  aviso de argumentos extra descartados.

## Resumen de severidad

| # | Problema                                      | Severidad                                |
|---|------------------------------------------------|-------------------------------------------|
| 1 | Falta `EOI`, acepta basura al final             | Alta — corrompe resultados silenciosamente |
| 2 | División por cero → panic                       | Alta — crash del programa                  |
| 3 | Overflow → panic / wrap silencioso              | Media-alta                                 |
| 4 | `unwrap()` en parse de número grande            | Media                                      |
| 5 | Sin menos unario                                | Baja (posible alcance intencional)         |
