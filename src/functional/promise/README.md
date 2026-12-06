# Promise

Promise — объект-результат отложенной операции с цепочками `then`/`catch`.

## Проблема
Нужно единообразно обрабатывать успех, ошибку и цепочки шагов.

## Решение
Состояние хранится в `enum`, а `then`/`catch` композируют обработку.

## Запуск
```bash
cargo test -p rust-patterns promise::tests::demo_runs -- --nocapture
```
