# How to download the currently provided flatpak version

---
### Make sure you have flatpak installed:

```bash
flatpak --version
```

<br>

### Download the flatpak bundle from this repository:

https://github.com/gicziunicorn/WaifuFetcher/blob/main/package/flatpak/WaifuFetcher.flatpak

<br>

### Install the app using flatpak (replace the path to match the downloaded file's):

```bash
flatpak install --user ~/Downloads/WaifuFetcher.flatpak
```

The file should automatically download all dependencies
<br>
*(The .flatpak file can be deleted after the installation)*

---

## Run the app

After the installation, the app should be in your app launcher and can be launched with flatpak:

```bash
flatpak run io.github.gicziunicorn.WaifuFetcher
```

### Updating

To update the app, download the flatpak bundle again and install it with `--or-update`

```bash
flatpak install --user --or-update ~/Downloads/WaifuFetcher.flatpak
```
