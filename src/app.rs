#![warn(unused)]
use anyhow::{Context, Result, anyhow};
use arboard::Clipboard;
use bytes::Bytes;
use iced::{
    Element, Subscription, Task, Vector,
    widget::image::Handle,
    keyboard::
        Event::KeyReleased

};
use image::ImageFormat;
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};
use waifu_api::fetcher::Fetcher;
use waifu_api::sites::konachan::{KONACHAN_ICON, Konachan, KonachanTag};
use waifu_api::sites::nekosbest::{NEKOSBEST_ICON, NekosBest, NekosbestImageCategories};
use waifu_api::sites::nekosmoe::{NEKOSMOE_ICON, NekosMoe};
use waifu_api::sites::waifuim::{WAIFUIM_ICON, WaifuIm};
use std::collections::HashMap;
use std::{
    fs,
    path::PathBuf,
    time::Duration
};
use strum_macros::{Display as EnumDisplay, EnumIter};
use dirs::{config_local_dir, data_local_dir, home_dir, picture_dir};
use waifu_api::sites::{Site, Sites};

use crate::update::{self, Message};
use crate::config::Config;
use crate::{APP_NAME, error};
use crate::gui::view;




/// Image ratings
#[derive(Debug, Clone, Default, Eq, Hash, EnumDisplay, EnumIter, PartialEq, Serialize, Deserialize)]
#[strum(serialize_all = "lowercase")]
pub enum CustomRating {
    #[default]
    Sfw,
    Nsfw,
    Both,
}

impl CustomRating {
    pub fn is_nsfw(&self) -> Option<bool> {
        match self {
            Self::Sfw => Some(false),
            Self::Nsfw => Some(true),
            Self::Both => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Eq, Hash, EnumDisplay, EnumIter, PartialEq, Serialize, Deserialize)]
pub enum CustomKonachanRating {
    #[default]
    All,
    Safe,
    Questionable,
    Explicit,
}

/// Struct for saving the tags with toml
#[derive(Deserialize, Serialize)]
pub struct KonachanTags {
    pub tags: Vec<KonachanTag>
}

/// An in-app notification
#[derive(Debug, Clone)]
pub struct Notification {
    pub message: String,
    pub ntype: NotificationType,
}

/// Possible notification types
#[derive(Debug, Clone)]
pub enum NotificationType {
    Success,
    Error,
}

pub fn notify(msg: impl ToString) -> Message {
    return Message::Notify(msg.to_string());
}



/// Information about the fetched image
#[derive(Debug, Clone, PartialEq)]
pub struct FetchedImage {
    pub id: String,
    pub bytes: Bytes,
    pub handle: Handle,
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub thumbnail: Handle,
}



/// Stored instances for the sites so their data isn't lost
#[derive(Default)]
pub struct StoredSites {
    pub nekosmoe: Option<NekosMoe>,
    pub nekosbest: Option<NekosBest>,
    pub waifuim: Option<WaifuIm>,
    pub konachan: Option<Konachan>,
}



// Holds values for the states of different elements inside the app.
// These aren't directly changeable from the settings.
#[derive(Debug, Clone)]
pub struct States {
    pub disable_fetch: bool,
    pub settings_menu_focused: bool,
    pub zoom: f32,
    pub image_offset: Vector,
    pub auto_fetch_int_input: String,
    pub disabled: bool,
    /// The time left until the next af, in ms
    pub next_auto_fetch: u64,
    /// A toggle to reset the countdown subscriber
    pub reset_af_countdown: bool,
    pub ratelimit_reset: Option<u64>,

    pub in_settings: bool,
    pub in_site_settings: bool,
    pub in_tag_editor: bool,


    pub konachan_user_tag: String,
    /// The indexes of the tags
    pub suggested_konachan_tags: Vec<usize>,
    /// Starts from 1, 0 is for none
    pub konachan_tag_list_hovered_index: usize,
    pub konachan_editing_tag: Option<usize>,

    /// 0 is none
    pub image_history_hover: usize,

    pub site_dropdown_open: bool,
    pub category_dropdown_open: bool,
    pub rating_dropdown_open: bool,

