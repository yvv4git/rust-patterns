// Singleton - это порождающий паттерн единственного экземпляра с глобальной точкой доступа.
// Проблема: общий ресурс должен быть один, но ручное создание легко приводит к дублям.
// Решение: храним экземпляр в `static OnceLock` и инициализируем при первом обращении. `OnceLock` гарантирует безопасную однократную инициализацию.

use std::sync::OnceLock;

struct Config {
    value: String,
}

impl Config {
    fn instance() -> &'static Config {
        static INSTANCE: OnceLock<Config> = OnceLock::new();
        INSTANCE.get_or_init(|| {
            println!("initializing config once");
            Config { value: "shared-config".to_string() }
        })
    }
}

pub fn demo() {
    println!("singleton:");
    let a = Config::instance();
    let b = Config::instance();
    println!("a = {}, b = {}", a.value, b.value);
    assert_eq!(a.value, "shared-config");
    // Обе ссылки указывают на один и тот же объект в памяти.
    assert!(std::ptr::eq(a, b));
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
