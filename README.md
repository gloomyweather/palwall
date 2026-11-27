# Palwall

Palwall перекрашивает фото и обои под Catppuccin, Dracula, Gruvbox, Nord или свою палитру. Мягкая перекраска сохраняет светотень и градиенты. Можно обработать один файл, список файлов или целую папку.

## Установка

Установите [Rust и Cargo](https://rustup.rs/) (Rust 1.88 или новее), затем выполните:

```sh
cargo install --locked --git https://github.com/gloomyweather/palwall.git
palwall --version
```

Если оболочка не находит `palwall`, добавьте каталог бинарников Cargo в `PATH`. По умолчанию это `~/.cargo/bin` на Linux и macOS, `%USERPROFILE%\.cargo\bin` на Windows.

## Быстрый старт

```sh
# Посмотреть имена встроенных тем
palwall list-themes

# Создать photo-catppuccin-mocha.png рядом с оригиналом
palwall convert --theme catppuccin-mocha photo.jpg

# Перекрасить все подходящие файлы в папке Pictures
palwall convert --theme dracula --output-dir ./wallpapers ~/Pictures

# Передать несколько изображений
palwall convert --theme gruvbox-dark photo.jpg ./images/*.png
```

Palwall читает статические PNG, JPEG, WebP, GIF, BMP и TIFF. В папке обрабатываются файлы верхнего уровня. Для многокадровых GIF, анимированных WebP и APNG команда сообщает об ошибке. Из многостраничного TIFF берётся первая страница.

Результат сохраняется в PNG с исходными размерами, прозрачностью и учётом ориентации EXIF. Цвета интерпретируются как sRGB. При конфликте имён Palwall пропускает затронутые файлы, продолжает пакет и завершает команду с ненулевым кодом. Существующие файлы защищены от перезаписи.

## Своя палитра

Создайте файл `my-theme.toml`:

```toml
colors = ["#282a36", "#bd93f9", "#f8f8f2"]
```

Передайте файл или укажите цвета прямо в команде:

```sh
palwall convert --palette my-theme.toml photo.jpg
palwall convert --color '#282a36' --color '#bd93f9' --color '#f8f8f2' another.jpg
```

Палитре нужны хотя бы два разных HEX-цвета из шести цифр. Символ `#` необязателен. Результат получает суффикс `-custom.png`.

Источники встроенных палитр — [Catppuccin](https://github.com/catppuccin/palette/blob/main/palette.json), [Dracula](https://spec.draculatheme.com/#sec-Standard), [Gruvbox](https://github.com/morhetz/gruvbox/blob/master/colors/gruvbox.vim) и [Nord](https://www.nordtheme.com/docs/colors-and-palettes/).
