#![allow(unused)]
use std::collections::HashMap;

use iced::{
    Alignment, Border, Color, Element, Length::{self, Fill, Fixed, Shrink}, Padding, Theme, gradient::Linear as LinearGradient, padding, theme::palette::{darken, deviate}, widget::Scrollable,
};
use iced::widget::{
    button, column, container, mouse_area, opaque, row, stack, text, toggler, text_input,
    text::LineHeight, Space,
    container::Style as ContainerStyle,
    button::Style as ButtonStyle,
    text::Style as TextStyle,
    toggler::Style as TogglerStyle,
    toggler::Status as TogglerStatus,
};
use iced_fonts::bootstrap::{arrow_down, arrow_up, copy, floppytwo_fill, foldertwo, x};
use strum::IntoEnumIterator;
use waifu_api::sites::{Sites, nekosbest::NekosbestImageCategories};

use crate::{app::{App, Rating, Settings, States}, components::dropdown::image_dropdown, update::{Interaction, Message}};



pub fn site_settings_screen<'a>(settings: &'a Settings, states: &'a States) -> Element<'a, Message> {
    // -- Parts of the menu --
    let top = row![
        Space::new().width(Length::FillPortion(1)),

        // Title
        container( text("Site settings").size(26) )
        .width(Length::FillPortion(1))
        .height(Length::Shrink)
        .align_x(Alignment::Center),

        // Close button
        container(
            button(
                x().line_height(LineHeight::Relative(1.0)).size(30)
                    .style(|theme: &Theme| {
                        let color = deviate(theme.extended_palette().background.strong.text, -0.03);
                        TextStyle { color: Some(color) }
                    })
            )
            .padding(2)
            .width(Shrink)
            .height(Shrink)
            .on_press(Message::Interaction(Interaction::ToggleSiteSettingsMenu))
            .style(|theme: &Theme, status| {
                let palette = theme.extended_palette();
                let bg = match status {
                    button::Status::Active => palette.background.stronger.color,
                    _ => palette.background.strong.color,
                };
                button::Style {
                    background: Some(bg.into()),
                    border: Border {
                        color: Color::WHITE,
                        width: 0.0,
                        radius: 8.into()
                    },
                    ..button::Style::default()
                }
            })
        )
        .width(Length::FillPortion(1))
        .height(Length::Shrink)
        .align_x(Alignment::End),
    ]
    .height(Length::Shrink)
    .align_y(Alignment::Center);

    let hr: Element<'_, Message> = container("")
        .height(2)
        .width(Fill)
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            let gradient = LinearGradient::new(90)
                .add_stop(0.0, Color::TRANSPARENT)
                .add_stop(0.5, palette.background.strong.color)
                .add_stop(1.0, Color::TRANSPARENT);

            container::Style {
                background: Some(gradient.into()),
                ..Default::default()
            }
        })
        .into();

    let center = Scrollable::new( center(settings, states) );
    // ------

    // The contents of the solid background menu
    let main_screen_content = container(
        column![
            top,
            Space::new().height(20),
            hr,
            Space::new().height(40),
            center,
        ]
    )
        .width(Fill)
        .height(Fill)
        .padding(20)
        .style(move |theme: &Theme| {  // using move so this function takes ownership of focused
            let palette = theme.extended_palette();
            let border_color = match states.settings_menu_focused {
                true => palette.background.stronger.color,
                false => palette.background.weak.color,
            };
            ContainerStyle {
                background: Some(palette.background.weaker.color.into()),
                border: Border {
                    width: 3.0,
                    radius: 15.into(),
                    color: border_color,
                },
                ..ContainerStyle::default()
            }
        });

    // The solid background menu
    let main_screen = container(
     // opaque makes the contents consume the clicks, otherwise the overlay's mousearea would trigger
        opaque(
            mouse_area( main_screen_content )
                .on_enter(Message::SettingsMenuFocused(true))
        )
    )
        .width(Fill)
        .padding(Padding::from([100, 200]));

    // The darkened background overlay for the popup menu
    let bg_overlay = mouse_area(
        container("")
            .center(Fill)
            .style(|_theme: &Theme| {
                ContainerStyle {
                    background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.67).into()),
                    ..Default::default()
                }
            })
    )
        .interaction(iced::mouse::Interaction::Idle) //cursor
        .on_release(Message::Interaction(Interaction::ToggleSiteSettingsMenu))
        .on_enter(Message::SettingsMenuFocused(false));


    // The final layout
    // using stack instead of a simple container is needed here for opaque to work
    stack![
        bg_overlay,
        main_screen,
    ].into()
}



