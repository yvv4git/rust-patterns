# Fallback

Fallback — использование запасного варианта при ошибке основного.

## Проблема
Основной источник недоступен, но нужен хотя бы деградированный ответ.

## Решение
При ошибке primary вызывается fallback-источник.

## Запуск
```bash
cargo test -p rust-patterns fallback::tests::demo_runs -- --nocapture
```
