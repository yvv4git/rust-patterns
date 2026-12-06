# Singleton

Singleton — порождающий паттерн единственного экземпляра.

## Проблема
Общий ресурс должен существовать в одном экземпляре.

## Решение
Экземпляр хранится в `static OnceLock` и создаётся лениво и потокобезопасно.

## Запуск
```bash
cargo test -p rust-patterns singleton::tests::demo_runs -- --nocapture
```
