// Adapter - это обертка, которая приводит один интерфейс к другому ожидаемому.
// Проблема: Проблема: полезный объект уже есть, но его интерфейс не совпадает с тем, что ждет клиент.
// Решение: Решение: адаптер реализует целевой трейт и внутри делегирует несовместимому объекту. Без этого пришлось бы переписывать клиент или сам объект.

pub trait Duck {
    fn quack(&self);
    fn fly(&self);
}

/// Реальная утка - кряква.
pub struct MallardDuck;

impl Duck for MallardDuck {
    fn quack(&self) {
        println!("Кря-кря!");
    }

    fn fly(&self) {
        println!("Утка летит!");
    }
}

/// Трейт для индюка.
pub trait Turkey {
    fn gobble(&self);
    fn fly(&self);
}

/// Дикий индюк.
pub struct WildTurkey;

impl Turkey for WildTurkey {
    fn gobble(&self) {
        println!("Курлы-курлы!");
    }

    fn fly(&self) {
        println!("Индюк летит на короткое расстояние!");
    }
}

/// Адаптер: индюк, адаптированный к интерфейсу утки.
pub struct TurkeyAdapter {
    turkey: WildTurkey,
}

impl TurkeyAdapter {
    pub fn new(turkey: WildTurkey) -> Self {
        TurkeyAdapter { turkey }
    }
}

impl Duck for TurkeyAdapter {
    fn quack(&self) {
        self.turkey.gobble();
    }

    fn fly(&self) {
        for _ in 0..5 {
            self.turkey.fly();
        }
    }
}

/// Тест для паттерна Adapter.
pub fn demo() {
    let duck = MallardDuck;
    let turkey = WildTurkey;
    let turkey_adapter = TurkeyAdapter::new(WildTurkey);

    println!("Утка:");
    duck.quack();
    duck.fly();

    println!("\nИндюк:");
    turkey.gobble();
    turkey.fly();

    println!("\nАдаптер индюка:");
    turkey_adapter.quack();
    turkey_adapter.fly();
}


#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
