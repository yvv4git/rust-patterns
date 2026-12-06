// Bridge - это структурный паттерн, разделяющий абстракцию и реализацию на независимые иерархии.
// Проблема: когда вариантов абстракции и реализации много, комбинации разрастаются.
// Решение: абстракция держит реализацию и делегирует ей работу. Без этого число типов растет комбинаторно.

trait Color {
    fn apply(&self) -> &'static str;
}

struct RedColor;
struct BlueColor;

impl Color for RedColor {
    fn apply(&self) -> &'static str {
        "red"
    }
}

impl Color for BlueColor {
    fn apply(&self) -> &'static str {
        "blue"
    }
}

trait Shape {
    fn draw(&self) -> String;
}

struct Circle {
    color: Box<dyn Color>,
}

impl Circle {
    fn new(color: Box<dyn Color>) -> Self {
        Self { color }
    }
}

impl Shape for Circle {
    fn draw(&self) -> String {
        format!("circle:{}", self.color.apply())
    }
}

struct Square {
    color: Box<dyn Color>,
}

impl Square {
    fn new(color: Box<dyn Color>) -> Self {
        Self { color }
    }
}

impl Shape for Square {
    fn draw(&self) -> String {
        format!("square:{}", self.color.apply())
    }
}

pub fn demo() {
    println!("bridge:");
    let red_circle = Circle::new(Box::new(RedColor));
    let blue_square = Square::new(Box::new(BlueColor));
    let blue_circle = Circle::new(Box::new(BlueColor));

    println!("{}", red_circle.draw());
    println!("{}", blue_square.draw());
    println!("{}", blue_circle.draw());

    assert_eq!(red_circle.draw(), "circle:red");
    assert_eq!(blue_square.draw(), "square:blue");
    assert_eq!(blue_circle.draw(), "circle:blue");
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
