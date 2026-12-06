// Timeout - это паттерн устойчивости: ограничение времени ожидания операции.
// Проблема: зависший вызов может блокировать поток/сценарий бесконечно.
// Решение: выполняем операцию с дедлайном и возвращаем ошибку по истечении времени. Без этого система будет ждать неизвестно сколько.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[derive(Debug, PartialEq)]
enum TimeoutError {
    Timeout,
}

fn run_with_timeout<T, F>(timeout: Duration, operation: F) -> Result<T, TimeoutError>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let value = operation();
        // Если приемник уже отвалился по таймауту, отправка просто игнорируется.
        let _ = tx.send(value);
    });

    match rx.recv_timeout(timeout) {
        Ok(value) => Ok(value),
        Err(_) => Err(TimeoutError::Timeout),
    }
}

pub fn demo() {
    println!("timeout:");
    let fast = run_with_timeout(Duration::from_millis(30), || {
        thread::sleep(Duration::from_millis(5));
        "ok"
    });
    println!("fast: {:?}", fast);
    assert_eq!(fast, Ok("ok"));

    let slow = run_with_timeout(Duration::from_millis(10), || {
        thread::sleep(Duration::from_millis(40));
        "late"
    });
    println!("slow: {:?}", slow);
    assert_eq!(slow, Err(TimeoutError::Timeout));
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
