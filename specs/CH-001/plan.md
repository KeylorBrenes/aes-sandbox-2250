# CH-001 — Plan técnico

Las dos piezas viven en `crates/money/src/lib.rs`. Solo enteros: ni coma flotante ni dependencias nuevas.

| Pieza | Contrato |
|---|---|
| `percent(cents: i64, rate: i64) -> i64` | La misma firma. Cambia el redondeo |
| `format_cents(cents: i64) -> String` | Nueva y pública |
