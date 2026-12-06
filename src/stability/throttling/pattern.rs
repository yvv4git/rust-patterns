// Throttling - это паттерн устойчивости: ограничение частоты событий в скользящем окне.
// Проблема: слишком частые действия нагружают систему даже если они "валидные".
// Решение: храним времена последних событий и пропускаем только N за интервал. Без этого всплеск вызовов пройдет без контроля.

use std::time::{Duration, Instant};

struct Throttle {
    limit: usize,
    interval: Duration,
    events: Vec<Instant>,
}

impl Throttle {
    fn new(limit: usize, interval: Duration) -> Self {
        Self { limit, interval, events: Vec::new() }
    }

    fn allow(&mut self) -> bool {
        let now = Instant::now();
        // Оставляем только события внутри окна.
        self.events.retain(|t| now.duration_since(*t) <= self.interval);

        if self.events.len() < self.limit {
            self.events.push(now);
            true
        } else {
            false
        }
    }
}

pub fn demo() {
    println!("throttling:");
    let mut throttle = Throttle::new(2, Duration::from_millis(50));

    let a = throttle.allow();
    let b = throttle.allow();
    let c = throttle.allow();
    println!("first: {a}, second: {b}, third: {c}");
    assert!(a);
    assert!(b);
    assert!(!c);

    std::thread::sleep(Duration::from_millis(60));
    let d = throttle.allow();
    println!("after window: {d}");
    assert!(d);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
