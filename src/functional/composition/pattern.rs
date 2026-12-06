// Composition - это функциональный прием объединения маленьких функций в одну цепочку преобразований.
// Проблема: пошаговая обработка данных превращается в временные переменные и дублирующий код.
// Решение: собираем функции через `compose`/`pipe`, получая один понятный конвейер. Без этого каждое новое преобразование приходится вручную "проклеивать".

pub fn compose<A, B, C, F, G>(f: F, g: G) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |x| g(f(x))
}

pub fn compose3<A, B, C, D, F, G, H>(f: F, g: G, h: H) -> impl Fn(A) -> D
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
    H: Fn(C) -> D,
{
    move |x| h(g(f(x)))
}

pub fn pipe<A, B, C, F, G>(f: F, g: G) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |x| g(f(x))
}

pub fn demo() {
    println!("composition:");
    let add_one = |x: i32| x + 1;
    let multiply_two = |x: i32| x * 2;
    let to_string = |x: i32| format!("Result: {}", x);

    let composed = compose(add_one, multiply_two);
    assert_eq!(composed(3), 8);

    let composed3 = compose3(add_one, multiply_two, to_string);
    assert_eq!(composed3(3), "Result: 8");

    let piped = pipe(add_one, multiply_two);
    assert_eq!(piped(3), 8);

    let square = |x: i32| x * x;
    let negate = |x: i32| -x;
    let double = |x: i32| x * 2;
    let complex = compose3(square, negate, double);
    assert_eq!(complex(3), -18);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
