// Failover - это паттерн устойчивости: переключение на резервный сервис при ошибке основного.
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
        Err(last_error.expect("failover requires at least one service"))
    }
}

pub fn demo() {
    println!("failover:");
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
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
