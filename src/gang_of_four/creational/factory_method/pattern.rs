// Factory Method - это порождающий паттерн, где создание продукта делегируется фабричному методу.
// Проблема: клиентский код должен работать с продуктом, но конкретный тип продукта может отличаться.
// Решение: создатель объявляет `factory_method()`, а конкретная реализация решает, какой продукт создать. Без этого выбор типа зашивается в клиенте.

trait Product {
    fn operation(&self) -> &'static str;
}

struct ConcreteProductA;
struct ConcreteProductB;

impl Product for ConcreteProductA {
    fn operation(&self) -> &'static str { "result from A" }
}
impl Product for ConcreteProductB {
    fn operation(&self) -> &'static str { "result from B" }
}

trait Creator {
    fn factory_method(&self) -> Box<dyn Product>;

    fn render(&self) -> String {
        // Общая логика использует продукт, не зная его конкретный тип.
        let product = self.factory_method();
        format!("creator works with: {}", product.operation())
    }
}

struct CreatorA;
struct CreatorB;

impl Creator for CreatorA {
    fn factory_method(&self) -> Box<dyn Product> { Box::new(ConcreteProductA) }
}
impl Creator for CreatorB {
    fn factory_method(&self) -> Box<dyn Product> { Box::new(ConcreteProductB) }
}

pub fn demo() {
    println!("factory method:");
    let a = CreatorA.render();
    let b = CreatorB.render();
    println!("{}", a);
    println!("{}", b);
    assert_eq!(a, "creator works with: result from A");
    assert_eq!(b, "creator works with: result from B");
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
