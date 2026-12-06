// Graceful degradation - это паттерн устойчивости: упрощение функционала при частичной недоступности.
// Проблема: если необязательная зависимость сломалась, не должна падать вся система.
// Решение: возвращаем базовый ответ и отключаем опциональную часть. Без этого вторичная функция ломает основной сценарий.

fn get_recommendations() -> Result<Vec<String>, &'static str> {
    Err("recommendation service down")
}

fn load_page() -> (String, Vec<String>) {
    let content = "product page".to_string();
    // Рекомендации необязательны: при ошибке деградируем до пустого списка.
    let recommendations = match get_recommendations() {
        Ok(items) => items,
        Err(_) => Vec::new(),
    };
    (content, recommendations)
}

pub fn demo() {
    println!("graceful degradation:");
    let (content, recommendations) = load_page();
    println!("content: {content}");
    println!("recommendations count: {}", recommendations.len());

    assert_eq!(content, "product page");
    assert!(recommendations.is_empty());
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
