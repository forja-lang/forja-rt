# forja-rt

Stub de ejecución autónomo de **Forja (fa)**.

[![CI](https://github.com/forja-lang/forja-rt/actions/workflows/ci.yml/badge.svg)](https://github.com/forja-lang/forja-rt/actions/workflows/ci.yml)

## Qué es

`forja-rt` es el binario mínimo que se distribuye junto al compilador `forja`.
No interpreta archivos `.fa` por sí solo: su responsabilidad es llamar a
`forja::selfrun::try_selfrun()`, que ejecuta el bytecode **incrustado** en el
propio ejecutable por el empaquetador de Forja.

```text
forja-rt (binario) → forja::selfrun::try_selfrun() → bytecode embebido (FBC)
                   ↘ sin payload: mensaje de error y exit(1)
```

Se usa para generar ejecutables autocontenidos: el usuario final no necesita
Rust ni el compilador instalado.

### Feature `gui`

`forja-rt` tiene la feature opcional `gui` (`--features gui`): en vez de usar
solo el stub, ejecuta el payload FBC embebido con `forja-gui-rt` para apps que
usan `std/ui` (ventana nativa/Android/hot reload). El binario `forja-rt-gui`
del crate `forja-gui-rt` es el runtime general de UI; `forja ejecutar` lo
selecciona automáticamente si el fuente importa `std/ui` y `forja compilar`
puede empaquetar un stub que delega en él.

## Compilar

```bash
cargo build -p forja-rt --release --locked
cargo build -p forja-rt --release --features gui --locked   # con runtime de UI
```

El binario resultante es `target/release/forja-rt`; el workflow de release del
repo padre lo publica como `forja-rt` junto a `forja.exe` y `forja-rt-gui`.

## Tests

El crate es un binario mínimo sin lógica propia (todo vive en
`forja::selfrun` y, con `gui`, en `forja-gui-rt`); no tiene tests unitarios
propios. El CI compila el crate dentro del workspace Forja
(`cargo test -p forja-rt --locked`), lo que verifica que la integración con
`forja::selfrun` sigue compilando.

```bash
cargo test -p forja-rt --locked
cargo test -p forja-rt --features gui --locked
```

## Estado

Versión `0.14.2`; es un artefacto de distribución del repo
[forja-lang/forja](https://github.com/forja-lang/forja).

## Licencia

GPL-3.0-or-later. Ver `LICENSE.md` en [forja-lang/forja](https://github.com/forja-lang/forja).
