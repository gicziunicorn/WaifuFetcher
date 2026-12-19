#![allow(unused)]
use anyhow::{Context, Result};
use arboard::{Clipboard, ImageData};
use bytes::Bytes;
use dirs::{config_local_dir, data_local_dir, home_dir};
use iced::{
    Task, Vector, keyboard::{
        Key::{self, Character as CharacterKey, Named as NamedKey}, Modifiers, key::{self, Code, Named as NamedKeys}
    }, widget::{image::Handle, operation}
};
use image::{GenericImageView, guess_format};
use tokio::time::sleep;
use tracing::{debug, info};
use waifu_api::{error::FetchResult, sites::{Post, Rating, konachan::{KonachanRating, KonachanTag}, nekosbest::NekosbestImageCategories}};
use std::{
    borrow::Cow, fs, path::PathBuf, time::{Duration, Instant}
};
use rfd::AsyncFileDialog;
use waifu_api::sites::{Site, Sites};

use crate::{
    APP_NAME, app::{App, AppData, CustomKonachanRating, CustomRating, FetchedImage, KonachanTags, Notification, NotificationType, notify}, components::dropdown::DropdownAction, error, update::Message::Notify,
};


// Messages that the application uses to notify itself and handle tasks.
#[derive(Debug, Clone)]
pub enum Message {
    /// Do nothing
    None,
    /// Post a notification
    Notify(String),
    /// Delete old notifications
    NotificationEnd,
    /// An periodic event for the autofetch that fires on every second, relative to it's starting time
    AutofetchTick,
    /// An periodic event that fires on every 200ms to update values for the ui
    /// or can be called to update the ui
    Tick,
    /// Let the user pick a folder
    PickFolder,
    /// Set the path where the pictures will be saved
    PathSelected(Result<PathBuf, String>),
    /// Fetch an image
    FetchImage,
    /// Handle things after the image was fetched
    FetchedImage( Result<FetchedImage, String>, Site, f32 ),
    /// Copy some text to the clipboard
    Copy(&'static str),
    /// Copy the current image to the clipboard
    CopyImage,
    /// Save the current image
    SaveImage,
    SaveImageFromHistory(usize),
    LoadImageFromHistory(usize),

    FetchKonachanTags,
    LoadKonachanTags(Result<Vec<KonachanTag>, String>),
    SaveKonachanTagsToFile,
    LoadKonachanTagsFromFile,
    LoadedKonachanTagsFromFile(Result<Vec<KonachanTag>, String>),

    UpdateTagSuggestions(String),
    AutocompleteTag(bool),

    /// Smaller interactions with interactable elements (inputs, togglers, etc...)
    Interaction(Interaction),

    KeyPressed(Key, Modifiers, key::Physical),
    SettingsMenuFocused(bool),
    SetViewerScale(f32),
    ChangeViewerScale(i8),
    SetViewerOffset(Vector),
    ChangeImageOpacity(f32),
    SaveSettings,
}


#[derive(Debug, Clone)]
pub enum Interaction {
    SiteDropdown(DropdownAction<Sites>),
    NekosbestCategoryDd(DropdownAction<NekosbestImageCategories>),

    ToggleSettingsMenu,
    ToggleSiteSettingsMenu,
    ToggleTagEditorMenu,

    ToggleAutoFetch,
    AutoFetchIntervalInput(String),
    AutoFetchIntervalSubmit,

    ToggleFetchOnStartup,
    ToggleFetchOnSiteChange,
    ToggleRemoveImageOnFetch,
    ToggleLoadTagsOnStartup,

    ChooseRating(DropdownAction<CustomRating>),
    ChooseKonachanRating(DropdownAction<CustomKonachanRating>),

    KonachanTagsInput(String),
    KonachanTagsInputSubmit,
    KonachanTagListHover(usize),
    KonachanTagListHoverEnd,
    KonachanDeleteTag(usize),
    KonachanEditTag(usize),

