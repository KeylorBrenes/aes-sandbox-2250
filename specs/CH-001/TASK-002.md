# TASK-002 — mostrar un importe

- **Story/Enabler/Bug/Batch:** CH-001
- **Track:** T1
- **Status:** Ready
- **Assigned agent:** programmer
- **Model level:** standard
- **Data the role sees:** code only
- **Depends on:** TASK-001
- **Risk:** Low

## Goal and expected result
`format_cents` muestra un importe con dos decimales, también si es negativo o menor que un euro.

## Out of scope
Los otros crates, dependencias nuevas y coma flotante.

## Criteria it turns green
AC-02 (última tarea: ejecuta todo CH-001)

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
1. `feat(CH-001): mostrar un importe` con sus pruebas
