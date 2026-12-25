# TASK-001 — redondear el porcentaje

- **Story/Enabler/Bug/Batch:** CH-001
- **Track:** T1
- **Status:** Ready
- **Assigned agent:** programmer
- **Model level:** standard
- **Data the role sees:** code only
- **Depends on:** none
- **Risk:** Low

## Goal and expected result
`percent` redondea al céntimo más cercano; la mitad se aleja de cero.

## Out of scope
Los otros crates, dependencias nuevas y coma flotante.

## Criteria it turns green
AC-01

## Design note
Una función pura en `crates/money/src/lib.rs`, con pruebas unitarias en el mismo archivo. Aritmética entera. Sin tipos ni módulos nuevos.

## Exact validation commands
```
cargo test -p money --locked
```

## Budget
- **Production budget:** 20
- **Test budget:** 40

## Commit plan
1. `feat(CH-001): redondear el porcentaje` con sus pruebas
