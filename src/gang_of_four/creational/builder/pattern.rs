// Builder - это порождающий паттерн пошаговой сборки сложного объекта.
// Проблема: конструктор с множеством параметров трудно читать и легко перепутать значения.
// Решение: строитель хранит настройки и собирает объект пошагово. Без этого инициализация превращается в хрупкий длинный вызов.

#[derive(Debug, PartialEq)]
struct Car {
    seats: u8,
    engine: String,
    gps: bool,
}

struct CarBuilder {
    seats: u8,
    engine: String,
    gps: bool,
}

impl CarBuilder {
    fn new() -> Self {
        // Значения по умолчанию - безопасная база.
        Self { seats: 4, engine: "base".to_string(), gps: false }
    }

    fn seats(mut self, seats: u8) -> Self {
        self.seats = seats;
        self
    }

    fn engine(mut self, engine: &str) -> Self {
        self.engine = engine.to_string();
        self
    }

    fn gps(mut self, gps: bool) -> Self {
        self.gps = gps;
        self
    }

    fn build(self) -> Car {
        Car { seats: self.seats, engine: self.engine, gps: self.gps }
    }
}

pub fn demo() {
    println!("builder:");
    let sports = CarBuilder::new().seats(2).engine("sport").gps(true).build();
    let family = CarBuilder::new().seats(5).gps(false).build();
    println!("sports: {:?}", sports);
    println!("family: {:?}", family);
    assert_eq!(sports, Car { seats: 2, engine: "sport".to_string(), gps: true });
    assert_eq!(family.seats, 5);
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
