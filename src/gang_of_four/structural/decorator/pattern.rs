// Decorator - это структурный паттерн-обертка, добавляющая поведение объекту без изменения его типа.
// Проблема: расширять функциональность наследованием или копированием ведет к комбинаторному росту вариантов.
// Решение: декоратор реализует тот же трейт и делегирует внутрь, добавляя свою логику. Без этого для каждой комбинации нужен отдельный тип.

trait Beverage {
    fn cost(&self) -> f64;
    fn description(&self) -> String;
}

struct Coffee;

impl Beverage for Coffee {
    fn cost(&self) -> f64 {
        5.0
    }

    fn description(&self) -> String {
        "coffee".to_string()
    }
}

struct Milk<T: Beverage> {
    inner: T,
}

impl<T: Beverage> Milk<T> {
    fn new(inner: T) -> Self {
        Self { inner }
    }
}

impl<T: Beverage> Beverage for Milk<T> {
    fn cost(&self) -> f64 {
        self.inner.cost() + 1.5
    }

    fn description(&self) -> String {
        format!("{} + milk", self.inner.description())
    }
}

struct Sugar<T: Beverage> {
    inner: T,
}

impl<T: Beverage> Sugar<T> {
    fn new(inner: T) -> Self {
        Self { inner }
    }
}

impl<T: Beverage> Beverage for Sugar<T> {
    fn cost(&self) -> f64 {
        self.inner.cost() + 0.5
    }

    fn description(&self) -> String {
        format!("{} + sugar", self.inner.description())
    }
}

pub fn demo() {
    println!("decorator:");
    let coffee = Coffee;
    let with_milk = Milk::new(coffee);
    let with_milk_sugar = Sugar::new(with_milk);

    println!("{} = {}", with_milk_sugar.description(), with_milk_sugar.cost());
    assert_eq!(with_milk_sugar.description(), "coffee + milk + sugar");
    assert_eq!(with_milk_sugar.cost(), 7.0);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
