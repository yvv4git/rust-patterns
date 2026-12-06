# Rate Limit

Rate Limit — ограничение числа операций за временное окно.

## Проблема
Слишком частые запросы перегружают сервис.

## Решение
Считаем запросы в окне времени и отклоняем лишние.

## Запуск
```bash
cargo test -p rust-patterns rate_limit::tests::demo_runs -- --nocapture
```
