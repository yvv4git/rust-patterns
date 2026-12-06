# Interpreter

Interpreter — поведенческий паттерн для вычисления выражений по структуре (AST).

## Проблема
Разбор и вычисление мини-языка через `if/else` по строкам хрупкий.

## Решение
Каждый узел выражения реализует `interpret()`. Узлы комбинируются в дерево.

## Запуск
```bash
cargo test -p rust-patterns interpreter::tests::demo_runs -- --nocapture
```
