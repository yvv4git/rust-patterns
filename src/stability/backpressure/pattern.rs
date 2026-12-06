// Backpressure - это паттерн устойчивости: замедление производителя, когда потребитель не успевает.
// Проблема: быстрый источник переполняет очередь и память.
// Решение: ограничиваем буфер и сигнализируем о перегрузке. Без этого система деградирует под всплеском нагрузки.

use std::collections::VecDeque;

struct BackpressureQueue<T> {
    buffer: VecDeque<T>,
    capacity: usize,
}

impl<T> BackpressureQueue<T> {
    fn new(capacity: usize) -> Self {
        Self { buffer: VecDeque::new(), capacity }
    }

    fn send(&mut self, item: T) -> bool {
        // Если буфер заполнен, возвращаем false - это сигнал "замедлись".
        if self.buffer.len() >= self.capacity {
            return false;
        }
        self.buffer.push_back(item);
        true
    }

    fn recv(&mut self) -> Option<T> {
        self.buffer.pop_front()
    }

    fn is_overloaded(&self) -> bool {
        self.buffer.len() > self.capacity / 2
    }
}

pub fn demo() {
    println!("backpressure:");
    let mut queue = BackpressureQueue::new(4);
    let mut accepted = 0;
    let mut rejected = 0;

    for value in 0..6 {
        if queue.send(value) {
            accepted += 1;
            println!("sent {value}");
        } else {
            rejected += 1;
            println!("rejected {value} (slow down)");
        }
    }

    println!("overloaded after burst: {}", queue.is_overloaded());
    let first = queue.recv();
    println!("processed: {:?}", first);

    assert_eq!(accepted, 4);
    assert_eq!(rejected, 2);
    assert_eq!(first, Some(0));
    assert!(queue.send(99));
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
