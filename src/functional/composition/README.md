# Composition

Composition — прием объединения функций в конвейер преобразований.

## Проблема
Цепочки преобразований обрастают временными переменными и дублированием.

## Решение
Комбинируем функции (`compose`/`pipe`) в одну переиспользуемую функцию.

## Запуск
```bash
cargo test -p rust-patterns composition::tests::demo_runs -- --nocapture
```
