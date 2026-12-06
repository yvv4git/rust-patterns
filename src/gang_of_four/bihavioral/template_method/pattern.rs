// Template Method - это поведенческий паттерн со скелетом алгоритма и изменяемыми шагами.
// Проблема: одинаковая последовательность шагов копируется в нескольких вариантах.
// Решение: базовый трейт задает `prepare()` (шаблон), а конкретные типы реализуют только шаги.

trait Beverage {
    fn brew(&self) -> &'static str;
    fn add_condiment(&self) -> &'static str;

    fn prepare(&self) -> String {
        // Шаблон алгоритма фиксирован здесь.
        let brewed = self.brew();
        let condiment = self.add_condiment();
        format!("{brewed} + {condiment}")
    }
}

struct Tea;
struct Coffee;

impl Beverage for Tea {
    fn brew(&self) -> &'static str { "steep tea" }
    fn add_condiment(&self) -> &'static str { "lemon" }
}

impl Beverage for Coffee {
    fn brew(&self) -> &'static str { "brew coffee" }
    fn add_condiment(&self) -> &'static str { "milk" }
}

pub fn demo() {
    println!("template method:");
    let tea = Tea.prepare();
    let coffee = Coffee.prepare();
    println!("tea: {}", tea);
    println!("coffee: {}", coffee);
    assert_eq!(tea, "steep tea + lemon");
    assert_eq!(coffee, "brew coffee + milk");
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
