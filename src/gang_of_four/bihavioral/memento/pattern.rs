// Memento - это поведенческий паттерн снимка состояния для отката.
// Проблема: нужен undo, но прямое копирование внутренних полей снаружи ломает инкапсуляцию.
// Решение: originator сам создает снимок и сам восстанавливает состояние.

#[derive(Clone)]
struct EditorState {
    content: String,
}

struct TextEditor {
    content: String,
}

impl TextEditor {
    fn new() -> Self { Self { content: String::new() } }
    fn write(&mut self, text: &str) {
        self.content.push_str(text);
        println!("content: {}", self.content);
    }
    fn save(&self) -> EditorState { EditorState { content: self.content.clone() } }
    fn restore(&mut self, state: EditorState) { self.content = state.content; }
    fn content(&self) -> &str { &self.content }
}

pub fn demo() {
    println!("memento:");
    let mut editor = TextEditor::new();
    let mut history: Vec<EditorState> = Vec::new();

    editor.write("Hello");
    history.push(editor.save());
    editor.write(", world");
    println!("before undo: {}", editor.content());

    if let Some(state) = history.pop() {
        editor.restore(state);
    }
    println!("after undo: {}", editor.content());
    assert_eq!(editor.content(), "Hello");
}

#[cfg(test)]
mod tests { use super::demo; #[test] fn demo_runs() { demo(); } }
