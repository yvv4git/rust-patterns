// Adapter - это структурный паттерн-обертка, который приводит один интерфейс к другому.
// Проблема: полезный объект уже есть, но его интерфейс не совпадает с тем, что ждет клиент.
// Решение: адаптер реализует целевой трейт и внутри делегирует несовместимому объекту. Без этого пришлось бы переписывать клиент или сам объект.

pub trait Duck {
    fn quack(&self) -> &'static str;
    fn fly(&self) -> &'static str;
}

struct MallardDuck;

impl Duck for MallardDuck {
    fn quack(&self) -> &'static str {
        "quack"
    }

    fn fly(&self) -> &'static str {
        "duck flies"
    }
}

pub trait Turkey {
    fn gobble(&self) -> &'static str;
    fn fly(&self) -> &'static str;
}

struct WildTurkey;

impl Turkey for WildTurkey {
    fn gobble(&self) -> &'static str {
        "gobble"
    }

    fn fly(&self) -> &'static str {
        "turkey flies short"
    }
}

struct TurkeyAdapter {
    turkey: WildTurkey,
}

impl TurkeyAdapter {
    fn new(turkey: WildTurkey) -> Self {
        Self { turkey }
    }
}

impl Duck for TurkeyAdapter {
    fn quack(&self) -> &'static str {
        // Адаптация: клиент ожидает quack, а индюк умеет только gobble.
        self.turkey.gobble()
    }

    fn fly(&self) -> &'static str {
        self.turkey.fly()
    }
}

pub fn demo() {
    println!("adapter:");
    let duck = MallardDuck;
    let adapter = TurkeyAdapter::new(WildTurkey);

    println!("duck: {}, {}", duck.quack(), duck.fly());
    println!("adapter: {}, {}", adapter.quack(), adapter.fly());

    assert_eq!(duck.quack(), "quack");
    assert_eq!(adapter.quack(), "gobble");
    assert_eq!(adapter.fly(), "turkey flies short");
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
