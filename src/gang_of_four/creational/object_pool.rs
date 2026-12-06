// Object Pool - это пул переиспользуемых объектов вместо постоянного создания/удаления.
// Проблема: Проблема: создание некоторых объектов дорого, а частые аллокации бьют по производительности.
// Решение: Решение: берем объект из пула и возвращаем обратно после использования. Без этого будет лишняя нагрузка на память/ресурсы.

use std::collections::VecDeque;

/// Трейт для объектов пула.
pub trait PoolObject {
    fn reset(&mut self);
}

/// Простой объект пула (строка).
#[derive(Debug, PartialEq)]
pub struct PooledString {
    pub value: String,
}

impl PoolObject for PooledString {
    fn reset(&mut self) {
        self.value.clear();
    }
}

/// Пул объектов.
pub struct ObjectPool<T: PoolObject> {
    available: VecDeque<T>,
    created_count: usize,
}

impl<T: PoolObject> ObjectPool<T> {
    pub fn new() -> Self {
        ObjectPool {
            available: VecDeque::new(),
            created_count: 0,
        }
    }

    /// Получить объект из пула.
    pub fn acquire<F>(&mut self, factory: F) -> T
    where
        F: FnOnce() -> T,
    {
        if let Some(mut obj) = self.available.pop_front() {
            obj.reset();
            obj
        } else {
            self.created_count += 1;
            factory()
        }
    }

    /// Вернуть объект в пул.
    pub fn release(&mut self, mut obj: T) {
        obj.reset();
        self.available.push_back(obj);
    }

    pub fn available_count(&self) -> usize {
        self.available.len()
    }

    pub fn created_count(&self) -> usize {
        self.created_count
    }
}

/// Тест для паттерна Object Pool.
pub fn demo() {
    println!("object pool demo:");
    let mut pool = ObjectPool::new();

    // Создать объект через фабрику
    let obj1 = pool.acquire(|| PooledString { value: "new".to_string() });
    assert_eq!(obj1.value, "new");
    assert_eq!(pool.created_count(), 1);

    // Вернуть в пул
    pool.release(obj1);
    assert_eq!(pool.available_count(), 1);

    // Получить из пула
    let obj2 = pool.acquire(|| PooledString { value: "unused".to_string() });
    assert_eq!(obj2.value, ""); // сброшен
    assert_eq!(pool.created_count(), 1); // не создали новый
}


#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
