# Graceful Degradation

Graceful degradation — продолжение работы при отключении необязательной части.

## Проблема
Сбой вторичного сервиса не должен ломать основной сценарий.

## Решение
При ошибке опциональной зависимости возвращаем упрощенный ответ.

## Запуск
```bash
cargo test -p rust-patterns graceful_degradation::tests::demo_runs -- --nocapture
```
