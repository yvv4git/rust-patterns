// Facade - это структурный паттерн, дающий простой интерфейс поверх сложной подсистемы.
// Проблема: клиенту приходится знать порядок вызовов и детали многих компонентов.
// Решение: фасад собирает сценарий в одном методе. Без этого клиентский код шумный и легко ошибиться в последовательности.

struct Amplifier;
struct DvdPlayer;
struct Projector;
struct Screen;
struct Lights;

impl Amplifier {
    fn on(&self) -> &'static str { "amp:on" }
    fn off(&self) -> &'static str { "amp:off" }
}

impl DvdPlayer {
    fn play(&self, movie: &str) -> String { format!("dvd:play:{movie}") }
    fn stop(&self) -> &'static str { "dvd:stop" }
}

impl Projector {
    fn on(&self) -> &'static str { "projector:on" }
    fn off(&self) -> &'static str { "projector:off" }
}

impl Screen {
    fn down(&self) -> &'static str { "screen:down" }
    fn up(&self) -> &'static str { "screen:up" }
}

impl Lights {
    fn dim(&self) -> &'static str { "lights:dim" }
    fn on(&self) -> &'static str { "lights:on" }
}

struct HomeTheaterFacade {
    amp: Amplifier,
    dvd: DvdPlayer,
    projector: Projector,
    screen: Screen,
    lights: Lights,
}

impl HomeTheaterFacade {
    fn new() -> Self {
        Self { amp: Amplifier, dvd: DvdPlayer, projector: Projector, screen: Screen, lights: Lights }
    }

    fn watch_movie(&self, movie: &str) -> Vec<String> {
        // Один простой метод скрывает координацию подсистем.
        vec![
            self.lights.dim().to_string(),
            self.screen.down().to_string(),
            self.projector.on().to_string(),
            self.amp.on().to_string(),
            self.dvd.play(movie),
        ]
    }

    fn end_movie(&self) -> Vec<String> {
        vec![
            self.dvd.stop().to_string(),
            self.amp.off().to_string(),
            self.projector.off().to_string(),
            self.screen.up().to_string(),
            self.lights.on().to_string(),
        ]
    }
}

pub fn demo() {
    println!("facade:");
    let theater = HomeTheaterFacade::new();
    let start = theater.watch_movie("Interstellar");
    let end = theater.end_movie();
    println!("{:?}", start);
    println!("{:?}", end);

    assert_eq!(start.first().map(String::as_str), Some("lights:dim"));
    assert_eq!(start.last().map(String::as_str), Some("dvd:play:Interstellar"));
    assert_eq!(end.last().map(String::as_str), Some("lights:on"));
}

#[cfg(test)]
mod tests {
    use super::demo;

    #[test]
    fn demo_runs() {
        demo();
    }
}
