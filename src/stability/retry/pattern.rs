// Retry - это паттерн устойчивости: повтор операции при временной ошибке.
// Проблема: внешние вызовы могут падать кратковременно, и один сбой не должен ломать весь сценарий.
// Решение: повторяем вызов с ограничением попыток и паузой. Без этого циклы повторов дублируются в каждом месте.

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
    println!("retry:");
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
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
