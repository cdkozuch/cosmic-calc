use crate::engine::{evaluate, format_number, HistoryEntry};
use cosmic::app::{Core, Task};
use cosmic::iced::event::{self, Status};
use cosmic::iced::keyboard::{self, Key};
use cosmic::iced::{Alignment, Event, Length, Subscription};
use cosmic::widget::{self, button, column, container, row, scrollable, text};
use cosmic::{Application, Element};

const MAX_EXPR_LEN: usize = 256;
const MAX_HISTORY_LEN: usize = 100;

pub struct CalculatorApp {
    core: Core,
    expression: String,
    display: String,
    error: Option<String>,
    just_evaluated: bool,
    show_history: bool,
    history: Vec<HistoryEntry>,
}

#[derive(Debug, Clone)]
pub enum Message {
    InputChar(char),
    InputOperator(&'static str),
    Backspace,
    Clear,
    Negate,
    Square,
    Evaluate,
    ToggleHistory,
    UseHistory(usize),
    ClearHistory,
}

impl Application for CalculatorApp {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.cosmic_calc.CosmicCalc";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let app = Self {
            core,
            expression: String::new(),
            display: "0".to_string(),
            error: None,
            just_evaluated: false,
            show_history: false,
            history: Vec::new(),
        };
        (app, Task::none())
    }

    fn header_start(&self) -> Vec<Element<'_, Self::Message>> {
        let label = if self.show_history { "Keypad" } else { "History" };
        vec![button::text(label).on_press(Message::ToggleHistory).into()]
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        event::listen_with(|event, status, _id| {
            if status == Status::Captured {
                return None;
            }
            let Event::Keyboard(keyboard::Event::KeyPressed { modified_key, .. }) = event else {
                return None;
            };
            match modified_key {
                Key::Character(c) => match c.as_str() {
                    "0" => Some(Message::InputChar('0')),
                    "1" => Some(Message::InputChar('1')),
                    "2" => Some(Message::InputChar('2')),
                    "3" => Some(Message::InputChar('3')),
                    "4" => Some(Message::InputChar('4')),
                    "5" => Some(Message::InputChar('5')),
                    "6" => Some(Message::InputChar('6')),
                    "7" => Some(Message::InputChar('7')),
                    "8" => Some(Message::InputChar('8')),
                    "9" => Some(Message::InputChar('9')),
                    "." => Some(Message::InputChar('.')),
                    "(" => Some(Message::InputChar('(')),
                    ")" => Some(Message::InputChar(')')),
                    "+" => Some(Message::InputOperator("+")),
                    "-" => Some(Message::InputOperator("−")),
                    "*" => Some(Message::InputOperator("×")),
                    "/" => Some(Message::InputOperator("÷")),
                    "%" => Some(Message::InputOperator("%")),
                    "^" => Some(Message::InputOperator("^")),
                    "=" => Some(Message::Evaluate),
                    _ => None,
                },
                Key::Named(keyboard::key::Named::Enter) => Some(Message::Evaluate),
                Key::Named(keyboard::key::Named::Backspace) => Some(Message::Backspace),
                Key::Named(keyboard::key::Named::Escape) => Some(Message::Clear),
                _ => None,
            }
        })
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        self.error = None;
        match message {
            Message::InputChar(ch) => {
                if self.just_evaluated {
                    self.expression.clear();
                    self.just_evaluated = false;
                }
                if self.expression.chars().count() < MAX_EXPR_LEN {
                    self.expression.push(ch);
                    self.sync_display();
                } else {
                    self.error = Some("Expression too long".to_string());
                }
            }
            Message::InputOperator(op) => {
                if self.just_evaluated {
                    self.just_evaluated = false;
                }
                let needed = if self.expression.is_empty() && op != "−" && op != "√" {
                    1 + op.chars().count()
                } else {
                    op.chars().count()
                };
                if self.expression.chars().count() + needed <= MAX_EXPR_LEN {
                    if self.expression.is_empty() && op != "−" && op != "√" {
                        self.expression.push('0');
                    }
                    self.expression.push_str(op);
                    self.sync_display();
                } else {
                    self.error = Some("Expression too long".to_string());
                }
            }
            Message::Backspace => {
                if self.just_evaluated {
                    self.expression.clear();
                    self.just_evaluated = false;
                } else {
                    self.expression.pop();
                }
                self.sync_display();
            }
            Message::Clear => {
                self.expression.clear();
                self.display = "0".to_string();
                self.just_evaluated = false;
            }
            Message::Negate => {
                if self.expression.starts_with("−(") && self.expression.ends_with(')') {
                    let inner = &self.expression["−(".len()..self.expression.len() - 1];
                    self.expression = inner.to_string();
                    self.sync_display();
                } else if !self.expression.is_empty() {
                    if self.expression.chars().count() + 3 <= MAX_EXPR_LEN {
                        self.expression = format!("−({})", self.expression);
                        self.sync_display();
                    } else {
                        self.error = Some("Expression too long".to_string());
                    }
                }
            }
            Message::Square => {
                if !self.expression.is_empty() {
                    if self.expression.chars().count() + 4 <= MAX_EXPR_LEN {
                        self.expression = format!("({})^2", self.expression);
                        self.evaluate_current();
                    } else {
                        self.error = Some("Expression too long".to_string());
                    }
                }
            }
            Message::Evaluate => {
                self.evaluate_current();
            }
            Message::ToggleHistory => {
                self.show_history = !self.show_history;
            }
            Message::UseHistory(idx) => {
                if let Some(entry) = self.history.get(idx) {
                    self.expression = entry.result.clone();
                    self.display = entry.result.clone();
                    self.just_evaluated = false;
                    self.show_history = false;
                }
            }
            Message::ClearHistory => {
                self.history.clear();
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let spacing = cosmic::theme::active().cosmic().spacing;

        let expr_line = text(if self.expression.is_empty() {
            " "
        } else {
            &self.expression
        })
        .size(16);

        let main_line = text(if let Some(err) = &self.error {
            err.as_str()
        } else {
            self.display.as_str()
        })
        .size(36);

        let display_box = container(
            column(vec![
                container(expr_line)
                    .width(Length::Fill)
                    .align_x(Alignment::End)
                    .into(),
                container(main_line)
                    .width(Length::Fill)
                    .align_x(Alignment::End)
                    .into(),
            ])
            .spacing(spacing.space_xxs),
        )
        .padding(spacing.space_s)
        .width(Length::Fill)
        .class(cosmic::style::Container::Card);

        let body: Element<'_, Self::Message> = if self.show_history {
            let mut items: Vec<Element<'_, Self::Message>> = Vec::new();
            if self.history.is_empty() {
                items.push(
                    container(text("No calculations yet").size(14))
                        .padding(spacing.space_m)
                        .width(Length::Fill)
                        .align_x(Alignment::Center)
                        .into(),
                );
            } else {
                for (idx, item) in self.history.iter().enumerate().rev() {
                    let row_btn = button::standard(format!("{} = {}", item.expression, item.result))
                        .width(Length::Fill)
                        .on_press(Message::UseHistory(idx));
                    items.push(row_btn.into());
                }
                items.push(
                    button::destructive("Clear History")
                        .width(Length::Fill)
                        .on_press(Message::ClearHistory)
                        .into(),
                );
            }
            let list = column(items).spacing(spacing.space_xs).width(Length::Fill);
            scrollable(list).height(Length::Fill).into()
        } else {
            let keypad = column(vec![
                self.btn_row([
                    ("(", Message::InputChar('('), BtnKind::Secondary),
                    (")", Message::InputChar(')'), BtnKind::Secondary),
                    ("√", Message::InputOperator("√"), BtnKind::Secondary),
                    ("⌫", Message::Backspace, BtnKind::Secondary),
                ]),
                self.btn_row([
                    ("C", Message::Clear, BtnKind::Secondary),
                    ("x²", Message::Square, BtnKind::Secondary),
                    ("%", Message::InputOperator("%"), BtnKind::Secondary),
                    ("÷", Message::InputOperator("÷"), BtnKind::Operator),
                ]),
                self.btn_row([
                    ("7", Message::InputChar('7'), BtnKind::Digit),
                    ("8", Message::InputChar('8'), BtnKind::Digit),
                    ("9", Message::InputChar('9'), BtnKind::Digit),
                    ("×", Message::InputOperator("×"), BtnKind::Operator),
                ]),
                self.btn_row([
                    ("4", Message::InputChar('4'), BtnKind::Digit),
                    ("5", Message::InputChar('5'), BtnKind::Digit),
                    ("6", Message::InputChar('6'), BtnKind::Digit),
                    ("−", Message::InputOperator("−"), BtnKind::Operator),
                ]),
                self.btn_row([
                    ("1", Message::InputChar('1'), BtnKind::Digit),
                    ("2", Message::InputChar('2'), BtnKind::Digit),
                    ("3", Message::InputChar('3'), BtnKind::Digit),
                    ("+", Message::InputOperator("+"), BtnKind::Operator),
                ]),
                self.btn_row([
                    ("±", Message::Negate, BtnKind::Digit),
                    ("0", Message::InputChar('0'), BtnKind::Digit),
                    (".", Message::InputChar('.'), BtnKind::Digit),
                    ("=", Message::Evaluate, BtnKind::Equals),
                ]),
            ])
            .spacing(spacing.space_xs)
            .height(Length::Fill);

            keypad.into()
        };

        widget::layer_container(
            column(vec![display_box.into(), body])
                .spacing(spacing.space_s)
                .padding(spacing.space_s)
                .height(Length::Fill)
                .width(Length::Fill),
        )
        .into()
    }
}

