// Observer - это поведенческий паттерн подписки на события.
// Проблема: субъект жестко зависит от конкретных получателей.
// Решение: субъект хранит подписчиков с общим трейтом `Observer` и уведомляет их через `update()`.

trait Observer {
    fn update(&self, message: &str);
}

struct NewsAgency<'a> {
    observers: Vec<&'a dyn Observer>,
}

impl<'a> NewsAgency<'a> {
    fn new() -> Self { Self { observers: Vec::new() } }
    fn subscribe(&mut self, observer: &'a dyn Observer) { self.observers.push(observer); }
    fn publish(&self, message: &str) {
        println!("publish: {}", message);
        for observer in &self.observers {
            observer.update(message);
        }
    }
}

struct Subscriber<'a> {
    name: &'a str,
    last_message: std::cell::RefCell<String>,
}

impl<'a> Subscriber<'a> {
    fn new(name: &'a str) -> Self { Self { name, last_message: std::cell::RefCell::new(String::new()) } }
    fn last_message(&self) -> String { self.last_message.borrow().clone() }
}

impl Observer for Subscriber<'_> {
    fn update(&self, message: &str) {
        *self.last_message.borrow_mut() = message.to_string();
        println!("{} got: {}", self.name, message);
    }
}

pub fn demo() {
    println!("observer:");
    let mut agency = NewsAgency::new();
    let alice = Subscriber::new("Alice");
    let bob = Subscriber::new("Bob");
    agency.subscribe(&alice);
    agency.subscribe(&bob);
    agency.publish("new issue");

    assert_eq!(alice.last_message(), "new issue");
    assert_eq!(bob.last_message(), "new issue");
}

#[cfg(test)]
mod tests {
    use super::demo;
    #[test]
    fn demo_runs() { demo(); }
}
