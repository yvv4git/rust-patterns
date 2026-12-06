// Interpreter - это поведенческий паттерн для вычисления выражений по их структуре (AST).
// Проблема: вычисление мини-языка через разрозненные условия быстро становится хрупким.
// Решение: каждый узел выражения реализует `interpret()`, а сложные выражения собираются из простых.

trait Expression {
    fn interpret(&self) -> i32;
}

struct Number(i32);
struct Add { left: Box<dyn Expression>, right: Box<dyn Expression> }
struct Multiply { left: Box<dyn Expression>, right: Box<dyn Expression> }

impl Expression for Number {
    fn interpret(&self) -> i32 { self.0 }
}
impl Expression for Add {
    fn interpret(&self) -> i32 { self.left.interpret() + self.right.interpret() }
}
impl Expression for Multiply {
    fn interpret(&self) -> i32 { self.left.interpret() * self.right.interpret() }
}

pub fn demo() {
    println!("interpreter:");
    // (1 + 2) * 3
    let expression = Multiply {
        left: Box::new(Add { left: Box::new(Number(1)), right: Box::new(Number(2)) }),
        right: Box::new(Number(3)),
    };
    let result = expression.interpret();
    println!("(1 + 2) * 3 = {}", result);
    assert_eq!(result, 9);
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