fn center<'a>(settings: &'a Settings, states: &'a States) -> Element<'a, Message> {
    let default_toggler_style = |theme: &Theme, status: TogglerStatus| {
        let palette = theme.extended_palette();

        let inactive_style = TogglerStyle {
            background: palette.background.weakest.color.into(),
            background_border_width: 1.5,
            background_border_color: deviate(palette.background.strong.color.into(), 0.06),
            foreground: palette.background.strong.color.into(),
            foreground_border_width: 0.0,
            foreground_border_color: Color::WHITE,
            text_color: None,
            border_radius: None,
            padding_ratio: 0.175,
        };

        let active_style = TogglerStyle {
            background: palette.success.base.color.into(),
            background_border_width: 1.5,
            background_border_color: palette.background.strong.color.into(),
            foreground: palette.background.weakest.color.into(),
            foreground_border_width: 0.0,
            foreground_border_color: Color::WHITE,
            text_color: None,
            border_radius: None,
            padding_ratio: 0.175,
        };

        let disabled_inactive_style = TogglerStyle {
            background: darken(palette.background.weakest.color, 0.07).into(),
            background_border_width: 1.5,
            background_border_color: palette.background.strong.color.into(),
            foreground: darken(palette.background.strong.color, 0.07).into(),
            foreground_border_width: 0.0,
            foreground_border_color: Color::WHITE,
            text_color: None,
            border_radius: None,
            padding_ratio: 0.175,
        };

        let disabled_active_style = TogglerStyle {
            background: darken(palette.success.base.color, 0.07).into(),
            background_border_width: 1.5,
            background_border_color: palette.background.weakest.color.into(),
            foreground: darken(palette.background.weakest.color, 0.07).into(),
            foreground_border_width: 0.0,
            foreground_border_color: Color::WHITE,
            text_color: None,
            border_radius: None,
            padding_ratio: 0.175,
        };

        match status {
            TogglerStatus::Active{is_toggled} |
            TogglerStatus::Hovered{is_toggled} => {
                match is_toggled {
                    false => inactive_style,
                    true => active_style,
                }
            },
            TogglerStatus::Disabled{is_toggled} => {
                match is_toggled {
                    false => disabled_inactive_style,
                    true => disabled_active_style,
                }
            }
        }

    };

    let description_text_style = |theme: &Theme| {
        let color = deviate(theme.extended_palette().background.weaker.text, 0.07).scale_alpha(0.75);
        TextStyle { color: Some(color) }
    };

    column![
        // Category for nekos.best
        if settings.current_site == Some(Sites::NekosBest) {
            Some(row![
                Space::new().width(20),
                text("Category:"),
                Space::new().width(6),
                image_dropdown(
                    NekosbestImageCategories::iter().collect(),
                    Some(settings.nekosbest_image_cat.clone()),
                    states.category_dropdown_open,
                    |val| Message::Interaction(Interaction::NekosbestCategoryDd(val)),
                    "Select a category",
                    HashMap::new(),
                    |item: &NekosbestImageCategories| item.to_string(),
                    100.0,
                ),
            ]
            .height(Fill).align_y(Alignment::Center))
        } else { None },
        // -----------------


        Space::new().height(20),


        // Nsfw chooser
        if settings.current_site != Some(Sites::NekosBest) {
            Some(row![
                Space::new().width(20),
                text("Image rating:").size(18),
                Space::new().width(6),
                image_dropdown(
                    Rating::iter().collect(),
                    Some(settings.rating.clone()),
                    states.rating_dropdown_open,
                    |val| Message::Interaction(Interaction::ChooseRating(val)),
                    "Select a rating",
                    HashMap::new(),
                    |item: &Rating| item.to_string(),
                    60.0,
                ),
            ]
            .height(Fill).align_y(Alignment::Center))
        } else { None },
        // -----------------
    ].into()
}