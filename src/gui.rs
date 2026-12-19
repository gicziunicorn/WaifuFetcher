// Contains the main view() function for the app
// and act as a mod.rs for the files inside gui/
#![warn(unused)]
use iced::widget::stack;
use iced::{Border, Color, Element};
use crate::app::App;
use crate::gui::notification::notifications;
use crate::gui::site_settings::site_settings_screen;
use crate::gui::{main_screen::main_screen, settings_screen::settings_screen, tag_editor::tag_editor};
use crate::update::Message;

mod main_screen;
mod settings_screen;
mod notification;
mod bottom_bar;
mod navbar;
mod site_settings;
mod tag_editor;


/// The main view of the app
pub fn view(appstate: &App) -> Element<'_, Message> {
    let appdata = &appstate.appdata;

    let main_screen = main_screen(appdata);

    let settings_screen = if appdata.states.in_settings {
        Some(settings_screen(&appdata))
    } else { None };

    let site_settings_screen = if appdata.states.in_site_settings {
        Some(site_settings_screen(&appdata))
    } else { None };

    let tag_editor = if appdata.states.in_tag_editor {
        Some(tag_editor(&appdata))
    } else { None };

    let notifications = notifications(&appdata.notifications);

    stack!(
        main_screen,
        site_settings_screen,
        settings_screen,
        tag_editor,
        notifications,
    ).into()
}



pub fn button<'a, Message>(content: impl Into<Element<'a, Message>>) -> iced::widget::Button<'a, Message> {
    iced::widget::button(content)
        .style(|theme: &iced::Theme, status: iced::widget::button::Status| {
            let palette = theme.extended_palette();
            let bg = match status {
                iced::widget::button::Status::Active => palette.background.stronger.color,
                _ => palette.background.strong.color,
            };

            iced::widget::button::Style {
                background: Some(bg.into()),
                border: Border {
                    color: Color::WHITE,
                    width: 0.0,
                    radius: 8.into()
                },
                text_color: palette.primary.base.text,
                ..iced::widget::button::Style::default()
            }
        })
}