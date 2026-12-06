// Object Pool - это порождающий паттерн переиспользования объектов.
// Проблема: частое создание/уничтожение объектов дорого или создает лишнюю нагрузку.
// Решение: пул хранит свободные объекты; `acquire` берет существующий, `release` возвращает его обратно.

struct ObjectPool {
    available: Vec<String>,
    created: usize,
}

impl ObjectPool {
    fn new() -> Self { Self { available: Vec::new(), created: 0 } }

    fn acquire(&mut self) -> String {
        if let Some(value) = self.available.pop() {
            println!("reuse from pool");
            value
        } else {
            self.created += 1;
            println!("create new object #{}", self.created);
            String::new()
        }
    }

    fn release(&mut self, mut value: String) {
        value.clear(); // Сбрасываем состояние перед повторным использованием.
        self.available.push(value);
    }
}

pub fn demo() {
    println!("object pool:");
    let mut pool = ObjectPool::new();

    let mut obj = pool.acquire();
    obj.push_str("hello");
    pool.release(obj);

    let reused = pool.acquire();
    println!("reused is empty: {}", reused.is_empty());
    assert!(reused.is_empty());
    assert_eq!(pool.created, 1);
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
