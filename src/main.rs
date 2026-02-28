use iced::widget::{Column, button, column, text};
use magic::{display, interact};

#[derive(Default)]
struct Counter {
    value: i64,
}

#[derive(Clone)]
enum Message {
    Increment,
    Decrement,
}

impl Counter {
    fn update(&mut self, messgae: Message) {
        match messgae {
            Message::Increment => {
                self.value += 1;
            }
            Message::Decrement => {
                self.value -= 1;
            }
        }
    }
    fn view(&self) -> Column<Message> {
        column![
            button("+").on_press(Message::Increment),
            text(self.value),
            button("-").on_press(Message::Decrement),
        ]
    }
}

fn main() {
    let mut counter = Counter::default();

    let interface = counter.view();

    display(&interface);
}

// #[test]
// fn it_counts_properly() {
//     let mut counter = Counter::default();
//
//     let interface = counter.view();
//
//     display(&interface);
// }
