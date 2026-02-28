use iced::widget::{Column, button, column, text};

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
                if self.value > 0 {
                    self.value -= 1;
                }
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

fn main() -> iced::Result {
    iced::run(Counter::update, Counter::view)
}

// #[test]
// fn it_counts_properly() {
//     let mut counter = Counter::default();
//
//     let interface = counter.view();
//
//     display(&interface);
// }
