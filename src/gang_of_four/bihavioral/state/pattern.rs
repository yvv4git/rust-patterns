// State - это поведенческий паттерн смены поведения через отдельные объекты-состояния.
// Проблема: проверки "в каком мы состоянии" размазываются по методам и плохо расширяются.
// Решение: контекст хранит текущее состояние как `Box<dyn State>` и делегирует ему действия.

trait State {
    fn insert_coin(self: Box<Self>, machine: &mut VendingMachine) -> Box<dyn State>;
    fn dispense(self: Box<Self>, machine: &mut VendingMachine) -> Box<dyn State>;
    fn name(&self) -> &'static str;
}

struct NoCoin;
struct HasCoin;
struct SoldOut;

struct VendingMachine {
    state: Box<dyn State>,
    items: i32,
}

impl VendingMachine {
    fn new(items: i32) -> Self {
        let state: Box<dyn State> = if items > 0 { Box::new(NoCoin) } else { Box::new(SoldOut) };
        Self { state, items }
    }

    fn insert_coin(&mut self) {
        let state = std::mem::replace(&mut self.state, Box::new(NoCoin));
        self.state = state.insert_coin(self);
    }

    fn dispense(&mut self) {
        let state = std::mem::replace(&mut self.state, Box::new(NoCoin));
        self.state = state.dispense(self);
    }

    fn state_name(&self) -> &'static str {
        self.state.name()
    }
}

impl State for NoCoin {
    fn insert_coin(self: Box<Self>, _machine: &mut VendingMachine) -> Box<dyn State> {
        println!("coin accepted");
        Box::new(HasCoin)
    }
    fn dispense(self: Box<Self>, _machine: &mut VendingMachine) -> Box<dyn State> {
        println!("insert coin first");
        self
    }
    fn name(&self) -> &'static str { "NoCoin" }
}

impl State for HasCoin {
    fn insert_coin(self: Box<Self>, _machine: &mut VendingMachine) -> Box<dyn State> {
        println!("coin already inserted");
        self
    }
    fn dispense(self: Box<Self>, machine: &mut VendingMachine) -> Box<dyn State> {
        if machine.items > 0 {
            machine.items -= 1;
            println!("dispensed item, left: {}", machine.items);
        }
        if machine.items == 0 { Box::new(SoldOut) } else { Box::new(NoCoin) }
    }
    fn name(&self) -> &'static str { "HasCoin" }
}

impl State for SoldOut {
    fn insert_coin(self: Box<Self>, _machine: &mut VendingMachine) -> Box<dyn State> {
        println!("sold out");
        self
    }
    fn dispense(self: Box<Self>, _machine: &mut VendingMachine) -> Box<dyn State> {
        println!("sold out");
        self
    }
    fn name(&self) -> &'static str { "SoldOut" }
}

pub fn demo() {
    println!("state:");
    let mut machine = VendingMachine::new(1);
    machine.insert_coin();
    assert_eq!(machine.state_name(), "HasCoin");
    machine.dispense();
    assert_eq!(machine.state_name(), "SoldOut");
    machine.insert_coin();
    assert_eq!(machine.items, 0);
}

#[cfg(test)]
mod tests {
    use super::demo;
    #[test]
    fn demo_runs() { demo(); }
}
