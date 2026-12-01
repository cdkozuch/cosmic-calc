mod app;
mod engine;

use cosmic::iced::Size;

fn main() -> cosmic::iced::Result {
    let settings = cosmic::app::Settings::default()
        .size(Size::new(360.0, 560.0))
        .size_limits(
            cosmic::iced::Limits::NONE
                .min_width(300.0)
                .min_height(460.0),
        );

    cosmic::app::run::<app::CalculatorApp>(settings, ())
}
