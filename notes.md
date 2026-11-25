need a new name...

features:
 - nekos.moe fetch
 - fetch on a background thread
 - refetch image in app
 - select a folder
 - save the current image to the folder
 - the image viewer's state is now handled by the app, not reseting on rerender
 - logging to a file (info level) and to the console (warn level), and keeping two log files
 - env log

 - keybind subscription function
 - timer for fetching


To fix:
 - first fetch takes longer (or not?)
 - app is for sure not responsive
 - do something with floats (before saving to file)   0.3999999999999999999 haha
 - rename config to settings

 - notify saving settings
 - put notifications everywhere
 - save images with names typed by the user

 - better notifications on error (see update.rs:244)


Ideas:
 - show local images
 - see which website api is online
 - log level option in config
 - reverse dns lookup at the start (don't think it's needed)
 - group toggle actions in Message (kinda done? -> Interaction)
 - make websites openable in a browser
 - document shortcuts
 - add "ask before saving" option to the image save folder
 - add site on startup


Sites:
 - Nekos.best <-<<
 - Danbooru
 - Waifu.im <-<<
 - Scrollx
 - e621
 - pic.re