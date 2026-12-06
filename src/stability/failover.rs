// Failover - это переключение на резервный сервис, когда основной не отвечает.
// Проблема: один источник может быть недоступен, и без запасного варианта система падает.
// Решение: пробуем сервисы по порядку и возвращаем первый успешный Result. Без этого ошибка primary стала бы фатальной.

pub struct Failover<T, E> {
    services: Vec<Box<dyn Fn() -> Result<T, E>>>,
}

impl<T, E> Failover<T, E> {
    fn new(services: Vec<Box<dyn Fn() -> Result<T, E>>>) -> Self {
        Failover { services }
    }

    fn call(&self) -> Result<T, E> {
        let mut last_error: Option<E> = None;
        for service in &self.services {
            match service() {
                Ok(result) => return Ok(result),
                Err(error) => last_error = Some(error),
            }
        }
        // Если список пуст, это ошибка конфигурации; в учебном примере предполагаем хотя бы один сервис.
        Err(last_error.expect("failover requires at least one service"))
    }
}

pub fn demo() {
    let failover: Failover<i32, &str> = Failover::new(vec![
        Box::new(|| {
            println!("primary: unavailable");
            Err("primary failed")
        }),
        Box::new(|| {
            println!("backup: ok");
            Ok(2)
        }),
    ]);

    let result = failover.call();
    println!("result: {:?}", result);
    assert_eq!(result, Ok(2));
}

#[cfg(test)]
mod tests {
    use super::{demo, Failover};

    #[test]
    fn demo_runs() {
        demo();
    }

    #[test]
    fn failover_returns_first_success() {
        let failover: Failover<i32, &str> =
            Failover::new(vec![Box::new(|| Ok(1)), Box::new(|| Ok(2))]);
        assert_eq!(failover.call(), Ok(1));
    }

    #[test]
    fn failover_returns_last_error_when_all_fail() {
        let failover: Failover<i32, &str> = Failover::new(vec![
            Box::new(|| Err("error1")),
            Box::new(|| Err("error2")),
        ]);
        assert_eq!(failover.call(), Err("error2"));
    }
}