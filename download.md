## How to download the currently provided flatpak version

### Make sure you have flatpak installed:

```bash
flatpak --version
```

### Download the flatpak file from this repository:

https://github.com/gicziunicorn/WaifuFetcher/blob/main/WaifuFetcher.flatpak

### Install the app using flatpak (replace the path to match the downloaded file's):

```bash
flatpak install ~/Downloads/WaifuFetcher.flatpak
```

The file should automatically download all dependencies

The file waifufetcher.flatpak can be deleted after the installation

## Run the app

After the installation, the app should be in your app launcher or can be launched with flatpak:

```bash
flatpak run io.github.gicziunicorn.WaifuFetcher
```
