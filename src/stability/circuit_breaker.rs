// Circuit Breaker - это автоматический "предохранитель" для нестабильного внешнего сервиса.
// Проблема: когда сервис падает, повторные вызовы только тратят время и усиливают каскадный сбой.
// Решение: после N ошибок "размыкаем цепь" и быстро отказываем, затем даем пробный вызов на восстановление.
// Без этого клиент будет бесконечно бить в мертвый сервис.

use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, PartialEq)]
pub enum CircuitBreakerError<E> {
    CircuitOpen,
    ServiceError(E),
}

pub struct CircuitBreaker {
    failure_threshold: usize,
    recovery_timeout: Duration,
    failure_count: usize,
    last_failure_time: Option<Instant>,
    state: State,
}

impl CircuitBreaker {
    fn new(failure_threshold: usize, recovery_timeout: Duration) -> Self {
        CircuitBreaker {
            failure_threshold,
            recovery_timeout,
            failure_count: 0,
            last_failure_time: None,
            state: State::Closed,
        }
    }

    fn call<T, E, F>(&mut self, operation: F) -> Result<T, CircuitBreakerError<E>>
    where
        F: FnOnce() -> Result<T, E>,
    {
        if self.state == State::Open {
            let Some(last_time) = self.last_failure_time else {
                return Err(CircuitBreakerError::CircuitOpen);
            };
            if last_time.elapsed() < self.recovery_timeout {
                return Err(CircuitBreakerError::CircuitOpen);
            }
            // Таймаут прошел: даем один пробный вызов.
            self.state = State::HalfOpen;
        }

        match operation() {
            Ok(result) => {
                self.failure_count = 0;
                self.state = State::Closed;
                Ok(result)
            }
            Err(error) => {
                self.failure_count += 1;
                self.last_failure_time = Some(Instant::now());
                if self.state == State::HalfOpen || self.failure_count >= self.failure_threshold {
                    self.state = State::Open;
                }
                Err(CircuitBreakerError::ServiceError(error))
            }
        }
    }
}

pub fn demo() {
    let mut breaker = CircuitBreaker::new(2, Duration::from_millis(30));

    let first: Result<(), CircuitBreakerError<&str>> = breaker.call(|| Err("service down"));
    let second: Result<(), CircuitBreakerError<&str>> = breaker.call(|| Err("service down"));
    println!("first failure: {:?}", first);
    println!("second failure/open: {:?}", second);

    let blocked: Result<i32, CircuitBreakerError<&str>> = breaker.call(|| Ok(42));
    println!("blocked while open: {:?}", blocked);
    assert_eq!(blocked, Err(CircuitBreakerError::CircuitOpen));

    std::thread::sleep(Duration::from_millis(40));
    let recovered: Result<i32, CircuitBreakerError<&str>> = breaker.call(|| Ok(42));
    println!("recovered: {:?}", recovered);
    assert_eq!(recovered, Ok(42));
}

#[cfg(test)]
mod tests {
    use super::{demo, CircuitBreaker, CircuitBreakerError, State};
    use std::time::Duration;

    #[test]
    fn demo_runs() {
        demo();
    }

    #[test]
    fn opens_after_threshold() {
        let mut breaker = CircuitBreaker::new(2, Duration::from_secs(1));
        let _: Result<(), CircuitBreakerError<&str>> = breaker.call(|| Err("e1"));
        let _: Result<(), CircuitBreakerError<&str>> = breaker.call(|| Err("e2"));
        assert_eq!(breaker.state, State::Open);
    }

    #[test]
    fn half_open_failure_keeps_open() {
        let mut breaker = CircuitBreaker::new(1, Duration::from_millis(10));
        let _: Result<(), CircuitBreakerError<&str>> = breaker.call(|| Err("e1"));
        std::thread::sleep(Duration::from_millis(15));
        let result: Result<(), CircuitBreakerError<&str>> = breaker.call(|| Err("e2"));
        assert_eq!(result, Err(CircuitBreakerError::ServiceError("e2")));
        assert_eq!(breaker.state, State::Open);
    }
}
