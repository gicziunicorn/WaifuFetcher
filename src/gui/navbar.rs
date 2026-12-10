#![allow(unused)]
use iced_fonts::bootstrap::gear;
use serde_json::error::Category;
use strum::IntoEnumIterator;
use iced::Length::{self, Fill, Shrink};
use iced::{
    Alignment, Border, Color, Element, Theme,
    widget::{ Space, button, row, text, container, container::Style }
};
use waifu_api::sites::nekosbest::{NEKOSBEST_ICON, NekosbestImageCategories};
use waifu_api::sites::nekosmoe::NEKOSMOE_ICON;
use waifu_api::sites::waifuim::WAIFUIM_ICON;
use waifu_api::sites::{Site, Sites};

use crate::app::AppData;
use crate::{
    APP_NAME,
    components::dropdown::image_dropdown,
    update::{Interaction, Message}
};


pub fn navbar(appdata: &AppData) -> Element<'_, Message> {
    container(
        row![
            // Left side
            row![
                Space::new().width(20),
                button( text("Fetch").color(Color::WHITE) )
                    .on_press_maybe(match appdata.states.disable_fetch {
                        false => Some(Message::FetchImage),
                        true => None,
                    })
                    .style(|theme: &Theme, status| {
                        let palette = theme.extended_palette();
                        match status {
                            button::Status::Active => { button::Style::default().with_background(palette.background.stronger.color) }
                            _ => button::Style::default().with_background(palette.background.strong.color),
                        }
                    }),
                Space::new().width(20),
                button( text("Save image").color(Color::WHITE) )
                    .on_press_maybe(if appdata.image.is_some() { Some(Message::SaveImage) } else { None })
                    .style(|theme: &Theme, status| {
                        let palette = theme.extended_palette();
                        match status {
                            button::Status::Active => { button::Style::default().with_background(palette.background.stronger.color) }
                            _ => button::Style::default().with_background(palette.background.strong.color),
                        }
                    }),
            ]
            .height(Shrink)
            .width(Length::FillPortion(1))
            .align_y(Alignment::Center),

            // Middle
            row![
                Space::new().width(Fill),
                text(APP_NAME).color(Color::WHITE).size(26),
                Space::new().width(Fill),
            ]
            .height(Shrink)
            .width(Length::FillPortion(1))
            .align_y(Alignment::Center),

            // Right side
            row![
                Space::new().width(Fill),
                image_dropdown(
                    Sites::iter().collect(),
                    appdata.current_site.as_ref().map(Into::into),
                    appdata.states.site_dropdown_open,
                    |val| Message::Interaction(Interaction::SiteDropdown(val)),
                    "Select a site",
                    appdata.site_icons.clone(),
                    // |item: &Sites| Some(item.icon().to_vec()),
                    |item: &Sites| item.name().to_string(),
                    140.0,
                ),
                Space::new().width(10),
                button(
                    gear().color(Color::WHITE).size(30)
                )
                .on_press(Message::Interaction(Interaction::ToggleSettingsMenu))
                .style(|_, _| {
                    button::Style::default()
                }),
                Space::new().width(20),
            ]
            .height(Shrink)
            .width(Length::FillPortion(1))
            .align_y(Alignment::Center),
        ]
        .width(Fill)
        .height(Length::Shrink)
        .align_y(Alignment::Center)
    )
    .width(Fill)
    .padding([20, 0])
    .style(|theme: &Theme| {
        let palette = theme.extended_palette();
        Style {
            background: Some(palette.background.weaker.color.into()),
            text_color: Some(palette.background.weaker.text),
            border: Border {
                width: 3.0,
                radius: 0.into(),
                color: palette.background.weak.color,
            },
            ..Style::default()
        }
    })
    .into()
}