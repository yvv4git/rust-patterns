// Prototype - это порождающий паттерн создания объекта клонированием образца.
// Проблема: создание объекта с нуля может быть дорогим или многословным, если конфигурация уже известна.
// Решение: клонируем прототип. В Rust это естественно выражается трейтом `Clone` (копирует данные в новый владелец).

#[derive(Clone, Debug, PartialEq)]
struct Shape {
    kind: String,
    radius: f64,
}

pub fn demo() {
    println!("prototype:");
    let prototype = Shape { kind: "circle".to_string(), radius: 10.0 };
    let mut copy = prototype.clone();
    copy.radius = 20.0;

    println!("prototype: {:?}", prototype);
    println!("copy: {:?}", copy);
    assert_eq!(prototype.kind, copy.kind);
    assert_ne!(prototype.radius, copy.radius);
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
