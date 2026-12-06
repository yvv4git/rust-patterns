// Command - это поведенческий паттерн, который превращает действие в объект.
// Проблема: вызывающий код напрямую зависит от получателя и не может подменять действия.
// Решение: действие реализует трейт `Command`. Вызывающий запускает команду через единый метод.

trait Command {
    fn execute(&self);
}

struct Light {
    is_on: std::cell::Cell<bool>,
}

impl Light {
    fn new() -> Self {
        Self { is_on: std::cell::Cell::new(false) }
    }
    fn turn_on(&self) {
        self.is_on.set(true);
        println!("light: on");
    }
    fn turn_off(&self) {
        self.is_on.set(false);
        println!("light: off");
    }
    fn is_on(&self) -> bool {
        self.is_on.get()
    }
}

struct TurnOn<'a>(&'a Light);
struct TurnOff<'a>(&'a Light);

impl Command for TurnOn<'_> {
    fn execute(&self) { self.0.turn_on(); }
}
impl Command for TurnOff<'_> {
    fn execute(&self) { self.0.turn_off(); }
}

struct RemoteControl<'a> {
    command: Option<Box<dyn Command + 'a>>,
}

impl<'a> RemoteControl<'a> {
    fn new() -> Self { Self { command: None } }
    fn set_command(&mut self, command: Box<dyn Command + 'a>) { self.command = Some(command); }
    fn press_button(&self) {
        match &self.command {
            Some(command) => command.execute(),
            None => println!("no command"),
        }
    }
}

pub fn demo() {
    println!("command:");
    let light = Light::new();
    let mut remote = RemoteControl::new();

    remote.set_command(Box::new(TurnOn(&light)));
    remote.press_button();
    assert!(light.is_on());

    remote.set_command(Box::new(TurnOff(&light)));
    remote.press_button();
    assert!(!light.is_on());
}

#[cfg(test)]
mod tests {
    use super::demo;
    #[test]
    fn demo_runs() { demo(); }
}
