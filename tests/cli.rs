use std::{
    fs::{self, File},
    path::Path,
    process::{Command, Output},
};

use image::{
    DynamicImage, ExtendedColorType, Frame, ImageEncoder, ImageFormat, Rgb, RgbImage, Rgba,
    RgbaImage,
    codecs::{gif::GifEncoder, jpeg::JpegEncoder},
};
use tempfile::tempdir;

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_palwall"))
        .current_dir(directory)
        .args(args)
        .output()
        .unwrap()
}

fn stderr(result: &Output) -> String {
    String::from_utf8_lossy(&result.stderr).into_owned()
}

fn assert_success(result: &Output) {
    assert!(result.status.success(), "{}", stderr(result));
}

fn fixture(path: &Path, format: ImageFormat) {
    RgbImage::from_pixel(5, 3, Rgb([255, 80, 24]))
        .save_with_format(path, format)
        .unwrap();
}

#[test]
fn lists_and_uses_every_builtin_theme() {
    let directory = tempdir().unwrap();
    let root = directory.path();
    fixture(&root.join("photo.png"), ImageFormat::Png);

    let result = run(root, &["list-themes"]);
    assert_success(&result);
    let names = String::from_utf8(result.stdout).unwrap();
    assert_eq!(
        names.lines().collect::<Vec<_>>(),
        [
            "catppuccin-latte",
            "catppuccin-frappe",
            "catppuccin-macchiato",
            "catppuccin-mocha",
            "dracula",
            "gruvbox-dark",
            "gruvbox-light",
            "kanagawa-dragon",
            "kanagawa-lotus",
            "kanagawa-wave",
            "monokai",
            "nord",
            "one-dark",
            "rose-pine",
            "rose-pine-dawn",
            "rose-pine-moon",
            "solarized",
            "tokyo-night-day",
            "tokyo-night-moon",
            "tokyo-night-night",
            "tokyo-night-storm",
        ]
    );

    for theme in names.lines() {
        assert_success(&run(root, &["convert", "--theme", theme, "photo.png"]));
        assert!(root.join(format!("photo-{theme}.png")).is_file());
    }
    assert_ne!(
        fs::read(root.join("photo-gruvbox-dark.png")).unwrap(),
        fs::read(root.join("photo-gruvbox-light.png")).unwrap(),
    );
}

#[test]
fn accepts_both_custom_palette_sources_and_rejects_invalid_arguments() {
    let directory = tempdir().unwrap();
    let root = directory.path();
    fixture(&root.join("file.png"), ImageFormat::Png);
    fixture(&root.join("inline.png"), ImageFormat::Png);
    fs::write(
        root.join("my-theme.toml"),
        r##"colors = ["#282a36", "#BD93F9", "f8f8f2"]"##,
    )
    .unwrap();

    assert_success(&run(
        root,
        &["convert", "--palette", "my-theme.toml", "file.png"],
    ));
    assert_success(&run(
        root,
        &[
            "convert",
            "--color",
            "282a36",
            "--color",
            "#bd93f9",
            "--color",
            "#f8f8f2",
            "inline.png",
        ],
    ));
    assert_eq!(
        fs::read(root.join("file-custom.png")).unwrap(),
        fs::read(root.join("inline-custom.png")).unwrap(),
    );

    for (args, expected) in [
        (
            vec!["--color", "#12345g", "--color", "fff000"],
            "invalid color",
        ),
        (
            vec!["--color", "#ABCDEF", "--color", "abcdef"],
            "at least two distinct colors",
        ),
        (
            vec!["--theme", "nord", "--palette", "my-theme.toml"],
            "cannot be used with",
        ),
        (vec!["--theme", "unknown"], "invalid value"),
    ] {
        let mut command = vec!["convert"];
        command.extend(args);
        command.push("inline.png");
        let result = run(root, &command);
        assert!(!result.status.success());
        assert!(stderr(&result).contains(expected), "{}", stderr(&result));
    }
}

