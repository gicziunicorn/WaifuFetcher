#![allow(unused)]
use std::collections::HashMap;

use iced::{
    Alignment, Border, Color, Element, Length::{self, Fill, FillPortion, Fixed, Shrink}, Padding, Theme, gradient::Linear as LinearGradient, overlay::{self, Element as Overlay}, padding, theme::palette::{darken, deviate}, widget::{Scrollable, float, text::LineHeight::Relative},
};
use iced::widget::{
    button, column, container, mouse_area, opaque, row, stack, text, toggler, text_input, Column,
    text::LineHeight, Space,
    container::Style as ContainerStyle,
    button::Style as ButtonStyle,
    button::Status as ButtonStatus,
    text::Style as TextStyle,
    toggler::Style as TogglerStyle,
    toggler::Status as TogglerStatus,
};
use iced_fonts::bootstrap::{arrow_down, arrow_up, copy, floppytwo_fill, foldertwo, pencil, trash, x};
use strum::IntoEnumIterator;
use waifu_api::sites::{Sites, konachan::KonachanRating, nekosbest::NekosbestImageCategories};

use crate::{app::{App, AppData, CustomKonachanRating, CustomRating, Settings, States, notify}, components::dropdown::image_dropdown, update::{Interaction, Message}};
use crate::gui::button as default_button;



