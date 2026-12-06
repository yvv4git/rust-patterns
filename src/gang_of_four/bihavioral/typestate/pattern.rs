// Typestate - это поведенческий прием: допустимые состояния объекта кодируются типами.
// Проблема: неверный порядок вызовов (писать в закрытый файл) обычно ловится только в рантайме.
// Решение: методы потребляют одно состояние и возвращают другое. Неверный переход не компилируется.

struct FileClosed { path: String }
struct FileOpen { path: String, content: String }

impl FileClosed {
    fn open(self) -> FileOpen {
        println!("open: {}", self.path);
        FileOpen { path: self.path, content: String::new() }
    }
}

impl FileOpen {
    fn write(&mut self, text: &str) {
        self.content.push_str(text);
        println!("write: {}", text);
    }
    fn close(self) -> FileClosed {
        println!("close: {}", self.path);
        FileClosed { path: self.path }
    }
    fn content(&self) -> &str { &self.content }
}

pub fn demo() {
    println!("typestate:");
    let file = FileClosed { path: "example.txt".into() };
    let mut file = file.open();
    file.write("Hello");
    file.write(", Rust");
    assert_eq!(file.content(), "Hello, Rust");
    let _closed = file.close();
    // _closed.write("nope"); // не скомпилируется: у FileClosed нет write()
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