    pub response_time: f32,
}
impl Default for States {
    fn default() -> Self {
        States {
            disable_fetch: false,
            settings_menu_focused: false,
            zoom: 1.0,
            image_offset: Vector::default(),
            auto_fetch_int_input: String::new(),
            disabled: false,
            next_auto_fetch: 5000,
            reset_af_countdown: false,
            ratelimit_reset: None,

            in_settings: false,
            in_site_settings: false,
            in_tag_editor: false,

            konachan_user_tag: String::new(),
            suggested_konachan_tags: Vec::new(),
            konachan_tag_list_hovered_index: 0,
            konachan_editing_tag: None,

            image_history_hover: 0,

            site_dropdown_open: false,
            category_dropdown_open: false,
            rating_dropdown_open: false,

            response_time: 0.0,
        }
    }
}



// Holds values that can be changed by the user in the settings.
// This struct is the configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub current_site: Option<Sites>, /// Only store Sites, not Site since there's no need to save the full struct into the config
    // image viewer
    pub fill_screen: bool,
    pub image_save_path: PathBuf,
    pub image_scale_step: f32,
    pub image_min_scale: f32,
    pub image_max_scale: f32,
    pub image_opacity: f32,
    // fetching
    pub fetch_on_startup: bool,
    pub fetch_on_site_change: bool,
    pub remove_image_while_fetching: bool,

    pub rating: CustomRating,
    pub konachan_rating: CustomKonachanRating,

    pub konachan_user_tags: Vec<String>,
    pub load_tags_on_startup: bool,

    //-- Auto fetch --
    pub auto_fetch: bool,
    /// In ms
    pub auto_fetch_interval: u64,
    /// If fetching should reset the auto fetch countdown
    pub fetch_reset_af: bool,

    pub notification_len: u64,

    //-- Site settings --
    pub nekosbest_image_cat: NekosbestImageCategories,
}
impl Default for Settings {
    fn default() -> Self {
        let save_path = picture_dir()
            .or_else(home_dir)
            .unwrap_or_default();

        Settings {
            current_site: None,

            fill_screen: true,
            image_save_path: save_path,
            image_scale_step: 0.1,
            image_min_scale: 0.25,
            image_max_scale: 10.0,
            image_opacity: 1.0,

            fetch_on_startup: false,
            fetch_on_site_change: false,
            remove_image_while_fetching: true,

            rating: CustomRating::default(),
            konachan_rating: CustomKonachanRating::All,

            konachan_user_tags: Vec::new(),
            load_tags_on_startup: false,

            auto_fetch: false,
            auto_fetch_interval: 5000,
            fetch_reset_af: true,

            notification_len: 3,

            nekosbest_image_cat: NekosbestImageCategories::Waifu
        }
    }
}



// The most important datas that the app uses
pub struct AppData {
    pub current_site: Option<Site>,
    pub stored_sites: StoredSites,
    pub notifications: Vec<Notification>,
    pub clipboard: Option<Clipboard>,
    pub sample_url: &'static str,
    pub file_url: &'static str,
    pub image: Option<FetchedImage>,
    pub zoom: f32,
    pub tags: &'static str,
    pub settings: Settings,
    pub states: States,

    pub image_history: Vec<FetchedImage>,

    pub local_config_dir: Option<PathBuf>,
    pub local_data_dir: Option<PathBuf>,

    pub konachan_tags: Option<Vec<KonachanTag>>,
    pub site_icons: HashMap<Sites, Handle>
}
impl Default for AppData {
    fn default() -> Self {
        AppData {
            current_site: None,
            stored_sites: StoredSites::default(),
            notifications: Vec::new(),
            clipboard: None,
            sample_url: "",
            file_url: "",
            image: None,
            zoom: 1.0,
            tags: "",
            settings: Settings::default(),
            states: States::default(),

            image_history: Vec::new(),

            local_config_dir: None,
            local_data_dir: None,

            konachan_tags: None,
            site_icons: HashMap::from([
                (Sites::NekosMoe, Handle::from_bytes(Bytes::from_static(NEKOSMOE_ICON))),
                (Sites::NekosBest, Handle::from_bytes(Bytes::from_static(NEKOSBEST_ICON))),
                (Sites::WaifuIm, Handle::from_bytes(Bytes::from_static(WAIFUIM_ICON))),
                (Sites::Konachan, Handle::from_bytes(Bytes::from_static(KONACHAN_ICON))),
            ])
        }
    }
}



/// The app
pub struct App {
    pub fetcher: Fetcher,
    pub appdata: AppData,
    pub config: Option<Config>,
    pub error: Option<String>,
}


