// Composite - это структурный паттерн дерева, где лист и контейнер обрабатываются единообразно.
// Проблема: клиенту неудобно отдельно обрабатывать одиночные объекты и группы.
// Решение: общий трейт `Component` позволяет вызывать операцию рекурсивно. Без этого в клиенте появляются проверки "лист или контейнер".

trait Component {
    fn render(&self, depth: usize, out: &mut Vec<String>);
}

struct File {
    name: String,
}

impl File {
    fn new(name: &str) -> Self {
        Self { name: name.to_string() }
    }
}

impl Component for File {
    fn render(&self, depth: usize, out: &mut Vec<String>) {
        out.push(format!("{}file:{}", "  ".repeat(depth), self.name));
    }
}

struct Folder {
    name: String,
    children: Vec<Box<dyn Component>>,
}

impl Folder {
    fn new(name: &str) -> Self {
        Self { name: name.to_string(), children: Vec::new() }
    }

    fn add(&mut self, component: Box<dyn Component>) {
        self.children.push(component);
    }
}

impl Component for Folder {
    fn render(&self, depth: usize, out: &mut Vec<String>) {
        out.push(format!("{}dir:{}", "  ".repeat(depth), self.name));
        for child in &self.children {
            child.render(depth + 1, out);
        }
    }
}

pub fn demo() {
    println!("composite:");
    let mut root = Folder::new("root");
    root.add(Box::new(File::new("file1.txt")));
    root.add(Box::new(File::new("file2.txt")));

    let mut sub = Folder::new("sub");
    sub.add(Box::new(File::new("file3.txt")));
    root.add(Box::new(sub));

    let mut lines = Vec::new();
    root.render(0, &mut lines);
    for line in &lines {
        println!("{line}");
    }

    assert_eq!(lines[0], "dir:root");
    assert_eq!(lines[1], "  file:file1.txt");
    assert_eq!(lines[3], "  dir:sub");
    assert_eq!(lines[4], "    file:file3.txt");
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