#[derive(Clone, Copy)]
enum BtnKind {
    Digit,
    Secondary,
    Operator,
    Equals,
}

impl CalculatorApp {
    fn sync_display(&mut self) {
        if self.expression.is_empty() {
            self.display = "0".to_string();
        } else {
            self.display = self.expression.clone();
        }
    }

    fn evaluate_current(&mut self) {
        if self.expression.is_empty() {
            return;
        }
        match evaluate(&self.expression) {
            Ok(val) => {
                let formatted = format_number(val);
                if self.history.len() >= MAX_HISTORY_LEN {
                    self.history.remove(0);
                }
                self.history.push(HistoryEntry {
                    expression: self.expression.clone(),
                    result: formatted.clone(),
                });
                self.display = formatted.clone();
                self.expression = formatted;
                self.just_evaluated = true;
            }
            Err(err) => {
                self.error = Some(err.to_string());
            }
        }
    }

    fn btn_row<'a>(&self, specs: [(&'a str, Message, BtnKind); 4]) -> Element<'a, Message> {
        let spacing = cosmic::theme::active().cosmic().spacing;
        let buttons: Vec<Element<'a, Message>> = specs
            .into_iter()
            .map(|(label, msg, kind)| {
                let btn = match kind {
                    BtnKind::Equals => button::suggested(label),
                    BtnKind::Operator | BtnKind::Secondary => button::standard(label),
                    BtnKind::Digit => button::text(label),
                }
                .width(Length::Fill)
                .height(Length::Fill)
                .on_press(msg);
                btn.into()
            })
            .collect();
        row(buttons)
            .spacing(spacing.space_xs)
            .height(Length::Fill)
            .into()
    }
}
