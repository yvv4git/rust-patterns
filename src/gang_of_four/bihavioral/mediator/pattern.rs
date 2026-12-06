// Mediator - это поведенческий паттерн посредника между компонентами.
// Проблема: при прямых связях "все со всеми" компоненты сложно менять и переиспользовать.
// Решение: сообщения идут через медиатор. Компоненты знают посредника, но не знают друг друга.

struct ChatRoom {
    messages: std::cell::RefCell<Vec<String>>,
}

impl ChatRoom {
    fn new() -> Self { Self { messages: std::cell::RefCell::new(Vec::new()) } }
    fn send(&self, from: &str, text: &str) {
        let msg = format!("{}: {}", from, text);
        println!("{}", msg);
        self.messages.borrow_mut().push(msg);
    }
    fn messages(&self) -> Vec<String> { self.messages.borrow().clone() }
}

struct User<'a> {
    name: &'a str,
    room: &'a ChatRoom,
}

impl<'a> User<'a> {
    fn new(name: &'a str, room: &'a ChatRoom) -> Self { Self { name, room } }
    fn send(&self, text: &str) { self.room.send(self.name, text); }
}

pub fn demo() {
    println!("mediator:");
    let room = ChatRoom::new();
    let alice = User::new("Alice", &room);
    let bob = User::new("Bob", &room);

    alice.send("Hi");
    bob.send("Hello");

    assert_eq!(room.messages().len(), 2);
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
