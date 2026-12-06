// Proxy - это структурный паттерн-заместитель, контролирующий доступ к реальному объекту.
// Проблема: реальный объект может быть дорогим, и его не стоит создавать или вызывать без контроля.
// Решение: прокси реализует тот же трейт и решает, когда создать/вызвать реальный объект. Без этого клиент сам управляет дорогой логикой доступа.

use std::cell::RefCell;

trait Image {
    fn display(&self) -> String;
}

struct RealImage {
    filename: String,
}

impl RealImage {
    fn new(filename: &str) -> Self {
        println!("loading {filename} from disk");
        Self { filename: filename.to_string() }
    }
}

impl Image for RealImage {
    fn display(&self) -> String {
        format!("show:{}", self.filename)
    }
}

struct ProxyImage {
    filename: String,
    real_image: RefCell<Option<RealImage>>,
}

impl ProxyImage {
    fn new(filename: &str) -> Self {
        Self { filename: filename.to_string(), real_image: RefCell::new(None) }
    }

    fn is_loaded(&self) -> bool {
        self.real_image.borrow().is_some()
    }
}

impl Image for ProxyImage {
    fn display(&self) -> String {
        // Ленивая загрузка: реальный объект создается только при первом вызове.
        if self.real_image.borrow().is_none() {
            *self.real_image.borrow_mut() = Some(RealImage::new(&self.filename));
        }
        self.real_image.borrow().as_ref().expect("image loaded").display()
    }
}

pub fn demo() {
    println!("proxy:");
    let image = ProxyImage::new("photo.jpg");
    assert!(!image.is_loaded());
    let first = image.display();
    let second = image.display();
    println!("{first}");
    println!("{second}");
    assert_eq!(first, "show:photo.jpg");
    assert_eq!(second, "show:photo.jpg");
    assert!(image.is_loaded());
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
