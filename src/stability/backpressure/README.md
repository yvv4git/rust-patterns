# Backpressure

Backpressure — сигнал производителю замедлиться при перегрузке.

## Проблема
Быстрый producer переполняет буфер и память.

## Решение
Ограничиваем очередь и отклоняем/замедляем новые элементы при заполнении.

## Запуск
```bash
cargo test -p rust-patterns backpressure::tests::demo_runs -- --nocapture
```
