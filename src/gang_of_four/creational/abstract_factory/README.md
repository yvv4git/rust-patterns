# Abstract Factory

Abstract Factory создаёт семейство связанных объектов.

## Проблема
Ручное создание легко смешивает несовместимые продукты.

## Решение
Фабрика возвращает согласованный набор объектов одной "семьи".

## Запуск
```bash
cargo test -p rust-patterns abstract_factory::tests::demo_runs -- --nocapture
```