#[test]
fn batch_continues_after_errors_and_does_not_replace_files() {
    let directory = tempdir().unwrap();
    let root = directory.path();
    fs::create_dir_all(root.join("inputs/nested")).unwrap();
    fs::create_dir(root.join("out")).unwrap();
    fixture(&root.join("inputs/good.PNG"), ImageFormat::Png);
    fixture(&root.join("inputs/same.png"), ImageFormat::Png);
    fixture(&root.join("inputs/same.jpg"), ImageFormat::Jpeg);
    fixture(&root.join("inputs/existing.png"), ImageFormat::Png);
    fixture(&root.join("inputs/nested/skip.png"), ImageFormat::Png);
    fs::write(root.join("inputs/broken.png"), b"invalid image").unwrap();
    fs::write(root.join("inputs/skip.txt"), b"not an input").unwrap();
    fs::write(root.join("out/existing-nord.png"), b"keep").unwrap();

    let result = run(
        root,
        &[
            "convert",
            "--theme",
            "nord",
            "-o",
            "out",
            "inputs/good.PNG",
            "inputs",
            "missing.jpg",
        ],
    );
    assert!(!result.status.success());
    let errors = stderr(&result);
    assert_eq!(
        errors.matches("output path collision").count(),
        2,
        "{errors}"
    );
    assert!(errors.contains("broken.png"), "{errors}");
    assert!(errors.contains("missing.jpg"), "{errors}");
    let completed = String::from_utf8(result.stdout).unwrap();
    assert_eq!(completed.lines().count(), 1, "{completed}");
    assert!(completed.contains("good-nord.png"));
    assert!(root.join("out/good-nord.png").is_file());
    assert_eq!(
        fs::read(root.join("out/existing-nord.png")).unwrap(),
        b"keep"
    );
    assert_eq!(root.join("out").read_dir().unwrap().count(), 2);

    let empty = run(
        root,
        &[
            "convert",
            "--theme",
            "nord",
            "inputs/nested/../..",
            "-o",
            "out",
        ],
    );
    assert!(!empty.status.success());
    assert!(stderr(&empty).contains("no supported image files"));
}

#[test]
fn reads_static_formats_and_selects_the_first_tiff_page() {
    let directory = tempdir().unwrap();
    let root = directory.path();
    for (name, format) in [
        ("png.png", ImageFormat::Png),
        ("jpeg.jpg", ImageFormat::Jpeg),
        ("webp.webp", ImageFormat::WebP),
        ("gif.gif", ImageFormat::Gif),
        ("bmp.bmp", ImageFormat::Bmp),
        ("sniff.bin", ImageFormat::Png),
    ] {
        fixture(&root.join(name), format);
    }

    let mut tiff =
        tiff::encoder::TiffEncoder::new(File::create(root.join("tiff.tiff")).unwrap()).unwrap();
    tiff.write_image::<tiff::encoder::colortype::RGB8>(5, 3, &[255; 45])
        .unwrap();
    tiff.write_image::<tiff::encoder::colortype::RGB8>(2, 4, &[0; 24])
        .unwrap();
    drop(tiff);

    assert_success(&run(
        root,
        &[
            "convert",
            "--theme",
            "dracula",
            "-o",
            "out/nested",
            ".",
            "sniff.bin",
        ],
    ));
    for name in ["png", "jpeg", "webp", "gif", "bmp", "tiff", "sniff"] {
        let image = image::open(root.join(format!("out/nested/{name}-dracula.png"))).unwrap();
        assert_eq!((image.width(), image.height()), (5, 3), "{name}");
    }
}

#[test]
fn preserves_transparency_at_eight_and_sixteen_bits() {
    let directory = tempdir().unwrap();
    let root = directory.path();
    let original = RgbaImage::from_fn(5, 3, |x, _| {
        Rgba([255, 0, 255, [0, 32, 127, 230, 255][x as usize]])
    });
    original.save(root.join("alpha.png")).unwrap();
    let original_16 = DynamicImage::ImageRgba16(image::ImageBuffer::from_fn(5, 3, |x, _| {
        Rgba([34567, 2100, 55222, [0, 13, 17111, 49000, 65535][x as usize]])
    }));
    original_16.save(root.join("alpha16.png")).unwrap();

    assert_success(&run(
        root,
        &["convert", "--theme", "nord", "alpha.png", "alpha16.png"],
    ));
    let result = image::open(root.join("alpha-nord.png"))
        .unwrap()
        .into_rgba8();
    assert_eq!(result.dimensions(), original.dimensions());
    for (input, output) in original.pixels().zip(result.pixels()) {
        assert_eq!(input[3], output[3]);
        assert_ne!(input.0[..3], output.0[..3]);
    }
    let result = image::open(root.join("alpha16-nord.png")).unwrap();
    assert_eq!(result.color(), image::ColorType::Rgba16);
    let result = result.into_rgba16();
    for (input, output) in original_16
        .as_rgba16()
        .unwrap()
        .pixels()
        .zip(result.pixels())
    {
        assert_eq!(input[3], output[3]);
        assert_ne!(input.0[..3], output.0[..3]);
    }
}

