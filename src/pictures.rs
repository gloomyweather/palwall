use std::{
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::Path,
};

use anyhow::{Context, Result, bail, ensure};
use image::{
    AnimationDecoder, DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits,
    codecs::{
        gif::GifDecoder,
        png::{CompressionType, FilterType, PngDecoder, PngEncoder},
        webp::WebPDecoder,
    },
};
use tempfile::NamedTempFile;

use crate::recolor::ColorMap;

pub fn supported(format: ImageFormat) -> bool {
    matches!(
        format,
        ImageFormat::Png
            | ImageFormat::Jpeg
            | ImageFormat::WebP
            | ImageFormat::Gif
            | ImageFormat::Bmp
            | ImageFormat::Tiff
    )
}

pub fn convert(input: &Path, output: &Path, map: &ColorMap) -> Result<()> {
    let input = load(input).context("could not decode image")?;
    let output_image = match input {
        DynamicImage::ImageRgb8(mut pixels) => {
            map.apply_u8(&mut pixels, 3);
            pixels.into()
        }
        DynamicImage::ImageRgb16(mut pixels) => {
            map.apply_u16(&mut pixels, 3);
            pixels.into()
        }
        DynamicImage::ImageRgba16(_)
        | DynamicImage::ImageLuma16(_)
        | DynamicImage::ImageLumaA16(_) => {
            let mut pixels = input.into_rgba16();
            map.apply_u16(&mut pixels, 4);
            pixels.into()
        }
        _ => {
            let mut pixels = input.into_rgba8();
            map.apply_u8(&mut pixels, 4);
            pixels.into()
        }
    };
    save(&output_image, output).with_context(|| format!("could not save {}", output.display()))
}

fn load(path: &Path) -> Result<DynamicImage> {
    let reader = ImageReader::new(BufReader::new(File::open(path)?)).with_guessed_format()?;
    match reader.format() {
        Some(ImageFormat::Png) => {
            let decoder = PngDecoder::with_limits(reader.into_inner(), Limits::default())?;
            ensure!(!decoder.is_apng()?, "animated PNG is not supported");
            decode(decoder)
        }
        Some(ImageFormat::WebP) => {
            let decoder = WebPDecoder::new(reader.into_inner())?;
            ensure!(!decoder.has_animation(), "animated WebP is not supported");
            decode(decoder)
        }
        Some(ImageFormat::Gif) => {
            let mut decoder = GifDecoder::new(reader.into_inner())?;
            decoder.set_limits(Limits::default())?;
            let mut frames = decoder.into_frames();
            let first = frames.next().context("GIF does not contain an image")??;
            ensure!(
                frames.next().transpose()?.is_none(),
                "GIF contains multiple frames"
            );
            Ok(DynamicImage::ImageRgba8(first.into_buffer()))
        }
        Some(format) if supported(format) => decode(reader.into_decoder()?),
        Some(format) => bail!("unsupported image format: {format:?}"),
        None => bail!("unrecognized image format (expected PNG, JPEG, WebP, GIF, BMP or TIFF)"),
    }
}

fn decode(mut decoder: impl ImageDecoder) -> Result<DynamicImage> {
    let mut limits = Limits::default();
    limits.reserve(decoder.total_bytes())?;
    decoder.set_limits(limits)?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}

fn save(image: &DynamicImage, output: &Path) -> Result<()> {
    let parent = output
        .parent()
        .context("output path has no parent directory")?;
    let mut file = NamedTempFile::new_in(parent)?;
    {
        let mut writer = BufWriter::new(file.as_file_mut());
        let encoder =
            PngEncoder::new_with_quality(&mut writer, CompressionType::Fast, FilterType::Adaptive);
        image.write_with_encoder(encoder)?;
        writer.flush()?;
    }

    file.persist_noclobber(output)
        .map_err(|error| error.error)?;
    Ok(())
}
