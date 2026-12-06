# Throttling

Throttling — ограничение частоты действий в скользящем окне.

## Проблема
Слишком частые вызовы перегружают систему.

## Решение
Пропускаем не больше N событий за заданный интервал.

## Запуск
```bash
cargo test -p rust-patterns throttling::tests::demo_runs -- --nocapture
```