#[test]
fn applies_exif_orientation_before_saving_jpeg_as_png() {
    let directory = tempdir().unwrap();
    let root = directory.path();
    let rgb = RgbImage::from_fn(
        12,
        8,
        |x, _| if x < 6 { Rgb([0; 3]) } else { Rgb([255; 3]) },
    );
    let mut encoder = JpegEncoder::new(File::create(root.join("rotate.jpg")).unwrap());
    // Little-endian EXIF IFD with a single Orientation tag (6 = rotate 90° clockwise).
    encoder
        .set_exif_metadata(vec![
            b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
        ])
        .unwrap();
    encoder
        .write_image(&rgb, 12, 8, ExtendedColorType::Rgb8)
        .unwrap();

    assert_success(&run(root, &["convert", "--theme", "nord", "rotate.jpg"]));
    let png = image::open(root.join("rotate-nord.png"))
        .unwrap()
        .into_rgb8();
    assert_eq!(png.dimensions(), (8, 12));
    assert!(png.get_pixel(0, 0)[0] < png.get_pixel(0, 11)[0]);
}

#[test]
fn rejects_animation_in_supported_containers() {
    let directory = tempdir().unwrap();
    let root = directory.path();
    let pixels = RgbaImage::from_pixel(1, 1, Rgba([12, 50, 128, 255]));
    let mut gif = GifEncoder::new(File::create(root.join("motion-gif.gif")).unwrap());
    for _ in 0..2 {
        gif.encode_frame(Frame::new(pixels.clone())).unwrap();
    }
    drop(gif);

    let mut encoder = png::Encoder::new(File::create(root.join("motion-png.png")).unwrap(), 1, 1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_animated(2, 0).unwrap();
    let mut writer = encoder.write_header().unwrap();
    for _ in 0..2 {
        writer.write_image_data(&pixels).unwrap();
    }
    writer.finish().unwrap();

    let mut still_webp = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(pixels)
        .write_to(&mut still_webp, ImageFormat::WebP)
        .unwrap();
    let data = still_webp.into_inner();
    assert_eq!(&data[12..16], b"VP8L");
    fs::write(root.join("motion-webp.webp"), animated_webp(&data[12..])).unwrap();

    let result = run(root, &["convert", "--theme", "dracula", "."]);
    assert!(!result.status.success());
    let errors = stderr(&result);
    assert!(errors.contains("GIF contains multiple frames"), "{errors}");
    assert!(errors.contains("animated PNG"), "{errors}");
    assert!(errors.contains("animated WebP"), "{errors}");
    assert_eq!(root.read_dir().unwrap().count(), 3);
}

fn animated_webp(still_chunk: &[u8]) -> Vec<u8> {
    fn chunk(output: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
        output.extend(tag);
        output.extend((data.len() as u32).to_le_bytes());
        output.extend(data);
        if !data.len().is_multiple_of(2) {
            output.push(0);
        }
    }

    let mut body = b"WEBP".to_vec();
    chunk(&mut body, b"VP8X", &[2, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    chunk(&mut body, b"ANIM", &[0; 6]);
    let mut frame = vec![0; 16];
    frame[12] = 100;
    frame.extend(still_chunk);
    for _ in 0..2 {
        chunk(&mut body, b"ANMF", &frame);
    }
    let mut webp = Vec::new();
    chunk(&mut webp, b"RIFF", &body);
    webp
}
