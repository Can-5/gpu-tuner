//! Karanlık tema için iced tema özelleştirmesi.

use iced::widget::text_input;
use iced::Theme;

pub struct GpuTunerTheme;

impl GpuTunerTheme {
    pub fn dark() -> Theme {
        Theme::custom(
            String::from("gpu-tuner-dark"),
            iced::theme::Palette {
                background: iced::Color::from_rgb(0.09, 0.09, 0.11),
                text: iced::Color::from_rgb(0.95, 0.95, 0.95),
                primary: iced::Color::from_rgb(0.40, 0.65, 1.0), // hafif mavi vurgu
                success: iced::Color::from_rgb(0.30, 0.80, 0.40),
                danger: iced::Color::from_rgb(1.0, 0.30, 0.30),
            },
        )
    }

    pub fn light() -> Theme {
        Theme::custom(
            String::from("gpu-tuner-light"),
            iced::theme::Palette {
                background: iced::Color::from_rgb(0.95, 0.95, 0.97),
                text: iced::Color::from_rgb(0.10, 0.10, 0.12),
                primary: iced::Color::from_rgb(0.10, 0.45, 0.80),
                success: iced::Color::from_rgb(0.20, 0.60, 0.30),
                danger: iced::Color::from_rgb(0.80, 0.20, 0.20),
            },
        )
    }

    pub fn input_style() -> text_input::Style {
        text_input::Style {
            background: iced::Color::from_rgb(0.13, 0.13, 0.16).into(),
            border: iced::border!(
                1.0,
                iced::Color::from_rgb(0.30, 0.30, 0.35),
                4.0
            ),
            icon: iced::Color::from_rgb(0.70, 0.70, 0.75),
            text: iced::Color::from_rgb(0.95, 0.95, 0.95),
            placeholder: iced::Color::from_rgb(0.55, 0.55, 0.60),
            selection: iced::Color::from_rgb(0.40, 0.65, 1.0),
        }
    }
}
