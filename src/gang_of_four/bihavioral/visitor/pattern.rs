// Visitor - это поведенческий паттерн добавления новой операции без изменения классов/типов объектов.
// Проблема: новая операция над набором типов обычно требует правки каждого типа.
// Решение: объект принимает посетителя (`accept`), а посетитель содержит операции для каждого типа.

trait Visitor {
    fn visit_circle(&self, radius: f64) -> f64;
    fn visit_square(&self, side: f64) -> f64;
}

trait Shape {
    fn accept(&self, visitor: &dyn Visitor) -> f64;
}

struct Circle { radius: f64 }
struct Square { side: f64 }

impl Shape for Circle {
    fn accept(&self, visitor: &dyn Visitor) -> f64 { visitor.visit_circle(self.radius) }
}
impl Shape for Square {
    fn accept(&self, visitor: &dyn Visitor) -> f64 { visitor.visit_square(self.side) }
}

struct AreaVisitor;
impl Visitor for AreaVisitor {
    fn visit_circle(&self, radius: f64) -> f64 { std::f64::consts::PI * radius * radius }
    fn visit_square(&self, side: f64) -> f64 { side * side }
}

pub fn demo() {
    println!("visitor:");
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle { radius: 2.0 }), Box::new(Square { side: 3.0 })];
    let visitor = AreaVisitor;

    let areas: Vec<f64> = shapes.iter().map(|shape| shape.accept(&visitor)).collect();
    println!("areas: {:.2}, {:.2}", areas[0], areas[1]);
    assert!((areas[0] - 12.566).abs() < 0.01);
    assert_eq!(areas[1], 9.0);
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
