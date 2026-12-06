// Debounce - это паттерн устойчивости: отбрасывание повторных вызовов в коротком интервале.
// Проблема: частые повторные запросы создают лишнюю нагрузку, хотя результат еще актуален.
// Решение: запоминаем результат первого вызова и возвращаем кеш в пределах интервала. Без этого система делает бесполезную работу.

use std::time::{Duration, Instant};

struct Debounce<T: Clone> {
    interval: Duration,
    last_call: Option<Instant>,
    cached: Option<T>,
}

impl<T: Clone> Debounce<T> {
    fn new(interval: Duration) -> Self {
        Self { interval, last_call: None, cached: None }
    }

    fn call<F>(&mut self, operation: F) -> T
    where
        F: FnOnce() -> T,
    {
        if let (Some(last), Some(cached)) = (self.last_call, self.cached.as_ref()) {
            if last.elapsed() < self.interval {
                return cached.clone();
            }
        }

        let value = operation();
        self.last_call = Some(Instant::now());
        self.cached = Some(value.clone());
        value
    }
}

pub fn demo() {
    println!("debounce:");
    let mut debounce = Debounce::new(Duration::from_millis(50));
    let mut compute_count = 0;

    let first = debounce.call(|| {
        compute_count += 1;
        "result"
    });
    let second = debounce.call(|| {
        compute_count += 1;
        "result"
    });

    println!("first: {first}, second: {second}, computes: {compute_count}");
    assert_eq!(first, "result");
    assert_eq!(second, "result");
    assert_eq!(compute_count, 1);

    std::thread::sleep(Duration::from_millis(60));
    let third = debounce.call(|| {
        compute_count += 1;
        "result"
    });
    println!("third: {third}, computes: {compute_count}");
    assert_eq!(third, "result");
    assert_eq!(compute_count, 2);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
