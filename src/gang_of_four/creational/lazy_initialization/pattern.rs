// Lazy Initialization - это порождающий прием: создавать значение только при первом обращении.
// Проблема: инициализация может быть дорогой, а значение не всегда понадобится.
// Решение: используем `OnceLock`, который вычисляет и хранит значение один раз. Без этого тратим ресурсы заранее.

use std::sync::OnceLock;

struct LazyData {
    value: OnceLock<String>,
}

impl LazyData {
    fn new() -> Self { Self { value: OnceLock::new() } }

    fn get(&self) -> &str {
        self.value.get_or_init(|| {
            println!("expensive initialization");
            "ready".to_string()
        })
    }
}

pub fn demo() {
    println!("lazy initialization:");
    let data = LazyData::new();
    println!("before first access");
    let a = data.get();
    let b = data.get();
    println!("value: {}", a);
    assert_eq!(a, "ready");
    assert!(std::ptr::eq(a, b));
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