impl App {
    /// Initialize the iced app
    pub fn new(fetcher: Fetcher) -> (Self, Task<Message>) {
        debug!("Entered App::new");

        let (local_config_dir, local_data_dir) = get_local_paths()
            .map_err(|err| {
                let err = err.context("Failed to create local directories");
                error!(&err);
                err
            }).ok()
            .map(|(cfg, data)| {(
                cfg.map_err(|err| {
                    error!(&err); err
                }).ok(),
                data.map_err(|err| {
                    error!(&err); err
                }).ok()
            )})
            .unzip();

        let (local_config_dir, local_data_dir) = (
            local_config_dir.flatten().map(|p| p.join(APP_NAME)),
            local_data_dir.flatten().map(|p| p.join(APP_NAME))
        );

        // Initialize the config handler
        let config = if let Some(config_dir) = local_config_dir.clone() {
            match Config::new(config_dir) {
                Ok(val) => Some(val),
                Err(err) => {
                    error!(err.context("Error while loading config"));
                    info!("Using default config. Saving the settings to file will also be disabled.");
                    None
                },
            }
        } else {
            error!("Couldn't get the local config directory");
            info!("Using default config. Saving the settings to file will also be disabled.");
            None
        };

        // Try to read the config, or fall back to the default
        let settings = if let Some(config) = &config {
            match config.read_config() {
                Ok(settings) => {
                    debug!("Parsed config:\n{:#?}", settings);
                    settings
                }
                Err(err) => {
                    error!( err.context("Failed to load configuration file") );
                    warn!("Using default configuration.");

                    let settings = Settings::default();

                    // Back up the previous config
                    let bak_file = config.file_path.with_added_extension("bak");

                    let copy_result = fs::copy(&config.file_path, &bak_file);
                    if let Err(err) = copy_result {
                        let err = anyhow!(err).context("Failed to create backup");
                        error!(err);
                        warn!("The previous configuration will not be overwritten. Save the settings if you want to overwrite it.");
                    }
                    else {
                        info!("Backed up the previous configuration as '{}'", bak_file.to_string_lossy().to_string());
                        // Save the default config
                        if let Err(err) = config.save_config(&settings) {
                            error!( err.context("Failed to overwrite previous configuration") );
                        }
                    }

                    settings
                }
            }
        } else {
            Settings::default()
        };

        let starting_site = settings.current_site.map(|s| s.site(fetcher.clone()));



        // Decide the startup tasks
        let fetch_on_startup = match settings.fetch_on_startup {
            true => Task::done(Message::FetchImage),
            false => Task::none()
        };

        let load_tags_on_startup = match settings.load_tags_on_startup {
            true => Task::done(Message::LoadKonachanTagsFromFile),
            false => Task::none()
        };

        let startup_task = Task::batch(vec![
            fetch_on_startup,
            load_tags_on_startup,
        ]);


        let mut appdata = AppData {
            settings,
            current_site: starting_site,

            local_config_dir,
            local_data_dir,

            ..Default::default()
        };

        // Set the inputs default values
        appdata.states.auto_fetch_int_input = (appdata.settings.auto_fetch_interval / 1000).to_string();

        // return the task together with Self, this way it will run as the app starts.
        (App {
            fetcher,
            appdata: appdata,
            config,
            error: None,
        },
        startup_task)
    }

    /// The update loop logic of the app
    pub fn update(app: &mut App, message: Message) -> Task<Message> {
        update::update(app, message)
    }

    pub fn view(&self) -> Element<'_, Message> {
        view(self)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // A subscription that listens to keypresses
        let key_listener = iced::keyboard::listen()
                .filter_map(|keyboard_event| {
                    match keyboard_event {
                        KeyReleased { key, modified_key:_, physical_key, location:_, modifiers } => {
                            Some(Message::KeyPressed(key, modifiers, physical_key))
                        },
                        _ => None
                    }
                });

        let autofetch_countdown = if self.appdata.settings.auto_fetch
            && let Some(current_site) = self.appdata.settings.current_site
            && current_site != Sites::NekosBest {
                iced::time::every(Duration::from_secs(1))
                    .with(current_site) // A random value that resets the subscription when the site changes
                    .with(self.appdata.settings.auto_fetch_interval)
                    .with(self.appdata.states.reset_af_countdown)
                    .map(|_| Message::AutofetchTick)
            } else {
                Subscription::none()
            };

        let tick = iced::time::every(Duration::from_millis(200))
            .map(|_| Message::Tick);

        // Run multiple subscriptions at the same time
        Subscription::batch([key_listener, autofetch_countdown, tick])
    }

    // pub fn theme(&self) -> Theme { Theme::TokyoNight }
}


/// Returns (config_dir, data_dir)
pub fn get_local_paths() -> Result<(Result<PathBuf>, Result<PathBuf>)> {
    let local_config_dir = config_local_dir()
        .or_else(home_dir)
        .context("Failed to get local config directory");

    let local_data_dir = data_local_dir()
        .or_else(home_dir)
        .context("Failed to get local data directory");

    if let Ok(cfg_dir) = &local_config_dir {
        fs::create_dir_all(cfg_dir).context("Failed to create directories")?;
    }
    if let Ok(data_dir) = &local_data_dir {
        fs::create_dir_all(data_dir).context("Failed to create directories")?;
    }

    Ok((local_config_dir, local_data_dir))
}