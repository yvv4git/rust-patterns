// Flyweight - это структурный паттерн, который разделяет общее состояние и внешний контекст.
// Проблема: множество похожих объектов дублирует одинаковые данные и тратит память.
// Решение: общее состояние храним в разделяемом объекте и переиспользуем через фабрику. Без этого растет расход памяти и число аллокаций.

use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone)]
struct CharacterStyle {
    symbol: char,
    font: String,
}

impl CharacterStyle {
    fn new(symbol: char, font: &str) -> Self {
        Self { symbol, font: font.to_string() }
    }

    fn render(&self, position: (i32, i32)) -> String {
        format!("{}@{} ({},{})", self.symbol, self.font, position.0, position.1)
    }
}

struct StyleFactory {
    cache: HashMap<(char, String), Rc<CharacterStyle>>,
}

impl StyleFactory {
    fn new() -> Self {
        Self { cache: HashMap::new() }
    }

    fn get(&mut self, symbol: char, font: &str) -> Rc<CharacterStyle> {
        let key = (symbol, font.to_string());
        // Разделяемый объект создается один раз и переиспользуется.
        self.cache.entry(key).or_insert_with(|| Rc::new(CharacterStyle::new(symbol, font))).clone()
    }

    fn cached_len(&self) -> usize {
        self.cache.len()
    }
}

pub fn demo() {
    println!("flyweight:");
    let mut factory = StyleFactory::new();
    let a1 = factory.get('A', "Arial");
    let a2 = factory.get('A', "Arial");
    let b = factory.get('B', "Arial");

    println!("{}", a1.render((10, 20)));
    println!("{}", a2.render((15, 25)));
    println!("{}", b.render((20, 30)));
    println!("cached styles: {}", factory.cached_len());

    assert!(Rc::ptr_eq(&a1, &a2));
    assert!(!Rc::ptr_eq(&a1, &b));
    assert_eq!(factory.cached_len(), 2);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