    ImageHistoryHover(usize),
    ImageHistoryHoverOff(usize)
}


pub fn update(app: &mut App, message: Message) -> Task<Message> {
    let appdata = &mut app.appdata;

    match message {
        // Do nothing
        Message::None => Task::none(),
        // Post a notification
        Message::Notify(msg) => {
            if appdata.notifications.len() >= 5 {
                appdata.notifications.remove(0);
            }

            let notif = Notification {
                message: msg,
                ntype: NotificationType::Error
            };

            appdata.notifications.push(notif);

            // Delete the notification after n secs
            let len = appdata.settings.notification_len;
            Task::perform(
                async move { sleep(Duration::from_secs(len)).await; },
                |_| { Message::NotificationEnd }
            )
        },
        Message::NotificationEnd => {
            // remove the first notification
            if appdata.notifications.len() > 0 {
                appdata.notifications.remove(0);
            }
            Task::none()
        },

        // An event for the autofetch that fires on every second, relative to it's starting time
        Message::AutofetchTick => {
            // Check if the app should auto fetch and if the current site is supported
            if let Some(current_site) = appdata.settings.current_site
            && current_site == Sites::NekosBest {
                return Task::none();
            }

            let next = appdata.states.next_auto_fetch - 1000;

            if next == 0 {
                appdata.states.next_auto_fetch = appdata.settings.auto_fetch_interval;
                return Task::done(Message::FetchImage);
            }

            appdata.states.next_auto_fetch = next;
            Task::none()
        },
        // An periodic event that fires on every 200ms to update values for the ui
        Message::Tick => {
            appdata.states.ratelimit_reset = if let Some(site) = &appdata.current_site {
                site.get_ratelimit_reset()
                    .map(|date| {
                        let remaining = date.saturating_duration_since(Instant::now());
                        let seconds = if remaining.subsec_millis() >= 500 {
                                remaining.as_secs() + 1
                            } else {
                                remaining.as_secs()
                            };
                        seconds
                    })
            }
            else { None };

            Task::none()
        },

        // Handle key presses
        Message::KeyPressed(key, mods, physical) => {
            //debug!("Key pressed: {:?}", key);

            match physical {
                key::Physical::Code(code) => {
                    match code {
                        Code::F1 => Task::done(Message::Interaction(Interaction::ToggleSettingsMenu)),
                        Code::F2 => Task::done(Message::Interaction(Interaction::ToggleSiteSettingsMenu)),
                        Code::F3 if appdata.settings.current_site == Some(Sites::Konachan) => Task::done(Message::Interaction(Interaction::ToggleTagEditorMenu)),

                        Code::ArrowUp => Task::done(Message::ChangeViewerScale(1)),
                        Code::ArrowDown => Task::done(Message::ChangeViewerScale(-1)),
                        Code::NumpadAdd => Task::done(Message::ChangeImageOpacity(0.1)),
                        Code::NumpadSubtract => Task::done(Message::ChangeImageOpacity(-0.1)),

                        Code::KeyC if mods == Modifiers::CTRL => Task::done(Message::CopyImage),
                        Code::KeyR if mods == Modifiers::CTRL => Task::done(Message::FetchImage),

                        Code::Tab => operation::is_focused("tag_input").map(Message::AutocompleteTag),

                        _ => Task::none()
                    }
                },
                _ => Task::none()
            }
        }

        // Let the user pick a folder
        Message::PickFolder => {
            debug!("Launching file picker");
            Task::perform(
                async {
                    AsyncFileDialog::new()
                        .pick_folder()
                        .await
                },
                |file_handle| {
                    let result = file_handle.ok_or(String::from("No folder path received from the filepicker."))
                        .map(|f| f.path().to_owned());
                    Message::PathSelected(result)
                }
            )
        }
        // Set the path where the pictures will be saved
        Message::PathSelected(Ok(path)) => {
            let path_s = path.to_string_lossy().into_owned();

            appdata.settings.image_save_path = path;

            debug!("Path selected: {}", path_s);
            Task::done( Notify(format!("Set path to: {path_s}")) )
        }
        Message::PathSelected(Err(err)) => {
            error!(err);
            Task::none()
        }


        // Fetch an image
        Message::FetchImage => {
            if let Some(current_site) = &appdata.current_site {
                appdata.states.disable_fetch = true;

                // Measure the time of fetching
                let timer = Instant::now();

                let mut site = current_site.clone();
                let fetcher = app.fetcher.clone();
                let nekosbest_cat = appdata.settings.nekosbest_image_cat;
                let rating = appdata.settings.rating.clone();
                let konachantags = appdata.settings.konachan_user_tags.clone();
                let konachan_rating = appdata.settings.konachan_rating.clone();

                let old_image = appdata.image.clone();
                // if appdata.settings.remove_image_while_fetching && let Some(image) = appdata.image.clone() {
                //     if appdata.image_history.len() >= 5 {
                //         appdata.image_history.remove(0);
                //     }
                //     appdata.image_history.push(image);
                //     appdata.image = None;
                // }

                if appdata.settings.auto_fetch && appdata.settings.fetch_reset_af {
                    appdata.states.next_auto_fetch = appdata.settings.auto_fetch_interval;
                    appdata.states.reset_af_countdown = !appdata.states.reset_af_countdown;
                }

                Task::perform(
                    async move {
                        // Fetch a post
                        let res: FetchResult<Post> = match &mut site {
                            Site::NekosBest(nekosbest) => {
                                let post = nekosbest.get_random_posts_with_category(nekosbest_cat.into(), 1).await
                                    .map(|mut res| res.results.remove(0))
                                    .map(Into::into);
                                post
                            }
                            Site::Konachan(konachan) => {
                                let rating = match konachan_rating {
                                    CustomKonachanRating::All => String::new(),
                                    _ => format!(" rating:{}", konachan_rating)
                                };

                                let tags = if konachantags.is_empty() {
                                    if rating == "" { None } else { Some(rating) }
                                } else {
                                    let user_tags = konachantags.join(" ");
                                    Some(format!("{}{rating}", user_tags))
                                };

                                konachan.get_random_posts(1, tags).await
                                    .map(|mut posts| posts.results.remove(0))
                                    .map(Into::into)
                            }
                            _ => {
                                site.get_random_posts(1, rating.is_nsfw()).await
                                    .map(|mut posts| posts.remove(0))
                                    .map(Into::into)
                            }
                        };

                        // If the post was fetched, fetch an image, else return the error
                        let result: FetchResult<(Post, Bytes)> = match res {
                            Ok(post) => {
                                fetcher.fetch_image(&post.image_url).await
                                    .map(|bytes| (post, bytes))
                            },
                            Err(e) => Err(e),
                        };

                        let res_time = timer.elapsed().as_secs_f32();

                        (result, site, res_time) // return the site, since its fields could've been modified (like the ratelimits)
                    },
                    |(result, site, res_time)| {
                        // Create an image handle and the dynamicimage from the bytes or get the error
                        let result = result.context("Failed to fetch image")
                            .and_then(|(post, bytes)| {
                                // debug!("Received post: {post:#?}");

                                let format = guess_format(&bytes)
                                    .context("Failed to determine image format")?;

                                let decoded = image::load_from_memory(&bytes)
                                    .context("Failed to decode image")?;

                                let (width, height) = decoded.dimensions();

                                let thumbnail = decoded.thumbnail(272, 153).to_rgba8();
                                let thumbnail = Handle::from_rgba(
                                    thumbnail.width(),
                                    thumbnail.height(),
                                    thumbnail.into_raw(),
                                );

                                let handle = Handle::from_bytes(bytes.clone());


                                let image = FetchedImage {
                                    id: post.id,
                                    bytes,
                                    handle,
                                    width,
                                    height,
                                    format,
                                    thumbnail,
                                };

                                Ok(image)
                        });

                        // If any, log the full error, then only forward it's message (bc anyhow::Error isn't Clone)
                        let final_result = result.map_err(|err| {
                            error!(&err);
                            format!("{err}")
                        });

                        // Have to forward the site too, because self (appdata) can't be modified in this closure
                        Message::FetchedImage(final_result, site, res_time)
                    }
                )
            }
            else {
                Task::done( Message::Notify("No site selected".to_string()) )
            }
        }
        Message::FetchedImage(result, site, res_time) => {
            // The site could've been modified
            appdata.current_site = Some(site);
            appdata.states.response_time = res_time;

            let task = match result {
                Ok(fetched_image) => {
                    // if !appdata.settings.remove_image_while_fetching && let Some(image) = appdata.image.clone() {
                    //     if appdata.image_history.len() >= 5 {
                    //         appdata.image_history.remove(0);
                    //     }
                    //     appdata.image_history.push(image);
                    // }
                    if appdata.image_history.len() >= 5 {
                        appdata.image_history.remove(0);
                    }
                    appdata.image_history.push(fetched_image.clone());
                    appdata.image = Some(fetched_image);
                    Task::none()
                }
                Err(err) => Task::done(Message::Notify(err))
            };

            appdata.states.disable_fetch = false;
            task
        }
        // Save the current image
        Message::SaveImage => {
            if let Some(image) = &appdata.image {
                // Get the name and extension of the image from `ImageFormat` and construct the path
                let name = &image.id;
                let ext = image.format.extensions_str()[0];
                let path = appdata.settings.image_save_path.join(format!("{name}.{ext}"));

                let image_copy = image.clone();
                return Task::perform(
                    async move {
                        debug!("Saving image as {:?}", path);
                        // Enclose the operation inside tokio's blocking pool
                        tokio::task::spawn_blocking(move || {
                            fs::write(&path, &image_copy.bytes)
                                .map(|_| path.to_string_lossy().into_owned()) // return the path
                                .context("Failed to save image")
                        })
                        .await
                        .context("Failed to save image")
                    },
                    |result| {
                        match result.flatten() {
                            Ok(path) => {
                                let msg = format!("Saved image as {path}");
                                Message::Notify(msg)
                            },
                            Err(err) => {
                                error!(&err);
                                Message::Notify(err.to_string())
                            }
                        }
                    }
                )
            }
            Task::none()
        }
        Message::SaveImageFromHistory(i) => {
            if let Some(image) = appdata.image_history.get(i) {
                // Get the name and extension of the image from `ImageFormat` and construct the path
                let name = &image.id;
                let ext = image.format.extensions_str()[0];
                let path = appdata.settings.image_save_path.join(format!("{name}.{ext}"));

                let image_copy = image.clone();
                return Task::perform(
                    async move {
                        debug!("Saving image as {:?}", path);
                        // Enclose the operation inside tokio's blocking pool
                        tokio::task::spawn_blocking(move || {
                            fs::write(&path, &image_copy.bytes)
                                .map(|_| path.to_string_lossy().into_owned()) // return the path
                                .context("Failed to save image")
                        })
                        .await
                        .context("Failed to save image")
                    },
                    |result| {
                        match result.flatten() {
                            Ok(path) => {
                                let msg = format!("Saved image as {path}");
                                Message::Notify(msg)
                            },
                            Err(err) => {
                                error!(&err);
                                Message::Notify(err.to_string())
                            }
                        }
                    }
                )
            }
            Task::none()
        }
        Message::LoadImageFromHistory(i) => {
            if let Some(image) = appdata.image_history.get(i) && appdata.image.as_ref() != Some(image) {
                appdata.image = Some(image.clone());
            }
            Task::none()
        }

        Message::CopyImage => {
            if let Some(clipboard) = &mut appdata.clipboard {
                if let Some(image) = &appdata.image {
                    // Load the image
                    let result = image::load_from_memory_with_format(&image.bytes, image.format).context("Failed to decode image")
                        .and_then(|image| {
                            // Convert it to rgba and get the size
                            let rgba = image.to_rgba8();
                            let (width, height) = rgba.dimensions();

                            clipboard.set_image(ImageData {
                                width: width as usize,
                                height: height as usize,
                                bytes: Cow::Owned(rgba.into_raw()),
                            })?;

                            Ok(())
                        });

                    if let Err(err) = result {
                        error!(&err);
                        return Task::done(notify(err.to_string()));
                    }

                    Task::done(notify("Copied image to clipboard!"))
                }
                else {
                    Task::none()
                }
            }
            else {
                let clipboard = Clipboard::new().context("Failed to access the clipboard");
                match clipboard {
                    Ok(val) => {
                        appdata.clipboard = Some(val);
                        // Try again
                        return Task::done(Message::CopyImage);
                    },
                    Err(err) => {
                        error!(&err);
                        return Task::done(notify(err.to_string()));
                    }
                }
            }
        },
        Message::Copy(text) => {
            if let Some(clipboard) = &mut appdata.clipboard {
                let c = clipboard.set_text(text)
                    .context("Failed to copy text");

                if let Err(err) = c {
                    error!(&err);
                    return Task::done(notify(err.to_string()));
                }

                return Task::done(notify("Text copied to clipboard"));
            }
            else {
                // Try to access the clipboard
                let clipboard = Clipboard::new().context("Failed to access the clipboard");
                match clipboard {
                    Ok(val) => {
                        // Try again
                        appdata.clipboard = Some(val);
                        return Task::done(Message::Copy(text));
                    },
                    Err(err) => {
                        error!(&err);
                        return Task::done(notify(err.to_string()));
                    }
                }
            }
        },


        Message::FetchKonachanTags => {
            if let Some(site) = appdata.current_site.clone() {
                match site {
                    Site::Konachan(konachan) => {
                        Task::perform(async move {
                            konachan.get_all_tags_filtered().await
                        },
                        |result| {
                            let result = result.context("Failed to fetch tags").map_err(|err| {
                                error!(&err);
                                err.to_string()
                            });

                            Message::LoadKonachanTags(result)
                        })
                    }
                    _ => Task::none(),
                }
            }
            else { Task::none() }
        }
        Message::LoadKonachanTags(result) => {
            match result {
                Ok(tags) => {
                    appdata.konachan_tags = Some(tags);
                    Task::done(notify("Loaded tags!"))
                },
                Err(err) => Task::done(notify(err)),
            }
        }
        Message::SaveKonachanTagsToFile => {
            if let Some(tags) = appdata.konachan_tags.clone() {
                if let Some(local_data_dir) = appdata.local_data_dir.clone() {
                    Task::perform(
                        async move {
                            let path = local_data_dir.join("tags.toml");

                            let tags = KonachanTags { tags };

                            let toml = toml::to_string(&tags).context("Failed to parse tags")?;

                            debug!("Saving tags as {:?}", path);

                            tokio::task::spawn_blocking(move || {
                                fs::write(&path, &toml)
                                    .map(|_| path.to_string_lossy().into_owned()) // return the path
                                    .context("Failed to write to file")
                            })
                            .await
                            .context("Failed to save tags")
                        },
                        |result| {
                            match result.flatten() {
                                Ok(path) => {
                                    let msg = format!("Saved tags to {path}");
                                    Message::Notify(msg)
                                },
                                Err(err) => {
                                    error!(&err);
                                    Message::Notify(err.to_string())
                                }
                            }
                        }
                    )
                } else {
                    Task::done(notify("The local data directory is inacessible!"))
                }
            } else {
                Task::done(notify("The tags aren't loaded!"))
            }
        }
        Message::LoadKonachanTagsFromFile => {
            if let Some(local_data_dir) = appdata.local_data_dir.clone() {
                Task::perform(
                    async move {
                        let path = local_data_dir.join("tags.toml");

                        debug!("Reading tags from {:?}", path);

                        tokio::task::spawn_blocking(move || {
                            fs::read(&path)
                                .map(|contents| toml::from_slice::<KonachanTags>(&contents)
                                    .map(|v| v.tags)
                                    .context("Failed to parse file data")
                                )
                                .context("Failed to read file")
                                .flatten()
                        })
                        .await
                        .context("Failed to read file")
                    },
                    |result| {
                        let result = result.flatten()
                            .map_err(|err| {
                                let err = err.context("Failed to load tags from file");
                                error!(&err);
                                err.to_string()
                            });
                        Message::LoadedKonachanTagsFromFile(result)
                    }
                )
            } else {
                Task::done(notify("The local data directory is inacessible!"))
            }
        }
        Message::LoadedKonachanTagsFromFile(result) => {
            Task::done(match result {
                Ok(tags) => {
                    appdata.konachan_tags = Some(tags);
                    debug!("Loaded tags.");
                    notify("Loaded tags from file")
                },
                Err(err) => {
                    error!(&err);
                    notify(err.to_string())
                }
            })
        }

        Message::UpdateTagSuggestions(val) => {
            if val == "" {
                appdata.states.suggested_konachan_tags = Vec::new();
                return Task::none();
            }

            if let Some(konachan_tags) = &appdata.konachan_tags {
                let query = val.to_lowercase();

                let mut suggestions: Vec<usize> = konachan_tags.iter()
                    .enumerate()
                    .filter(|(_, tag)| tag.lowercase_name.contains(&query))
                    .map(|(index, _)| index)
                    .collect();

                suggestions.sort_unstable_by(|&a, &b| {
                    let tag_a = &konachan_tags[a];
                    let tag_b = &konachan_tags[b];

                    // Prefix matches first
                    let a_starts = tag_a.lowercase_name.starts_with(&query);
                    let b_starts = tag_b.lowercase_name.starts_with(&query);

                    b_starts.cmp(&a_starts)
                        // Then popularity (descending)
                        .then_with(|| tag_b.count.cmp(&tag_a.count))
                });

                suggestions.truncate(6);

                appdata.states.suggested_konachan_tags = suggestions;
            }

            Task::none()
        }
        Message::AutocompleteTag(focused) => {
            if focused && let Some(tags) = &appdata.konachan_tags && appdata.states.suggested_konachan_tags.len() > 0 {
                let right_idx = appdata.states.suggested_konachan_tags[0].clone();
                let right = tags[right_idx].clone();
                appdata.states.konachan_user_tag = right.name;
                return operation::move_cursor_to_end("tag_input");
            }

            Task::none()
        }


        Message::SettingsMenuFocused(is_focused) => {
            appdata.states.settings_menu_focused = is_focused;
            Task::none()
        }
        Message::SetViewerScale(scale) => {
            appdata.states.zoom = scale;
            Task::none()
        }
        Message::ChangeViewerScale(r) => {
            if r > 0 && appdata.states.zoom < appdata.settings.image_max_scale {
                appdata.states.zoom *= 1.0 + appdata.settings.image_scale_step
            } else
            if r < 0 && appdata.states.zoom > appdata.settings.image_min_scale {
                appdata.states.zoom /= 1.0 + appdata.settings.image_scale_step;
            }

            Task::none()
        }
        Message::SetViewerOffset(offset) => {
            appdata.states.image_offset = offset;
            Task::none()
        }
        Message::ChangeImageOpacity(change) => {
            appdata.settings.image_opacity = (appdata.settings.image_opacity + change).clamp(0.0, 1.0);
            Task::none()
        }
        Message::SaveSettings => {
            if let Some(config) = &app.config {
                match config.save_config(&appdata.settings) {
                    Err(err) => { tracing::error!("Failed to save current configuration: {}", err); }
                    _ => { info!("Saved current configuration.") }
                }
            }
            Task::none()
        }

        Message::Interaction(interaction) => {
            match interaction {
                // Handle actions from the site chooser dropdown
                Interaction::SiteDropdown(action) => {
                    match action {
                        DropdownAction::Toggle(open_state) => {
                            close_every_dropdown(appdata);
                            appdata.states.site_dropdown_open = open_state;
                            return Task::none();
                        }
                        DropdownAction::Select(chosen_value) => {
                            appdata.states.site_dropdown_open = false;
                            if Some(chosen_value) == appdata.settings.current_site { return Task::none(); }

                            let stored_sites = &mut appdata.stored_sites;

                            if let Some(current_site) = appdata.current_site.clone() {
                                // Store the previous site
                                match current_site {
                                    Site::NekosMoe(s) => stored_sites.nekosmoe = Some(s),
                                    Site::NekosBest(s) => stored_sites.nekosbest = Some(s),
                                    Site::WaifuIm(s) => stored_sites.waifuim = Some(s),
                                    Site::Konachan(s) => stored_sites.konachan = Some(s),
                                };
                            }

                            // Get the new site and check if it has been stored
                            let site = match chosen_value {
                                Sites::NekosMoe => {
                                    if let Some(s) = stored_sites.nekosmoe.clone() {
                                        Site::NekosMoe(s)
                                    } else {
                                        // Create a new instance of the site
                                        chosen_value.site(app.fetcher.clone())
                                    }
                                },
                                Sites::NekosBest => {
                                    if let Some(s) = stored_sites.nekosbest.clone() {
                                        Site::NekosBest(s)
                                    } else {
                                        chosen_value.site(app.fetcher.clone())
                                    }
                                },
                                Sites::WaifuIm => {
                                    if let Some(s) = stored_sites.waifuim.clone() {
                                        Site::WaifuIm(s)
                                    } else {
                                        chosen_value.site(app.fetcher.clone())
                                    }
                                },
                                Sites::Konachan => {
                                    if let Some(s) = stored_sites.konachan.clone() {
                                        Site::Konachan(s)
                                    } else {
                                        chosen_value.site(app.fetcher.clone())
                                    }
                                },
                            };

                            // Update the site in settings
                            appdata.settings.current_site = Some(chosen_value);
                            // Update the site
                            appdata.current_site = Some(site);

                            // Reset the af timer
                            if chosen_value == Sites::NekosBest {
                                appdata.states.next_auto_fetch = 0;
                            } else {
                                appdata.states.next_auto_fetch = appdata.settings.auto_fetch_interval;
                            }

                            // Update the ui to make the switching look smoother
                            return Task::batch([
                                Task::done(Message::Tick),
                                if appdata.settings.fetch_on_site_change {Task::done(Message::FetchImage)} else {Task::none()}
                            ]);
                        }
                    }
                }
                Interaction::NekosbestCategoryDd(action) => {
                    match action {
                        DropdownAction::Toggle(open_state) => {
                            close_every_dropdown(appdata);
                            appdata.states.category_dropdown_open = open_state;
                        }
                        DropdownAction::Select(value) => {
                            appdata.states.category_dropdown_open = false;
                            appdata.settings.nekosbest_image_cat = value;
                        }
                    }

                    Task::none()
                }

                Interaction::ToggleSettingsMenu => {
                    appdata.states.in_settings = !appdata.states.in_settings;
                    appdata.states.in_site_settings = false;
                    appdata.states.site_dropdown_open = false;
                    close_every_dropdown(appdata);
                    Task::none()
                }
                Interaction::ToggleSiteSettingsMenu => {
                    appdata.states.in_site_settings = !appdata.states.in_site_settings;
                    appdata.states.in_settings = false;
                    appdata.states.site_dropdown_open = false;
                    close_every_dropdown(appdata);
                    Task::none()
                }
                Interaction::ToggleTagEditorMenu => {
                    appdata.states.in_tag_editor = !appdata.states.in_tag_editor;
                    appdata.states.site_dropdown_open = false;
                    close_every_dropdown(appdata);
                    operation::focus("tag_input")
                }

                Interaction::ToggleAutoFetch => {
                    // reset the timer
                    if let Some(current_site) = appdata.current_site.clone().map(|s| s.into_sites())
                    && current_site != Sites::NekosBest {
                        appdata.states.next_auto_fetch = appdata.settings.auto_fetch_interval;
                    } else {
                        appdata.states.next_auto_fetch = 0;
                    }

                    appdata.settings.auto_fetch = !appdata.settings.auto_fetch;
                    Task::none()
                }
                Interaction::AutoFetchIntervalInput(input) => {
                    if input.len() <= 4 && (input.parse::<u64>().is_ok() || input == "") {
                        appdata.states.auto_fetch_int_input = input;
                    }

                    Task::none()
                }
                Interaction::AutoFetchIntervalSubmit => {
                    let input = &appdata.states.auto_fetch_int_input;

                    if input == "" {
                        appdata.states.auto_fetch_int_input = (appdata.settings.auto_fetch_interval / 1000).to_string();
                        return Task::none();
                    }

                    let Ok(parsed_input) = input.parse::<u64>() else {
                        return Task::done(notify("Failed to parse input!"));
                    };

                    if parsed_input < 1 {
                        return Task::done(notify("Value can't be smaller than one!"));
                    }

                    let interval = parsed_input * 1000;

                    appdata.settings.auto_fetch_interval = interval;
                    appdata.states.next_auto_fetch = interval;

                    Task::none()
                }

                Interaction::ToggleFetchOnStartup => {
                    appdata.settings.fetch_on_startup = !appdata.settings.fetch_on_startup;
                    Task::none()
                },
                Interaction::ToggleFetchOnSiteChange => {
                    appdata.settings.fetch_on_site_change = !appdata.settings.fetch_on_site_change;
                    Task::none()
                }
                Interaction::ToggleRemoveImageOnFetch => {
                    appdata.settings.remove_image_while_fetching = !appdata.settings.remove_image_while_fetching;
                    Task::none()
                }
                Interaction::ToggleLoadTagsOnStartup => {
                    appdata.settings.load_tags_on_startup = !appdata.settings.load_tags_on_startup;
                    Task::none()
                }

                Interaction::ChooseRating(action) => {
                    match action {
                        DropdownAction::Toggle(open_state) => {
                            close_every_dropdown(appdata);
                            appdata.states.rating_dropdown_open = open_state;
                        }
                        DropdownAction::Select(chosen_value) => {
                            appdata.states.rating_dropdown_open = false;
                            appdata.settings.rating = chosen_value;
                        }
                    }
                    Task::none()
                }
                Interaction::ChooseKonachanRating(action) => {
                    match action {
                        DropdownAction::Toggle(open_state) => {
                            close_every_dropdown(appdata);
                            appdata.states.rating_dropdown_open = open_state;
                        }
                        DropdownAction::Select(chosen_value) => {
                            appdata.states.rating_dropdown_open = false;
                            appdata.settings.konachan_rating = chosen_value;
                        }
                    }
                    Task::none()
                }

                Interaction::KonachanTagsInput(val) => {
                    if val.contains(" ") { return Task::none() }

                    appdata.states.konachan_user_tag = val.clone();

                    Task::done(Message::UpdateTagSuggestions(val))
                }
                Interaction::KonachanTagsInputSubmit => {
                    let tag = &appdata.states.konachan_user_tag;
                    if tag == "" { return Task::none(); }

                    if let Some(edit_idx) = appdata.states.konachan_editing_tag && edit_idx < appdata.settings.konachan_user_tags.len() {
                        appdata.settings.konachan_user_tags[edit_idx] = tag.clone();
                        appdata.states.konachan_editing_tag = None;
                    } else {
                        appdata.settings.konachan_user_tags.push(tag.clone());
                    }

                    appdata.states.suggested_konachan_tags = Vec::new();
                    appdata.states.konachan_user_tag = String::new();

                    Task::none()
                }

                Interaction::KonachanTagListHover(i) => {
                    appdata.states.konachan_tag_list_hovered_index = i;
                    Task::none()
                }
                Interaction::KonachanTagListHoverEnd => {
                    appdata.states.konachan_tag_list_hovered_index = 0;
                    Task::none()
                }
                Interaction::KonachanDeleteTag(i) => {
                    if i < appdata.settings.konachan_user_tags.len() {
                        if let Some(edit_idx) = appdata.states.konachan_editing_tag {
                            if edit_idx == i {
                                appdata.states.konachan_editing_tag = None;
                            }
                            else if edit_idx > i {
                                appdata.states.konachan_editing_tag = Some(edit_idx-1);
                            }
                        }
                        appdata.settings.konachan_user_tags.remove(i);
                    }
                    Task::none()
                }
                Interaction::KonachanEditTag(i) => {
                    if i >= appdata.settings.konachan_user_tags.len() { return Task::none(); }

                    let tag = appdata.settings.konachan_user_tags[i].clone();
                    appdata.states.konachan_editing_tag = Some(i);
                    appdata.states.konachan_user_tag = tag.clone();

                    // Focus the text input
                    Task::batch(vec![
                        operation::focus("tag_input"),
                        Task::done(Message::UpdateTagSuggestions(tag))
                    ])
                }

                Interaction::ImageHistoryHover(i) => {
                    appdata.states.image_history_hover = i;
                    Task::none()
                }
                Interaction::ImageHistoryHoverOff(i) => {
                    if appdata.states.image_history_hover == i {
                        appdata.states.image_history_hover = 0;
                    }
                    Task::none()
                }
            }
        }
    }
}


fn close_every_dropdown(appdata: &mut AppData) {
    appdata.states.site_dropdown_open = false;
    appdata.states.category_dropdown_open = false;
    appdata.states.rating_dropdown_open = false;
}