pub fn tag_editor<'a>(appdata: &'a AppData) -> Element<'a, Message> {
    // -- Parts of the menu --
    let top = row![
        Space::new().width(Length::FillPortion(1)),

        // Title
        container( text("Tag editor").size(24) )
            .width(Length::FillPortion(1))
            .height(Length::Shrink)
            .align_x(Alignment::Center),

        // Close button
        container(
            default_button(
                x().line_height(LineHeight::Relative(1.0)).size(26)
                    .style(|theme: &Theme| {
                        let color = deviate(theme.extended_palette().background.strong.text, -0.03);
                        TextStyle { color: Some(color) }
                    })
            )
            .padding(2)
            .width(Shrink)
            .height(Shrink)
            .on_press(Message::Interaction(Interaction::ToggleTagEditorMenu))
        )
        .width(Length::FillPortion(1))
        .height(Length::Shrink)
        .align_x(Alignment::End),
    ]
    .height(Length::Shrink)
    .align_y(Alignment::Center);

    let hr: Element<'_, Message> = container("")
        .height(1)
        .width(Fill)
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            let gradient = LinearGradient::new(90)
                .add_stop(0.0, Color::TRANSPARENT)
                .add_stop(0.5, palette.background.strong.color)
                .add_stop(1.0, Color::TRANSPARENT);

            container::Style {
                background: Some(palette.background.strong.color.into()),
                ..Default::default()
            }
        })
        .into();

    let center = center(appdata);
    // ------

    // The contents of the solid background menu
    let main_screen_content = container(
        column![
            top,
            Space::new().height(16),
            hr,
            Space::new().height(8),
            center,
        ]
    )
        .max_width(500)
        .max_height(450)
        .width(Fill)
        .height(Fill)
        .padding(16)
        .style(move |theme: &Theme| {
            // using move so this function takes ownership of focused
            let palette = theme.extended_palette();
            let border_color = match appdata.states.settings_menu_focused {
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
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);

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
        .on_release(Message::Interaction(Interaction::ToggleTagEditorMenu))
        .on_enter(Message::SettingsMenuFocused(false));


    // The final layout
    // using stack instead of a simple container is needed here for opaque to work
    stack![
        bg_overlay,
        main_screen,
    ].into()
}



fn center<'a>(appdata: &'a AppData) -> Element<'a, Message> {
    let settings = &appdata.settings;
    let states = &appdata.states;

    let description_text_style = |theme: &Theme| {
        let color = deviate(theme.extended_palette().background.weaker.text, 0.07).scale_alpha(0.75);
        TextStyle { color: Some(color) }
    };

    column![
        //--- Tags -----
        if settings.current_site == Some(Sites::Konachan) {
            let suggestions = if let Some(tags) = &appdata.konachan_tags && states.suggested_konachan_tags.len() > 0 {
                let mut column: Column<'_, Message> = column![].padding(padding::horizontal(6).top(8).bottom(4));
                for &i in &states.suggested_konachan_tags {
                    let tag = &tags[i];
                    column = column.push(
                        text(format!("{}  ({})", &tag.name, &tag.count))
                    );
                }
                Some(column)
            } else { None };

            let tags = if settings.konachan_user_tags.len() > 0 {
                let mut list: Vec<Element<'a, Message>> = vec![];
                let mut i = 0;
                for tag in &settings.konachan_user_tags {
                    let hovered = states.konachan_tag_list_hovered_index == i+1;
                    let element = container(row![
                        container( text(tag).size(18).line_height(Relative(1.0)) ).padding(5),
                        if hovered {
                            Some(row![
                                Space::new().width(Fill),
                                button(pencil().size(18).line_height(Relative(1.0)))
                                    .padding(5)
                                    .on_press(Message::Interaction(Interaction::KonachanEditTag(i)))
                                    .style(|theme: &Theme, status: ButtonStatus| {
                                        let bg = match status {
                                            ButtonStatus::Hovered => deviate(theme.extended_palette().background.weaker.color, 0.01),
                                            _ => deviate(theme.extended_palette().background.weaker.color, 0.04),
                                        };

                                        ButtonStyle {
                                            background: Some(bg.into()),
                                            border: Border::default().rounded(8),
                                            text_color: theme.palette().text,
                                            ..Default::default()
                                        }
                                    }),
                                Space::new().width(4),
                                button(trash().size(18).line_height(Relative(1.0)))
                                    .padding(5)
                                    .on_press(Message::Interaction(Interaction::KonachanDeleteTag(i)))
                                    .style(|theme: &Theme, status: ButtonStatus| {
                                        let bg = match status {
                                            ButtonStatus::Hovered => deviate(theme.extended_palette().background.weaker.color, 0.01),
                                            _ => deviate(theme.extended_palette().background.weaker.color, 0.04),
                                        };

                                        ButtonStyle {
                                            background: Some(bg.into()),
                                            border: Border::default().rounded(8),
                                            text_color: theme.palette().text,
                                            ..Default::default()
                                        }
                                    }),
                            ])
                        } else { None },
                    ])
                    .padding([4, 6])
                    .width(Fill)
                    .style(move |theme: &Theme| {
                        let bg = if hovered {
                            deviate(theme.extended_palette().background.weaker.color, 0.04)
                        } else {
                            theme.extended_palette().background.weaker.color
                        };
                        container::Style::default().background(bg)
                            .border(Border::default().rounded(8))
                    });

                    let item = mouse_area(element)
                        .on_enter(Message::Interaction(Interaction::KonachanTagListHover(i+1)));

                    list.push( item.into() );
                    i+=1;
                }
                list
            } else {
                vec![container(
                    text("No tags in use currently.").size(18).style(description_text_style)
                )
                .width(Fill).align_x(Alignment::Center).align_y(Alignment::Center)
                .into()]
            };

            let tags_col = column(tags)
                .padding(6)
                // .width(Fill)
                .spacing(0);

            Some(column![
                stack![
                    column![
                        Scrollable::new(
                            container(
                                mouse_area(tags_col)
                                    .on_exit(Message::Interaction(Interaction::KonachanTagListHoverEnd))
                            ).height(Shrink)
                        ).spacing(2).height(Fill),
                        Space::new().height(6),
                    ],

                    container(
                        container(suggestions).width(Fill)
                            .style(|theme: &Theme| {
                                container::Style::default()
                                    .background(deviate(theme.extended_palette().background.weaker.color, 0.04))
                            }),
                    )
                    .height(Fill).width(Fill)
                    .align_x(Alignment::Center).align_y(Alignment::End)
                ],

                row![
                    text_input("Enter a tag", &states.konachan_user_tag).id("tag_input")
                        .width(Fill).size(16)
                        .on_input(|val| Message::Interaction(Interaction::KonachanTagsInput(val)))
                        .on_submit(Message::Interaction(Interaction::KonachanTagsInputSubmit)),
                    Space::new().width(8),
                    text("Rating:"),
                    Space::new().width(4),
                    image_dropdown(
                        CustomKonachanRating::iter().collect(),
                        Some(appdata.settings.konachan_rating),
                        appdata.states.rating_dropdown_open,
                        |val| Message::Interaction(Interaction::ChooseKonachanRating(val)),
                        "Select rating",
                        HashMap::new(),
                        |item: &CustomKonachanRating| item.to_string(),
                        120.0,
                    ),
                ]
                .width(Fill).padding([6, 8]).align_y(Alignment::Center),
            ])
        }
        else { None },
    ].into()
}