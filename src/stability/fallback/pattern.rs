// Fallback - это паттерн устойчивости: переход на запасной вариант при ошибке основного.
// Проблема: основной источник может быть недоступен, но ответ все равно нужен.
// Решение: при Err от primary вызываем fallback. Без этого пользователь получит ошибку вместо деградированного, но полезного результата.

fn fetch_primary() -> Result<String, &'static str> {
    Err("primary unavailable")
}

fn fetch_fallback() -> Result<String, &'static str> {
    Ok("value from cache".to_string())
}

fn get_data() -> Result<String, &'static str> {
    match fetch_primary() {
        Ok(value) => Ok(value),
        Err(_) => fetch_fallback(),
    }
}

pub fn demo() {
    println!("fallback:");
    let value = get_data();
    println!("result: {:?}", value);
    assert_eq!(value, Ok("value from cache".to_string()));
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
