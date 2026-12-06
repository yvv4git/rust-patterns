// Template Method - это паттерн, где базовый алгоритм задан в одном методе, а шаги переопределяются наследниками/реализациями.
// Проблема: Проблема: одинаковый скелет алгоритма копируется в нескольких вариантах с мелкими отличиями.
// Решение: Решение: общий порядок шагов фиксируем в шаблоне, меняем только нужные шаги. Без этого дублирование приводит к расхождениям.

pub trait Beverage {
    fn prepare(&self) {
        self.boil_water();
        self.brew();
        self.pour_in_cup();
        if self.customer_wants_condiments() {
            self.add_condiments();
        }
    }

    fn boil_water(&self) {
        println!("Кипячение воды");
    }

    fn pour_in_cup(&self) {
        println!("Налив в чашку");
    }

    fn brew(&self);
    fn add_condiments(&self);
    fn customer_wants_condiments(&self) -> bool {
        true // По умолчанию добавляем
    }
}

/// Конкретный напиток - кофе.
pub struct Coffee;

impl Beverage for Coffee {
    fn brew(&self) {
        println!("Заваривание кофе");
    }

    fn add_condiments(&self) {
        println!("Добавление сахара и молока");
    }
}

/// Конкретный напиток - чай.
pub struct Tea;

impl Beverage for Tea {
    fn brew(&self) {
        println!("Заваривание чая");
    }

    fn add_condiments(&self) {
        println!("Добавление лимона");
    }
}

/// Тест для паттерна Template Method.
pub fn demo() {
    let coffee = Coffee;
    let tea = Tea;

    println!("Приготовление кофе:");
    coffee.prepare();

    println!("\nПриготовление чая:");
    tea.prepare();
}


#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
