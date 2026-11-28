# palwall

palwall recolors photos and wallpapers using 21 built-in themes or your own palette. it preserves light, shadow, and smooth gradients. you can process a single file, several files, or a whole folder.

## demo

| generated original | `catppuccin-mocha` | `gruvbox-dark` |
| --- | --- | --- |
| ![alpine lake at sunrise](docs/demo/alpine-lake.jpg) | ![alpine lake in catppuccin mocha](docs/demo/alpine-lake-catppuccin-mocha.png) | ![alpine lake in gruvbox dark](docs/demo/alpine-lake-gruvbox-dark.png) |
| ![lighthouse at blue hour](docs/demo/lighthouse.jpg) | ![lighthouse in catppuccin mocha](docs/demo/lighthouse-catppuccin-mocha.png) | ![lighthouse in gruvbox dark](docs/demo/lighthouse-gruvbox-dark.png) |

```sh
palwall convert --theme catppuccin-mocha --output-dir ./demo-output docs/demo/*.jpg
palwall convert --theme gruvbox-dark --output-dir ./demo-output docs/demo/*.jpg
```

## installation

install [rust and cargo](https://rustup.rs/) (rust 1.88 or newer), then run

```sh
cargo install --locked --git https://github.com/gloomyweather/palwall.git
palwall --version
```

if your shell can't find `palwall`, add cargo's bin directory to `PATH`. the default is `~/.cargo/bin` on linux and macos, and `%USERPROFILE%\.cargo\bin` on windows.

## quick start

```sh
# list built-in themes
palwall list-themes

# create photo-catppuccin-mocha.png next to the original
palwall convert --theme catppuccin-mocha photo.jpg

# recolor supported images in your pictures folder
palwall convert --theme dracula --output-dir ./wallpapers ~/Pictures

# recolor several images at once
palwall convert --theme gruvbox-dark photo.jpg ./images/*.png
```

palwall reads static png, jpeg, webp, gif, bmp, and tiff images. it processes files directly inside each input folder. animated gif, webp, and png files return an error. for a multipage tiff, palwall uses the first page.

outputs are png files at the original resolution, with transparency preserved and exif orientation applied when available. palwall treats colors as srgb. if multiple inputs would produce the same output path, palwall skips those inputs, continues with the rest of the batch, and exits with a nonzero status. existing files are protected from overwrites.

## custom palettes

create a file named `my-theme.toml` with the following contents.

```toml
colors = ["#282a36", "#bd93f9", "#f8f8f2"]
```

pass the file with `--palette` or enter the colors directly with repeated `--color` flags.

```sh
palwall convert --palette my-theme.toml photo.jpg
palwall convert --color '#282a36' --color '#bd93f9' --color '#f8f8f2' another.jpg
```

a palette needs at least two distinct six-digit hex colors. the leading `#` is optional. output filenames end in `-custom.png`.

## built-in themes

| family | theme names |
| --- | --- |
| [catppuccin](https://github.com/catppuccin/palette/blob/main/palette.json) | `catppuccin-latte`, `catppuccin-frappe`, `catppuccin-macchiato`, `catppuccin-mocha` |
| [dracula](https://spec.draculatheme.com/#sec-Standard) | `dracula` |
| [gruvbox](https://github.com/morhetz/gruvbox/blob/master/colors/gruvbox.vim) | `gruvbox-dark`, `gruvbox-light` |
| [kanagawa](https://github.com/rebelot/kanagawa.nvim/blob/master/extras/windows-terminal/kanagawa.json) | `kanagawa-dragon`, `kanagawa-lotus`, `kanagawa-wave` |
| [monokai](https://github.com/microsoft/vscode/blob/main/extensions/theme-monokai/themes/monokai-color-theme.json) | `monokai` |
| [nord](https://www.nordtheme.com/docs/colors-and-palettes/) | `nord` |
| [one dark](https://github.com/joshdick/onedark.vim/blob/main/colors/onedark.vim) | `one-dark` |
| [rosé pine](https://github.com/rose-pine/neovim/blob/main/lua/rose-pine/palette.lua) | `rose-pine`, `rose-pine-dawn`, `rose-pine-moon` |
| [solarized](https://github.com/altercation/solarized) | `solarized` |
| [tokyo night](https://github.com/folke/tokyonight.nvim/tree/main/extras/alacritty) | `tokyo-night-day`, `tokyo-night-moon`, `tokyo-night-night`, `tokyo-night-storm` |

solarized's light and dark modes share the same 16 colors, so palwall offers a single `solarized` palette.
