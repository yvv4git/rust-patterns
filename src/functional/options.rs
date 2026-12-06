// Options (functional options) - это способ конфигурировать объект через набор функций-опций.
// Проблема: конструктор с длинным списком параметров/флагов плохо читается, а "телескопические" конструкторы не масштабируются.
// Решение: передаем список опций; каждая опция меняет поля структуры. Без этого пришлось бы плодить перегрузки или сложные конфиги.

const DEFAULT_FLOORS: i32 = 2;
const DEFAULT_HAS_FIREPLACE: bool = true;
const DEFAULT_MATERIAL: &str = "wood";

pub type HouseOption = Box<dyn Fn(&mut House)>;

#[derive(Debug, PartialEq)]
pub struct House {
    material: String,
    has_fireplace: bool,
    floors: i32,
}

impl House {
    fn new(options: Vec<HouseOption>) -> Self {
        let mut house = House {
            material: DEFAULT_MATERIAL.to_string(),
            has_fireplace: DEFAULT_HAS_FIREPLACE,
            floors: DEFAULT_FLOORS,
        };

        for option in options {
            // Опция берет &mut House (изменяемое заимствование): меняем объект на месте, без копирования.
            option(&mut house);
        }

        house
    }
}

fn with_material_brick() -> HouseOption {
    Box::new(|house: &mut House| {
        house.material = "brick".to_string();
    })
}

fn without_fireplace() -> HouseOption {
    Box::new(|house: &mut House| {
        house.has_fireplace = false;
    })
}

fn with_floors(floors: i32) -> HouseOption {
    // move переносит floors в замыкание (ownership), чтобы оно могло жить дольше текущего стека.
    Box::new(move |house: &mut House| {
        house.floors = floors;
    })
}

pub fn demo() {
    let default_house = House::new(vec![]);
    println!("default: {:?}", default_house);
    assert_eq!(default_house.material, "wood");
    assert_eq!(default_house.has_fireplace, true);
    assert_eq!(default_house.floors, 2);

    let custom_house = House::new(vec![
        with_material_brick(),
        without_fireplace(),
        with_floors(3),
    ]);
    println!("custom: {:?}", custom_house);
    assert_eq!(custom_house.material, "brick");
    assert_eq!(custom_house.has_fireplace, false);
    assert_eq!(custom_house.floors, 3);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
