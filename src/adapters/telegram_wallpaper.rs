use crate::{Context, Result, ensure};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use std::{
    fs::{File, Metadata, OpenOptions},
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufReader, Cursor, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

// The journal serializes up to three copies as TOML byte arrays. This budget
// keeps even two different wallpapers within the shared 4 MiB journal limit.
const JPEG_BUDGET: usize = 192 * 1024;
const BACKGROUND: &str = "background.jpg";

pub(super) fn package(palette: &[u8], path: &Path, previous: Option<&[u8]>) -> Result<Vec<u8>> {
    let source = OpenOptions::new()
        .read(true)
        .custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32)
        .open(path)
        .context("opening Telegram wallpaper")?;
    let metadata = source.metadata()?;
    ensure!(
        metadata.is_file() && metadata.len() <= 64 * 1024 * 1024,
        "wallpaper must be a regular file no larger than 64 MiB"
    );
    let key = image_key(&metadata);
    let background = match previous.and_then(|bytes| cached_wallpaper(bytes, &key)) {
        Some(jpeg) => jpeg,
        None => encode_wallpaper(&source)?,
    };
    ensure!(
        key == image_key(&source.metadata()?) && key == image_key(&std::fs::metadata(path)?),
        "wallpaper changed while building the Telegram theme"
    );

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    // The fingerprint is local cache metadata. It contains no source filename.
    zip.set_comment(key);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("colors.tdesktop-theme", options)?;
    zip.write_all(palette)?;
    zip.start_file(BACKGROUND, options)?;
    zip.write_all(&background)?;
    Ok(zip.finish()?.into_inner())
}

fn image_key(file: &Metadata) -> String {
    let mut hash = DefaultHasher::new();
    (
        file.dev(),
        file.ino(),
        file.len(),
        file.mtime(),
        file.mtime_nsec(),
        file.ctime(),
        file.ctime_nsec(),
    )
        .hash(&mut hash);
    format!("chroma-wallpaper-v1:{:016x}", hash.finish())
}

fn cached_wallpaper(bytes: &[u8], key: &str) -> Option<Vec<u8>> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    if archive.comment() != key.as_bytes() {
        return None;
    }
    let file = archive.by_name(BACKGROUND).ok()?;
    if file.size() > JPEG_BUDGET as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(JPEG_BUDGET as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= JPEG_BUDGET).then_some(bytes)
}

fn encode_wallpaper(source: &File) -> Result<Vec<u8>> {
    let mut reader = ImageReader::new(BufReader::new(source)).with_guessed_format()?;
    ensure!(
        matches!(
            reader.format(),
            Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
        ),
        "Telegram wallpaper must be a PNG, JPEG or WebP"
    );
    let mut limits = Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(144 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let (width, height) = decoder.dimensions();
    ensure!(
        u64::from(width) * u64::from(height) <= 8192 * 4320,
        "Telegram wallpaper exceeds the 8K pixel budget"
    );
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let mut previous_edge = u32::MAX;
    for bound in [1920, 1440, 1080, 720, 480, 320] {
        let edge = image.width().max(image.height()).min(bound);
        if edge == previous_edge {
            continue;
        }
        previous_edge = edge;
        let resized;
        let frame = if image.width().max(image.height()) > edge {
            resized = image.resize(edge, edge, image::imageops::FilterType::Lanczos3);
            &resized
        } else {
            &image
        };
        let rgb = frame.to_rgb8();
        for quality in [86, 74, 62] {
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, quality)
                .encode_image(&rgb)?;
            if jpeg.len() <= JPEG_BUDGET {
                return Ok(jpeg);
            }
        }
    }
    crate::bail!("could not fit Telegram wallpaper within the theme journal budget")
}
