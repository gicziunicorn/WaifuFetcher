#![warn(unused)]
use iced::{
    Alignment, Border, Element, Theme, Length::Fill,
    widget::{container, container::Style, row, text, Space},
};

use crate::{app::AppData, update::Message};


pub fn bottom_bar(appdata: &AppData) -> Element<'_, Message> {
    container(
        row![
            if let Some(site) = &appdata.current_site {
                let rl_rem = site.get_ratelimit_remaining();

                text(format!("Remaining rate limit: {}", rl_rem)).size(14)
            }
            else { text("") },


            Space::new().width(20),


            text(format!("Rate limit reset: {}",
                if let Some(seconds) = appdata.states.ratelimit_reset {
                    if seconds >= 3600 {
                        format!("{}:{:02}:{:02}", seconds / 3600, (seconds % 3600) / 60, seconds % 60)
                    }
                    else if seconds > 0 {
                        format!("{}:{:02}", seconds / 60, seconds % 60)
                    }
                    else {
                        "-".to_string()
                    }
                }
                else { "-".to_string() },
            )).size(14),


            Space::new().width(20),


            text(format!("Next autofetch: {}",
                if appdata.settings.auto_fetch && appdata.states.next_auto_fetch != 0 {
                    let remaining = (appdata.states.next_auto_fetch - 1000) / 1000;
                    let rem_min = remaining / 60;
                    let rem_secs = remaining % 60;

                    format!("{:02}:{:02}", rem_min, rem_secs)
                }
                else { "-".to_string() },
            )).size(14),


            Space::new().width(20),


            text(format!("Mime type: {}",
                if let Some(image) = &appdata.image {
                    image.format.to_mime_type()
                } else {
                    "-"
                }
            )).size(14),


            Space::new().width(20),


            text(format!("Response time: {}",
                if appdata.states.response_time > 0.0 {
                    format!("{:.02}s", appdata.states.response_time)
                } else {
                    "-".to_string()
                }

            )).size(14),


            Space::new().width(20),


            text(format!("Image dimensions: {}",
                if let Some(image) = &appdata.image {
                    format!("{}x{}", image.width, image.height)
                } else {
                    "-".to_string()
                }
            )).size(14),
        ]
        .width(Fill)
        .align_y(Alignment::Center)
    )
    .width(Fill)
    .padding([4, 12])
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
