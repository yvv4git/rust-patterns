// Abstract Factory - это порождающий паттерн для создания семейства совместимых объектов.
// Проблема: легко случайно смешать несовместимые продукты (например, Windows-кнопку и Mac-чекбокс).
// Решение: конкретная фабрика создает согласованный набор продуктов. Клиент зависит только от трейтов.

trait Button {
    fn paint(&self) -> &'static str;
}
trait Checkbox {
    fn paint(&self) -> &'static str;
}

struct WinButton;
struct WinCheckbox;
struct MacButton;
struct MacCheckbox;

impl Button for WinButton { fn paint(&self) -> &'static str { "Windows button" } }
impl Checkbox for WinCheckbox { fn paint(&self) -> &'static str { "Windows checkbox" } }
impl Button for MacButton { fn paint(&self) -> &'static str { "macOS button" } }
impl Checkbox for MacCheckbox { fn paint(&self) -> &'static str { "macOS checkbox" } }

trait GuiFactory {
    fn create_button(&self) -> Box<dyn Button>;
    fn create_checkbox(&self) -> Box<dyn Checkbox>;
}

struct WinFactory;
struct MacFactory;

impl GuiFactory for WinFactory {
    fn create_button(&self) -> Box<dyn Button> { Box::new(WinButton) }
    fn create_checkbox(&self) -> Box<dyn Checkbox> { Box::new(WinCheckbox) }
}
impl GuiFactory for MacFactory {
    fn create_button(&self) -> Box<dyn Button> { Box::new(MacButton) }
    fn create_checkbox(&self) -> Box<dyn Checkbox> { Box::new(MacCheckbox) }
}

fn render(factory: &dyn GuiFactory) -> (String, String) {
    let button = factory.create_button();
    let checkbox = factory.create_checkbox();
    (button.paint().to_string(), checkbox.paint().to_string())
}

pub fn demo() {
    println!("abstract factory:");
    let win = render(&WinFactory);
    let mac = render(&MacFactory);
    println!("win: {:?}, mac: {:?}", win, mac);
    assert_eq!(win.0, "Windows button");
    assert_eq!(mac.1, "macOS checkbox");
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
