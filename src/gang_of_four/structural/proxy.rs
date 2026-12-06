// Proxy - это заместитель объекта, который контролирует доступ к реальному объекту.
// Проблема: Проблема: реальный объект может быть дорогим/удаленным, и его не стоит создавать или вызывать напрямую без контроля.
// Решение: Решение: прокси реализует тот же трейт и решает, когда создать/вызвать реальный объект (лениво, с проверками). Без этого клиент сам управляет сложной логикой доступа.

use std::cell::RefCell;

/// Трейт для изображения.
pub trait Image {
    fn display(&self);
}

/// Реальное изображение, которое загружается из файла.
pub struct RealImage {
    filename: String,
}

impl RealImage {
    pub fn new(filename: &str) -> Self {
        let image = RealImage {
            filename: filename.to_string(),
        };
        image.load_from_disk();
        image
    }

    fn load_from_disk(&self) {
        println!("Загрузка изображения '{}' из диска", self.filename);
    }
}

impl Image for RealImage {
    fn display(&self) {
        println!("Отображение изображения '{}'", self.filename);
    }
}

/// Прокси-изображение, которое загружает реальное изображение лениво.
pub struct ProxyImage {
    filename: String,
    real_image: RefCell<Option<RealImage>>,
}

impl ProxyImage {
    pub fn new(filename: &str) -> Self {
        ProxyImage {
            filename: filename.to_string(),
            real_image: RefCell::new(None),
        }
    }
}

impl Image for ProxyImage {
    fn display(&self) {
        if self.real_image.borrow().is_none() {
            *self.real_image.borrow_mut() = Some(RealImage::new(&self.filename));
        }
        self.real_image.borrow().as_ref().unwrap().display();
    }
}

/// Тест для паттерна Proxy.
pub fn demo() {
    println!("proxy demo:");
    let image = ProxyImage::new("photo.jpg");

    // Первое отображение - загрузка и отображение
    image.display();
    // Второе отображение - только отображение, без загрузки
    image.display();
}


#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
