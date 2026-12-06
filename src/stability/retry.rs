// Retry - это паттерн повтора операции при временной ошибке.
// Проблема: сетевые/внешние вызовы могут падать кратковременно, и один сбой не должен ломать весь сценарий.
// Решение: повторяем вызов с ограничением попыток и паузой. Без этого придется вручную дублировать циклы повторов в каждом месте.

use std::thread;
use std::time::Duration;

fn retry<T, E, F>(mut operation: F, max_attempts: usize, delay: Duration) -> Result<T, E>
where
    F: FnMut() -> Result<T, E>,
{
    let mut attempt = 1;
    loop {
        match operation() {
            Ok(result) => return Ok(result),
            Err(error) => {
                // Если попытки кончились, возвращаем Err(E) как есть (ошибка владением уходит вызывающему).
                if attempt >= max_attempts {
                    return Err(error);
                }
                attempt += 1;
                thread::sleep(delay);
            }
        }
    }
}

pub fn demo() {
    let mut call_count = 0;
    let result = retry(
        || {
            call_count += 1;
            println!("attempt {}", call_count);
            if call_count < 3 {
                Err("temporary error")
            } else {
                Ok(42)
            }
        },
        5,
        Duration::from_millis(1),
    );

    println!("result: {:?}", result);
    assert_eq!(result, Ok(42));
    assert_eq!(call_count, 3);
}

#[cfg(test)]
mod tests {
    use super::{demo, retry};
    use std::time::Duration;

    #[test]
    fn demo_runs() {
        demo();
    }

    #[test]
    fn retry_returns_error_when_attempts_exhausted() {
        let mut call_count = 0;
        let result: Result<i32, &str> = retry(
            || {
                call_count += 1;
                Err("persistent error")
            },
            3,
            Duration::from_millis(1),
        );

        assert_eq!(result, Err("persistent error"));
        assert_eq!(call_count, 3);
    }
}
