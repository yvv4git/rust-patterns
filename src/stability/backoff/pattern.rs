// Backoff - это паттерн устойчивости: увеличение паузы между повторными попытками.
// Проблема: если повторять запрос сразу, можно перегрузить уже больной сервис.
// Решение: считаем задержку по номеру попытки с верхним лимитом. Без этого повторы превращаются в "долбежку" сервиса.

use std::time::Duration;

fn backoff_delay(attempt: u32, base: Duration, max: Duration) -> Option<Duration> {
    // attempt начинается с 1. Задержка растет экспоненциально: base * 2^(attempt-1).
    let factor = 2u32.saturating_pow(attempt.saturating_sub(1));
    let delay = base.saturating_mul(factor);
    if delay > max {
        Some(max)
    } else {
        Some(delay)
    }
}

pub fn demo() {
    println!("backoff:");
    let base = Duration::from_millis(100);
    let max = Duration::from_millis(800);

    let d1 = backoff_delay(1, base, max).expect("delay");
    let d2 = backoff_delay(2, base, max).expect("delay");
    let d3 = backoff_delay(3, base, max).expect("delay");
    let d4 = backoff_delay(4, base, max).expect("delay");
    let d5 = backoff_delay(5, base, max).expect("delay");

    println!("attempt 1: {:?}", d1);
    println!("attempt 2: {:?}", d2);
    println!("attempt 3: {:?}", d3);
    println!("attempt 4: {:?}", d4);
    println!("attempt 5: {:?}", d5);

    assert_eq!(d1, Duration::from_millis(100));
    assert_eq!(d2, Duration::from_millis(200));
    assert_eq!(d3, Duration::from_millis(400));
    assert_eq!(d4, Duration::from_millis(800));
    assert_eq!(d5, Duration::from_millis(800));
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
