// Composite - это дерево объектов, где лист и контейнер обрабатываются единообразно.
// Проблема: Проблема: клиенту неудобно отдельно обрабатывать одиночные объекты и группы.
// Решение: Решение: общий трейт `Component` позволяет вызывать операцию рекурсивно. Без этого в клиенте появляются проверки "лист или контейнер".

pub trait Component {
    fn operation(&self);
}

/// Лист - файл.
pub struct File {
    name: String,
}

impl File {
    pub fn new(name: &str) -> Self {
        File {
            name: name.to_string(),
        }
    }
}

impl Component for File {
    fn operation(&self) {
        println!("Файл: {}", self.name);
    }
}

/// Композит - папка.
pub struct Folder {
    name: String,
    children: Vec<Box<dyn Component>>,
}

impl Folder {
    pub fn new(name: &str) -> Self {
        Folder {
            name: name.to_string(),
            children: Vec::new(),
        }
    }

    pub fn add(&mut self, component: Box<dyn Component>) {
        self.children.push(component);
    }
}

impl Component for Folder {
    fn operation(&self) {
        println!("Папка: {}", self.name);
        for child in &self.children {
            child.operation();
        }
    }
}

/// Тест для паттерна Composite.
pub fn demo() {
    println!("composite demo:");
    let mut root = Folder::new("Корневая папка");
    let file1 = Box::new(File::new("file1.txt"));
    let file2 = Box::new(File::new("file2.txt"));

    let mut subfolder = Folder::new("Подпапка");
    let file3 = Box::new(File::new("file3.txt"));
    subfolder.add(file3);

    root.add(file1);
    root.add(file2);
    root.add(Box::new(subfolder));

    root.operation();
}


#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
