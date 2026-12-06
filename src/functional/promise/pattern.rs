// Promise (в этом примере) - это функциональный объект-результат отложенной операции с состояниями.
// Проблема: нужно единообразно передавать успех/ошибку и строить цепочки обработки без ручных проверок на каждом шаге.
// Решение: храним состояние в enum и даем `then`/`catch` для композиции шагов. Без этого обработка ошибок и состояний размазывается по коду.

use std::fmt;

#[derive(Debug, Clone)]
pub enum Promise<T, E> {
    Pending,
    Fulfilled(T),
    Rejected(E),
}

impl<T, E> Promise<T, E> {
    pub fn new() -> Self {
        Promise::Pending
    }

    pub fn resolve(self, value: T) -> Self {
        Promise::Fulfilled(value)
    }

    pub fn reject(self, error: E) -> Self {
        Promise::Rejected(error)
    }

    pub fn then<U, F>(self, f: F) -> Promise<U, E>
    where
        F: Fn(T) -> U,
    {
        match self {
            Promise::Fulfilled(value) => Promise::Fulfilled(f(value)),
            Promise::Rejected(error) => Promise::Rejected(error),
            Promise::Pending => Promise::Pending,
        }
    }

    pub fn catch<F>(self, f: F) -> Promise<T, E>
    where
        F: Fn(E) -> T,
    {
        match self {
            Promise::Rejected(error) => Promise::Fulfilled(f(error)),
            other => other,
        }
    }

    pub fn is_fulfilled(&self) -> bool {
        matches!(self, Promise::Fulfilled(_))
    }

    pub fn is_rejected(&self) -> bool {
        matches!(self, Promise::Rejected(_))
    }
}

impl<T: fmt::Display, E: fmt::Display> fmt::Display for Promise<T, E> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Promise::Pending => write!(f, "Promise: Pending"),
            Promise::Fulfilled(value) => write!(f, "Promise: Fulfilled({})", value),
            Promise::Rejected(error) => write!(f, "Promise: Rejected({})", error),
        }
    }
}

pub fn demo() {
    println!("promise:");
    let promise = Promise::<i32, &str>::new().resolve(42).then(|x| x * 2);
    assert!(promise.is_fulfilled());
    println!("{}", promise);

    let chained = Promise::<i32, &str>::new().resolve(10).then(|x| x + 5).then(|x| x * 3);
    match chained {
        Promise::Fulfilled(value) => assert_eq!(value, 45),
        _ => panic!("Expected fulfilled"),
    }

    let rejected: Promise<i32, &str> = Promise::<i32, &str>::new().reject("Error occurred");
    assert!(rejected.is_rejected());

    let recovered = rejected.catch(|_| 0);
    assert!(recovered.is_fulfilled());
    match recovered {
        Promise::Fulfilled(value) => assert_eq!(value, 0),
        _ => panic!("Expected fulfilled after catch"),
    }
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
