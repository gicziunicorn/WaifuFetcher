#![warn(unused)]
use iced::{
    Alignment, Border, Color, Element, Length::{self, Fill, Fixed, Shrink}, Padding, Theme, gradient::Linear as LinearGradient, padding, theme::palette::{darken, deviate}, widget::{Scrollable, image, tooltip},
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
use iced_fonts::bootstrap::{self, arrow_down, arrow_up, copy, download, floppytwo_fill, foldertwo, x};

use crate::{APP_NAME, app::AppData, gui::button as default_button, update::{Interaction, Message}};


pub fn settings_screen<'a>(appdata: &'a AppData) -> Element<'a, Message> {
    // let settings = &appdata.settings;
    let states = &appdata.states;

    // -- Parts of the menu --
    let top = row![
        // Save button
        container(
            button(
                row![
                    floppytwo_fill().line_height(LineHeight::Relative(1.0)).size(18)
                        .style(|theme: &Theme| {
                            let color = deviate(theme.extended_palette().background.strong.text, -0.03);
                            TextStyle { color: Some(color) }
                        }),
                    text("Save settings").line_height(LineHeight::Relative(1.0))
                        .style(|theme: &Theme| {
                            let color = deviate(theme.extended_palette().background.strong.text, -0.03);
                            TextStyle { color: Some(color) }
                        })
                ]
                .spacing(8)
                .align_y(Alignment::Center)
            )
            .padding([8, 10])
            .width(Shrink)
            .height(Shrink)
            .on_press(Message::SaveSettings)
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
            }),
        )
            .width(Length::FillPortion(1))
            .height(Length::Shrink)
            .align_x(Alignment::Start),

        // Title
        container( text("Settings").size(26) )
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
            .on_press(Message::Interaction(Interaction::ToggleSettingsMenu))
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

    let center = Scrollable::new( center(appdata) ).spacing(2);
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
        // using move so this function takes ownership of focused
        .style(move |theme: &Theme| {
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
        .on_release(Message::Interaction(Interaction::ToggleSettingsMenu))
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
        // Image save folder
        row![
            row![
                text("Image save folder:")
                    .line_height(LineHeight::Relative(1.0))
                    .size(20)
                    .style(|theme: &Theme| {
                        let color = theme.extended_palette().background.weaker.text;
                        TextStyle { color: Some(color) }
                    }),

                text( settings.image_save_path.to_string_lossy().into_owned() )
                    .line_height(LineHeight::Relative(1.0))
                    .size(18)
                    .style(|theme: &Theme| {
                        let color = deviate(theme.extended_palette().background.weaker.text, 0.05);
                        TextStyle { color: Some(color) }
                    })
            ]
            .align_y(Alignment::End).spacing(20),

            button(
                row![
                    foldertwo().line_height(LineHeight::Relative(1.0)).size(20)
                        .style(|theme: &Theme| {
                            TextStyle {
                                color: Some(theme.extended_palette().background.strong.text)
                            }
                        }),
                    text("Change folder")
                        .style(|theme: &Theme| {
                            TextStyle {
                                color: Some(theme.extended_palette().background.strong.text)
                            }
                        }),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
            )
            .on_press(Message::PickFolder)
            .style(|theme: &Theme, status| {
                let palette = theme.extended_palette();
                let background = match status {
                    button::Status::Active => palette.background.stronger.color,
                    _ => palette.background.strong.color
                };

                ButtonStyle {
                    background: Some(background.into()),
                    border: Border {
                        radius: 6.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            })
        ]
        .spacing(20)
        .padding(6)
        .align_y(Alignment::Center),
        // -----------------


        Space::new().height(20),


        // Set auto fetch
        mouse_area(
            row![
                text("Auto fetch").size(21),
                toggler(settings.auto_fetch)
                    .size(22)
                    .on_toggle(|_| Message::None)
                    .style(default_toggler_style),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .width(Shrink)
            .height(Shrink)
            .padding(6)
        )
        .on_release(Message::Interaction(Interaction::ToggleAutoFetch))
        .interaction(iced::mouse::Interaction::Pointer),
        // -----------------

        // Description
        column![
            text("Automatically fetch images from the selected site at set intervals.").size(14)
                .style(description_text_style),
            text("Nekos.best doesn't support this feature.").size(14)
                .style(description_text_style),
        ].padding(padding::left(18)),


        Space::new().height(16),


        // Auto fetch interval
        row![
            text( format!("Auto fetch interval: {}s", settings.auto_fetch_interval as f64/1000.0) ).size(18),
            text( format!("({}ms)", settings.auto_fetch_interval) ).size(18)
                .style(|theme: &Theme| {
                    let color = theme.extended_palette().background.weaker.text.scale_alpha(0.7);
                    TextStyle { color: Some(color) }
                }),
        ].spacing(8)
        .padding(6),

        Space::new().height(6),

        row![
            text("Change interval:").size(18),
            Space::new().width(6),
            text_input("Enter a number", &states.auto_fetch_int_input)
                .width(60)
                .on_input(|val| Message::Interaction(Interaction::AutoFetchIntervalInput(val)))
                .on_submit(Message::Interaction(Interaction::AutoFetchIntervalSubmit)),
            text("s").size(18),
        ] // change interval
        .padding(6)
        .align_y(Alignment::Center),
        // -----------------


        Space::new().height(30),


        // Set fetch on startup
        mouse_area(
            row![
                text("Fetch on startup").size(20),
                toggler(settings.fetch_on_startup)
                    .size(22)
                    .on_toggle(|_| Message::None)
                    .style(default_toggler_style),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .width(Shrink)
            .height(Shrink)
            .padding(6),
        )
        .on_release(Message::Interaction(Interaction::ToggleFetchOnStartup))
        .interaction(iced::mouse::Interaction::Pointer),
        // -----------------


        Space::new().height(10),


        // Set fetch when site changes
        mouse_area(
            row![
                text("Fetch when site changes").size(20),
                toggler(settings.fetch_on_site_change)
                    .size(22)
                    .on_toggle(|_| Message::None)
                    .style(default_toggler_style),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .width(Shrink)
            .height(Shrink)
            .padding(6),
        )
        .on_release(Message::Interaction(Interaction::ToggleFetchOnSiteChange))
        .interaction(iced::mouse::Interaction::Pointer),
        // -----------------


        Space::new().height(10),


        // Set remove image while fetching
        mouse_area(
            row![
                text("Remove image on fetch").size(20),
                toggler(settings.remove_image_while_fetching)
                    .size(22)
                    .on_toggle_maybe(if !appdata.states.disable_fetch { Some(|_| Message::None) } else { None })
                    .style(default_toggler_style),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .width(Shrink)
            .height(Shrink)
            .padding(6),
        )
        .on_release(if !appdata.states.disable_fetch { Message::Interaction(Interaction::ToggleRemoveImageOnFetch) } else { Message::None })
        .interaction(if appdata.states.disable_fetch { iced::mouse::Interaction::None } else { iced::mouse::Interaction::Pointer }),

        // description
        column![
            text("Delete the current image from memory before getting the response when fetching.").size(14)
                .style(description_text_style),
        ].padding(padding::left(18)),
        // -----------------


        Space::new().height(50),


        // --- History ---
        stack!(
            container(
                container("").height(2).width(Fill)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        let gradient = LinearGradient::new(90)
                            .add_stop(0.0, Color::TRANSPARENT)
                            .add_stop(0.25, palette.background.strong.color)
                            .add_stop(0.75, palette.background.strong.color)
                            .add_stop(1.0, Color::TRANSPARENT);

                        container::Style {
                            background: Some(gradient.into()),
                            ..Default::default()
                        }
                    })
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),

            container(
                container( text("Image history").size(24) )
                    .padding([8, 14])
                    .center_y(Fixed(50.0))
                    .center_x(Shrink)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle {
                            background: Some(palette.background.weaker.color.into()),
                            ..Default::default()
                        }
                    }),
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),
        )
        .height(50).width(Fill),

        column!(
            Scrollable::new(
                container(
                    if appdata.image_history.len() == 0 {
                        row!(text("No history yet."))
                    } else {
                        let mut row = row![].spacing(16).width(Shrink).align_y(Alignment::Center);
                        let mut i = 1;

                        for fetched_image in appdata.image_history.iter().rev() {
                            let hovered = appdata.states.image_history_hover == i;

                            let image = image(fetched_image.thumbnail.clone());

                            let overlay_content = container(
                                row![
                                    tooltip(
                                        default_button(download())
                                            .padding([4, 6])
                                            .on_press(Message::SaveImageFromHistory(appdata.image_history.len() - i)),
                                        container("Download image")
                                            .padding(10)
                                            .style(container::rounded_box),
                                        tooltip::Position::default()
                                    ),

                                    Space::new().width(8),

                                    tooltip(
                                        default_button(bootstrap::image())
                                            .padding([4, 6])
                                            .on_press(Message::LoadImageFromHistory(appdata.image_history.len() - i)),
                                        container("Load image")
                                            .padding(10)
                                            .style(container::rounded_box),
                                        tooltip::Position::default()
                                    ),
                                ]
                            )
                            .padding(4)
                            .align_x(Alignment::Center).align_y(Alignment::Center);

                            let overlay = container(overlay_content)
                                .width(Fill).height(Fill)
                                .style(move |_| {
                                    ContainerStyle::default()
                                        .background(Color::BLACK.scale_alpha(0.5))
                                        .border(Border::default().rounded(9))
                                });

                            let cont = container(stack![
                                image.border_radius(10),
                                if hovered { Some(overlay) } else { None }
                            ])
                            .max_width(272).max_height(153)
                            .padding(3).clip(true)
                            .style(move |theme: &Theme| {
                                let palette = theme.extended_palette();

                                let border_color = match hovered {
                                    true => palette.background.stronger.color,
                                    false => palette.background.weak.color,
                                };

                                ContainerStyle {
                                    border: Border {
                                        width: 3.0,
                                        radius: 10.into(),
                                        color: border_color,
                                    },
                                    ..Default::default()
                                }
                            });

                            let element = mouse_area(cont)
                            .on_enter(Message::Interaction(Interaction::ImageHistoryHover(i)))
                            .on_exit(Message::Interaction(Interaction::ImageHistoryHoverOff(i)));

                            row = row.push(element);

                            i += 1;
                        }

                        row
                    }
                ).width(Fill).height(150)
                .align_x(Alignment::Center).align_y(Alignment::Center)
            )
            .horizontal().spacing(6),
            Space::new().height(6),
            text("Use shift + mouse whell to scroll horizontally").style(description_text_style),
        )
        .width(Fill)
        .padding(25),
        // -----------------


        Space::new().height(25),


        // --- Keybinds ---
        stack!(
            container(
                container("").height(2).width(Fill)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        let gradient = LinearGradient::new(90)
                            .add_stop(0.0, Color::TRANSPARENT)
                            .add_stop(0.25, palette.background.strong.color)
                            .add_stop(0.75, palette.background.strong.color)
                            .add_stop(1.0, Color::TRANSPARENT);

                        container::Style {
                            background: Some(gradient.into()),
                            ..Default::default()
                        }
                    })
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),

            container(
                container( text("Keybinds").size(24) )
                    .padding([8, 14])
                    .center_y(Fixed(50.0))
                    .center_x(Shrink)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle {
                            background: Some(palette.background.weaker.color.into()),
                            ..Default::default()
                        }
                    }),
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),
        )
        .height(50).width(Fill),

        column![
            // F1
            row![
                container(text("F1").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                    .center_x(Fixed(30.0))
                    .center_y(Fixed(30.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),

                text("-").size(18),
                text("open/close settings menu").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            // F2
            row![
                container(text("F2").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                    .center_x(Fixed(30.0))
                    .center_y(Fixed(30.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),

                text("-").size(18),
                text("open/close site settings menu").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            // F3
            row![
                container(text("F3").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                    .center_x(Fixed(30.0))
                    .center_y(Fixed(30.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),

                text("-").size(18),
                text("open/close tag editor menu").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            // up arrow
            row![
                container(arrow_up().width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                    .center_x(Fixed(30.0))
                    .center_y(Fixed(30.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),

                text("-").size(18),
                text("zoom in on image").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            // down arrow
            row![
                container(arrow_down().width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                    .center_x(Fixed(30.0))
                    .center_y(Fixed(30.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),

                text("-").size(18),
                text("zoom out on image").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            // "+"
            row![
                container(text("+").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                    .center_x(Fixed(30.0))
                    .center_y(Fixed(30.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),

                text("-").size(18),
                text("increase image opacity").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            // "-"
            row![
                container(text("-").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                    .center_x(Fixed(30.0))
                    .center_y(Fixed(30.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),

                text("-").size(18),
                text("decrease image opacity").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            Space::new().height(6),

            // CTRL + C
            row![
                row![
                    container(text("CTRL").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                        .center_x(Fixed(45.0))
                        .center_y(Fixed(30.0))
                        .style(|theme: &Theme| {
                            let palette = theme.extended_palette();

                            ContainerStyle::default()
                                .background(deviate(palette.background.weaker.color, 0.07))
                                .border(Border {
                                    color: deviate(palette.background.strong.color, 0.07),
                                    width: 2.0,
                                    radius: 8.into(),
                                })
                        }),
                    text("+").size(16),
                    container(text("C").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                        .center_x(Fixed(30.0))
                        .center_y(Fixed(30.0))
                        .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),
                ]
                .spacing(4).align_y(Alignment::Center),

                text("-").size(18),
                text("copy current image to clipboard").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),

            // CTRL + R
            row![
                row![
                    container(text("CTRL").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                        .center_x(Fixed(45.0))
                        .center_y(Fixed(30.0))
                        .style(|theme: &Theme| {
                            let palette = theme.extended_palette();

                            ContainerStyle::default()
                                .background(deviate(palette.background.weaker.color, 0.07))
                                .border(Border {
                                    color: deviate(palette.background.strong.color, 0.07),
                                    width: 2.0,
                                    radius: 8.into(),
                                })
                        }),
                    text("+").size(16),
                    container(text("R").width(Shrink).height(Shrink).size(14).align_x(Alignment::Center))
                        .center_x(Fixed(30.0))
                        .center_y(Fixed(30.0))
                        .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle::default()
                            .background(deviate(palette.background.weaker.color, 0.07))
                            .border(Border {
                                color: deviate(palette.background.strong.color, 0.07),
                                width: 2.0,
                                radius: 8.into(),
                            })
                    }),
                ]
                .spacing(4).align_y(Alignment::Center),

                text("-").size(18),
                text("fetch a new image").size(16)
            ]
            .spacing(10).align_y(Alignment::Center),
        ]
        .spacing(8)
        .padding(30),
        // -----------------


        Space::new().height(50),


        // --- Sources ---
        stack!(
            container(
                container("").height(2).width(Fill)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        let gradient = LinearGradient::new(90)
                            .add_stop(0.0, Color::TRANSPARENT)
                            .add_stop(0.25, palette.background.strong.color)
                            .add_stop(0.75, palette.background.strong.color)
                            .add_stop(1.0, Color::TRANSPARENT);

                        container::Style {
                            background: Some(gradient.into()),
                            ..Default::default()
                        }
                    })
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),

            container(
                container( text("Sources").size(24) )
                    .padding([8, 14])
                    .center_y(Fixed(50.0))
                    .center_x(Shrink)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle {
                            background: Some(palette.background.weaker.color.into()),
                            ..Default::default()
                        }
                    }),
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),
        )
        .height(50).width(Fill),

        column![
            row![
                text("Nekos.moe").size(20),
                text("https://nekos.moe").size(16).style(description_text_style),
                button(
                    copy().color(Color::WHITE)
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .line_height(LineHeight::Relative(1.0))
                ).width(34).height(34)
                    .on_press(Message::Copy("https://nekos.moe"))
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
            ]
            .spacing(10).align_y(Alignment::Center),

            row![
                text("Nekos.best").size(20),
                text("https://nekos.best").size(16).style(description_text_style),
                button(
                    copy().color(Color::WHITE)
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .line_height(LineHeight::Relative(1.0))
                ).width(34).height(34)
                    .on_press(Message::Copy("https://nekos.best"))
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
                    }),
            ]
            .spacing(10).align_y(Alignment::Center),

            row![
                text("Waifu.im").size(20),
                text("(Forked and maintained by Marek-SWK)").size(18),
                text("https://waifu.marek-server.com").size(16).style(description_text_style),
                button(
                    copy().color(Color::WHITE)
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .line_height(LineHeight::Relative(1.0))
                ).width(34).height(34)
                    .on_press(Message::Copy("https://waifu.marek-server.com"))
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
                    }),
            ]
            .spacing(10).align_y(Alignment::Center),

            row![
                text("Konachan.com").size(20),
                text("https://konachan.com").size(16).style(description_text_style),
                button(
                    copy().color(Color::WHITE)
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .line_height(LineHeight::Relative(1.0))
                ).width(34).height(34)
                    .on_press(Message::Copy("https://konachan.com"))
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
                    }),
            ]
            .spacing(10).align_y(Alignment::Center),
        ]
        .spacing(8)
        .padding(30),
        // -----------------


        Space::new().height(100),


        // --- Temporary thing display ---
        stack!(
            container(
                container("").height(2).width(Fill)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        let gradient = LinearGradient::new(90)
                            .add_stop(0.0, Color::TRANSPARENT)
                            .add_stop(0.25, palette.background.strong.color)
                            .add_stop(0.75, palette.background.strong.color)
                            .add_stop(1.0, Color::TRANSPARENT);

                        container::Style {
                            background: Some(gradient.into()),
                            ..Default::default()
                        }
                    })
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),

            container(
                container( text("Temporary thing display").size(24) )
                    .padding([8, 14])
                    .center_y(Fixed(50.0))
                    .center_x(Shrink)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();

                        ContainerStyle {
                            background: Some(palette.background.weaker.color.into()),
                            ..Default::default()
                        }
                    }),
            )
            .center_y(Fixed(50.0))
            .center_x(Fill),
        )
        .height(50).width(Fill),

        text( format!("Configuration file path: {}", if let Some(cfg_dir) = &appdata.local_config_dir {
            format!("{}/{}/config.toml", cfg_dir.display(), APP_NAME)
        } else {
            String::from("-")
        })),

        text( format!("Log file path: {}", if let Some(data_dir) = &appdata.local_data_dir {
            format!("{}/{}/latest.log", data_dir.display(), APP_NAME)
        } else {
            String::from("-")
        })),


        Space::new().height(30),

        row![ text( format!("Image opacity: {:.1}", settings.image_opacity) ) ],
        row![ text( format!("Image scale minimum: {:.3}", settings.image_min_scale) ) ],
        row![ text( format!("Image scale maximum: {:.3}", settings.image_max_scale) ) ],
        row![ text( format!("Image scale step: {:.2}", settings.image_scale_step) ) ],
        // -----------------

    ].into()
}