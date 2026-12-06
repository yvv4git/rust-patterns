// Strategy - это поведенческий паттерн выбора алгоритма через общий интерфейс.
// Проблема: если алгоритм вшит в клиентский код, смена поведения превращается в правку условий и дублирование.
// Решение: клиент работает с трейтом `SortStrategy`, а конкретная стратегия передается снаружи. Без этого клиент жестко связан с реализацией.

trait SortStrategy {
    fn sort(&self, data: &mut [i32]);
}

struct AscendingSort;
struct DescendingSort;

impl SortStrategy for AscendingSort {
    fn sort(&self, data: &mut [i32]) {
        data.sort();
    }
}

impl SortStrategy for DescendingSort {
    fn sort(&self, data: &mut [i32]) {
        data.sort_by(|a, b| b.cmp(a));
    }
}

struct Sorter {
    strategy: Box<dyn SortStrategy>,
}

impl Sorter {
    fn new(strategy: Box<dyn SortStrategy>) -> Self {
        Self { strategy }
    }

    fn set_strategy(&mut self, strategy: Box<dyn SortStrategy>) {
        self.strategy = strategy;
    }

    fn sort(&self, data: &mut [i32]) {
        // Делегирование: Sorter не знает, как сортировать, он знает только контракт трейта.
        self.strategy.sort(data);
    }
}

pub fn demo() {
    println!("strategy:");
    let mut numbers = vec![3, 1, 4, 1, 5, 9];

    let mut sorter = Sorter::new(Box::new(AscendingSort));
    sorter.sort(&mut numbers);
    println!("ascending: {:?}", numbers);
    assert_eq!(numbers, vec![1, 1, 3, 4, 5, 9]);

    sorter.set_strategy(Box::new(DescendingSort));
    sorter.sort(&mut numbers);
    println!("descending: {:?}", numbers);
    assert_eq!(numbers, vec![9, 5, 4, 3, 1, 1]);
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
