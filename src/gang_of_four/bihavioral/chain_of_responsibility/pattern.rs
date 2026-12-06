// Chain of Responsibility - это цепочка обработчиков, где запрос передается дальше, пока кто-то его не обработает.
// Проблема: центральный `if/else` знает все правила и растет при каждом новом случае.
// Решение: каждый обработчик сам решает, обработать запрос или делегировать следующему.

trait Handler {
    fn set_next(&mut self, next: Box<dyn Handler>);
    fn handle(&self, request: &str) -> String;
}

struct BaseHandler {
    next: Option<Box<dyn Handler>>,
}

impl BaseHandler {
    fn new() -> Self { Self { next: None } }
    fn handle_next(&self, request: &str) -> String {
        match &self.next {
            Some(next) => next.handle(request),
            None => "no handler".to_string(),
        }
    }
}

struct BasicSupport { base: BaseHandler }
struct BillingSupport { base: BaseHandler }

impl BasicSupport {
    fn new() -> Self { Self { base: BaseHandler::new() } }
}
impl BillingSupport {
    fn new() -> Self { Self { base: BaseHandler::new() } }
}

impl Handler for BasicSupport {
    fn set_next(&mut self, next: Box<dyn Handler>) { self.base.next = Some(next); }
    fn handle(&self, request: &str) -> String {
        if request.contains("password") {
            println!("basic support handled: {}", request);
            "basic".to_string()
        } else {
            self.base.handle_next(request)
        }
    }
}

impl Handler for BillingSupport {
    fn set_next(&mut self, next: Box<dyn Handler>) { self.base.next = Some(next); }
    fn handle(&self, request: &str) -> String {
        if request.contains("refund") {
            println!("billing handled: {}", request);
            "billing".to_string()
        } else {
            self.base.handle_next(request)
        }
    }
}

pub fn demo() {
    println!("chain of responsibility:");
    let mut basic = BasicSupport::new();
    let billing = BillingSupport::new();
    basic.set_next(Box::new(billing));

    let a = basic.handle("password reset");
    let b = basic.handle("refund request");
    let c = basic.handle("unknown issue");
    println!("results: {}, {}, {}", a, b, c);
    assert_eq!(a, "basic");
    assert_eq!(b, "billing");
    assert_eq!(c, "no handler");
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
