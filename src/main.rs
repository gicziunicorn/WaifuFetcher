#![warn(unused)]
#![warn(clippy::unwrap_used)]
#![warn(unused_extern_crates)]
//----------------------------------
mod app;
mod config;
mod logger;
pub mod gui;
pub mod components;
mod update;

use anyhow::{Context, Result};
use app::App;
use dirs::{config_local_dir, home_dir};
use image::ImageFormat;
use std::net::Ipv4Addr;
use iced::{Font, Theme, window::{self, icon}};
use waifu_api::fetcher::Fetcher;
use wreq::Client;
use tracing::info;

use crate::logger::setup_logger;
//----------------------------------


static PACKAGE_NAME: &str = "waifufetcher";
static APP_NAME: &str = "WaifuFetcher";

// Create a user agent that can be sent to the API.
// Most sites require or at least recommend this.
static APP_USER_AGENT: &str = "WaifuFetcher (https://github.com/gicziunicorn/WaifuFetcher)";


//-- Make errors easily loggable --
/// Shared methods for error values
trait ErrorDetails {
    fn error_msg(&self) -> String;
    fn causes(&self) -> Vec<String>;
}

// implement the trait for errors
impl ErrorDetails for anyhow::Error {
    fn error_msg(&self) -> String {
        self.to_string()
    }

    fn causes(&self) -> Vec<String> {
        // Get the chain, skip the main error, and collect the causes (contexts) into a vec
        self.chain()
            .skip(1)
            .map(|e| e.to_string())
            .collect()
    }
}

// implement the trait for strings
impl ErrorDetails for str {
    fn error_msg(&self) -> String {
        self.to_string()
    }

    fn causes(&self) -> Vec<String> {
        Vec::new()
    }
}

/// Helper macro to pass arguments to tracing::error
#[macro_export]
macro_rules! error {
    ($err:expr) => {{
        use $crate::ErrorDetails;

        let err = $err;

        tracing::error!(
            error = %err.error_msg(),
            causes = %err.causes().join("|$|"),
        );
    }};
}



fn main() -> Result<()> {
    // Set up logger
    let _guard = setup_logger().context("Failed to set up logger.")?;
    info!("Logger set up successfully");

    // Run the 'main' function and capture any error
    if let Err(err) = try_main() {
        error!(err);
        std::process::exit(1);
    }

    Ok(())
}


fn try_main() -> Result<()> {
    // Request client & fetcher
    let client = Client::builder()
        .local_addresses(Ipv4Addr::UNSPECIFIED, None) // disable ipv6 (i guess)
        .user_agent(APP_USER_AGENT)
        .build()
        .context("Building the requester client failed")?;
    let fetcher = Fetcher::new(client);

    // Variables
    let config_dir = config_local_dir()
        .or_else(home_dir)
        .context("Failed to get the local config directory")?;

    //-- App configuration --
    // App icon
    let default_appicon = include_bytes!("../assets/icons/linux/128x128.png");
    let appicon = icon::from_file(config_dir.join(APP_NAME).join("icon.png"))
        .or_else(|_| {icon::from_file_data(default_appicon, Some(ImageFormat::Png))})
        .ok();

    // Start the iced application
    iced::application(
        move|| App::new(fetcher.clone()),
        App::update,
        App::view
    )
    .title(APP_NAME)
    .theme(Theme::KanagawaDragon)
    .subscription(App::subscription)
    .window(window::Settings {
        icon: appicon,
        position: window::Position::Centered,
        size: iced::Size::new(1210.0, 864.0),
        ..Default::default()
    })
    // Add fonts
    .font(&include_bytes!("../assets/fonts/Roboto-Regular.ttf")[..])
    .font(&include_bytes!("../assets/fonts/Roboto-Medium.ttf")[..])
    .font(&include_bytes!("../assets/fonts/Roboto-Bold.ttf")[..])
    .font(&include_bytes!("../assets/fonts/Roboto-Italic.ttf")[..])
    .font(iced_fonts::BOOTSTRAP_FONT_BYTES)
    .default_font(Font::with_name("Roboto"))
    .run()
    .context("Failed to run the iced application")?;

    Ok(())
}