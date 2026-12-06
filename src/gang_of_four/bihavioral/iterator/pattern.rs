// Iterator - это поведенческий паттерн последовательного обхода коллекции без раскрытия ее внутреннего устройства.
// Проблема: клиент, завязанный на индексы/внутреннюю структуру, ломается при смене хранения.
// Решение: даем отдельный объект-итератор с методом `next()`. Клиенту нужен только протокол обхода.

struct BookShelf {
    books: Vec<String>,
}

struct BookShelfIter<'a> {
    shelf: &'a BookShelf,
    index: usize,
}

impl BookShelf {
    fn new(books: Vec<String>) -> Self { Self { books } }
    fn iter(&self) -> BookShelfIter<'_> { BookShelfIter { shelf: self, index: 0 } }
}

impl<'a> Iterator for BookShelfIter<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.shelf.books.len() {
            let book = self.shelf.books[self.index].as_str();
            self.index += 1;
            Some(book)
        } else {
            None
        }
    }
}

pub fn demo() {
    println!("iterator:");
    let shelf = BookShelf::new(vec!["Rust".into(), "Patterns".into(), "Design".into()]);
    let mut names = Vec::new();
    for book in shelf.iter() {
        println!("book: {}", book);
        names.push(book.to_string());
    }
    assert_eq!(names, vec!["Rust", "Patterns", "Design"]);
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
