# Lazy Initialization

Lazy Initialization откладывает создание значения до первого использования.

## Проблема
Инициализация может быть дорогой и не всегда нужна.

## Решение
Значение вычисляется один раз при первом обращении (`OnceLock`).

## Запуск
```bash
cargo test -p rust-patterns lazy_initialization::tests::demo_runs -- --nocapture
```
