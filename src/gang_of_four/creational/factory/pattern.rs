// Factory - это порождающий паттерн: создание объекта вынесено в отдельную функцию/тип.
// Проблема: если клиент сам выбирает конкретный тип, он жестко привязан к реализации.
// Решение: клиент просит фабрику "дай продукт по типу", а детали создания скрыты. Без этого смена реализации затрагивает клиентский код.

trait Product {
    fn operation(&self) -> String;
}

struct ProductA;
struct ProductB;

impl Product for ProductA {
    fn operation(&self) -> String { "product A".to_string() }
}
impl Product for ProductB {
    fn operation(&self) -> String { "product B".to_string() }
}

enum ProductKind {
    A,
    B,
}

fn create_product(kind: ProductKind) -> Box<dyn Product> {
    // Единственная точка выбора конкретного типа.
    match kind {
        ProductKind::A => Box::new(ProductA),
        ProductKind::B => Box::new(ProductB),
    }
}

pub fn demo() {
    println!("factory:");
    let a = create_product(ProductKind::A);
    let b = create_product(ProductKind::B);
    println!("{}", a.operation());
    println!("{}", b.operation());
    assert_eq!(a.operation(), "product A");
    assert_eq!(b.operation(), "product B");
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
