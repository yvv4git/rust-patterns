// Rate Limit - это паттерн устойчивости: ограничение числа операций за временное окно.
// Проблема: слишком частые запросы перегружают сервис или дают несправедливое использование ресурса.
// Решение: считаем запросы в окне времени и отклоняем лишние. Без этого один клиент может "забить" систему.

use std::time::{Duration, Instant};

pub struct RateLimiter {
    max_requests: usize,
    window: Duration,
    requests: Vec<Instant>,
}

impl RateLimiter {
    fn new(max_requests: usize, window: Duration) -> Self {
        RateLimiter {
            max_requests,
            window,
            requests: Vec::new(),
        }
    }

    fn allow(&mut self) -> bool {
        let now = Instant::now();
        // Храним только метки внутри окна; старые больше не влияют на лимит.
        self.requests
            .retain(|&time| now.duration_since(time) <= self.window);

        if self.requests.len() < self.max_requests {
            self.requests.push(now);
            true
        } else {
            false
        }
    }
}

pub fn demo() {
    println!("rate limit:");
    let mut limiter = RateLimiter::new(3, Duration::from_millis(50));

    let first = limiter.allow();
    let second = limiter.allow();
    let third = limiter.allow();
    let fourth = limiter.allow();
    println!("first 3 accepted: {}, {}, {}", first, second, third);
    println!("4th accepted: {}", fourth);
    assert!(first && second && third);
    assert!(!fourth);

    std::thread::sleep(Duration::from_millis(60));
    let after_window = limiter.allow();
    println!("after window accepted: {}", after_window);
    assert!(after_window);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
