// Memoization - это функциональный прием кеширования результата функции по аргументу.
// Проблема: повторные вызовы с теми же входными данными делают лишнюю дорогую работу.
// Решение: сохраняем результат в `HashMap` и возвращаем его при повторе. Без этого производительность падает на одинаковых вычислениях.

use std::collections::HashMap;
use std::hash::Hash;

pub struct Memoized<T, U, F>
where
    T: Eq + Hash + Clone + std::fmt::Debug,
    U: Clone,
    F: Fn(T) -> U,
{
    func: F,
    cache: HashMap<T, U>,
}

impl<T, U, F> Memoized<T, U, F>
where
    T: Eq + Hash + Clone + std::fmt::Debug,
    U: Clone,
    F: Fn(T) -> U,
{
    pub fn new(func: F) -> Self {
        Memoized { func, cache: HashMap::new() }
    }

    pub fn call(&mut self, arg: T) -> U {
        if let Some(result) = self.cache.get(&arg) {
            println!("cache hit for {:?}", arg);
            return result.clone();
        }
        println!("compute for {:?}", arg);
        let result = (self.func)(arg.clone());
        self.cache.insert(arg, result.clone());
        result
    }

    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }
}

pub fn memoize<T, U, F>(func: F) -> Memoized<T, U, F>
where
    T: Eq + Hash + Clone + std::fmt::Debug,
    U: Clone,
    F: Fn(T) -> U,
{
    Memoized::new(func)
}

pub fn demo() {
    println!("memoization:");
    fn fib(n: u64) -> u64 {
        if n <= 1 { n } else { fib(n - 1) + fib(n - 2) }
    }

    let mut memo_fib = memoize(|n: u64| fib(n));

    let result1 = memo_fib.call(10);
    assert_eq!(result1, 55);

    let result2 = memo_fib.call(10);
    assert_eq!(result2, 55);
    assert_eq!(memo_fib.cache_size(), 1);

    let result3 = memo_fib.call(6);
    assert_eq!(result3, 8);
    assert_eq!(memo_fib.cache_size(), 2);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
