# Applicative

Applicative — прием применения функции в контексте к значению в контексте.

## Проблема
Обычный вызов невозможен, когда и функция, и значение обернуты в контекст.

## Решение
`apply` комбинирует два контекста по правилам типа (`Option`, `Result` и т.п.).

## Запуск
```bash
cargo test -p rust-patterns applicative::tests::demo_runs -- --nocapture
```
