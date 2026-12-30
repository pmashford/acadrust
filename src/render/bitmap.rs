//! Decode the rasters a drawing can carry without inventing pixels.
//!
//! JPEG, PNG, GIF, TIFF, and BMP files go through the `image` codecs. A
//! headerless DIB, the form OLE uses for `CF_DIB`, is read here when the
//! pixels are uncompressed. A file that does not decode is reported. No
//! stand-in picture is substituted.

use std::collections::HashMap;
#[cfg(feature = "render")]
use std::io::Cursor;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// What makes two placings of a picture file the same pixels.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct PictureKey {
    /// The file, absolute.
    pub path: PathBuf,
    /// Its size in bytes and time of change when the drawing was compiled, so
    /// that a replaced file is read again.
    pub len: u64,
    pub modified: Option<SystemTime>,
    /// The image entity's brightness and contrast, which are in the pixels.
    pub brightness: u8,
    pub contrast: u8,
    /// Whether they are applied as BricsCAD applies them
    /// ([`CompileOptions::as_bricscad`](super::CompileOptions::as_bricscad)).
    pub as_bricscad: bool,
    /// Whether the file's own transparency shows.
    pub transparency: bool,
}

#[derive(Debug, Default)]
struct Counts {
    decodes: AtomicUsize,
    held: AtomicUsize,
}

/// The picture files that the drawings of one print run or one live session
/// place, see [`CompileOptions::pictures`](super::CompileOptions::pictures).
#[derive(Debug, Default)]
pub struct PictureStore {
    counts: Arc<Counts>,
    files: Mutex<HashMap<PictureKey, Arc<PictureImage>>>,
}

/// A lock on state that a panic cannot leave half changed.
fn locked<T>(lock: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl PictureStore {
    /// How many times a picture file has been decoded.
    pub fn decodes(&self) -> usize {
        self.counts.decodes.load(Ordering::Relaxed)
    }

    /// The bytes of decoded file pixels held now.
    pub fn held_bytes(&self) -> usize {
        self.counts.held.load(Ordering::Relaxed)
    }

    /// Lets go of every decoded file. Each is decoded again if asked for.
    pub fn release(&self) {
        let files: Vec<_> = locked(&self.files).values().cloned().collect();
        for file in files {
            file.release();
        }
    }

    /// The handle on a file placed with these settings, with its size read
    /// from its header. `Err(None)`: the file could not be read.
    pub(crate) fn file(
        &self,
        path: &Path,
        brightness: u8,
        contrast: u8,
        as_bricscad: bool,
        transparency: bool,
    ) -> Result<Arc<PictureImage>, Option<&'static str>> {
        let path = std::path::absolute(path).map_err(|_error| None)?;
        let data = std::fs::metadata(&path).map_err(|_error| None)?;
        let key = PictureKey {
            path,
            len: data.len(),
            modified: data.modified().ok(),
            brightness,
            contrast,
            as_bricscad,
            transparency,
        };
        if let Some(held) = locked(&self.files).get(&key) {
            // One that failed is tried afresh.
            if !held.failed() {
                return Ok(Arc::clone(held));
            }
        }
        // The header is read without the lock.
        let (width, height) = header_size(&key.path)?;
        let image = Arc::new(PictureImage {
            key: Some(key.clone()),
            width,
            height,
            counts: Arc::clone(&self.counts),
            held: Mutex::new(None),
        });
        let mut files = locked(&self.files);
        // An earlier state of the file is not asked for again.
        files.retain(|other, _| {
            other.path != key.path || (other.len, other.modified) == (key.len, key.modified)
        });
        let held = files.entry(key).or_insert_with(|| Arc::clone(&image));
        if held.failed() {
            *held = image;
        }
        Ok(Arc::clone(held))
    }
}

/// Decoded pixels, or why there are none.
type Decoded = Result<Arc<Vec<u8>>, &'static str>;

/// The pixels of one placed picture, decoded when first asked for. Every
/// placing of a file with the same settings shares one.
pub struct PictureImage {
    /// `None` for a picture the drawing itself carries, decoded already.
    key: Option<PictureKey>,
    width: u32,
    height: u32,
    counts: Arc<Counts>,
    held: Mutex<Option<Decoded>>,
}

impl PictureImage {
    /// A picture with no file behind it: `pixels` are its RGBA bytes, top row
    /// first, and are never let go.
    pub fn from_rgba(width: u32, height: u32, pixels: Vec<u8>) -> Arc<Self> {
        Arc::new(Self {
            key: None,
            width,
            height,
            counts: Default::default(),
            held: Mutex::new(Some(Ok(Arc::new(pixels)))),
        })
    }

    /// The file and settings, `None` for a picture the drawing carries.
    pub fn key(&self) -> Option<&PictureKey> {
        self.key.as_ref()
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    fn failed(&self) -> bool {
        matches!(*locked(&self.held), Some(Err(_)))
    }

    /// The RGBA pixels, `width * height * 4` bytes, top row first. They are
    /// kept until [`release`](Self::release). No lock is held while the file
    /// is read and decoded, so two threads that ask at once may both decode.
    pub fn pixels(&self) -> Result<Arc<Vec<u8>>, &'static str> {
        if let Some(held) = locked(&self.held).as_ref() {
            return held.clone();
        }
        let Some(key) = &self.key else {
            return Err("bitmap pixels were not decoded");
        };
        let decoded = self.read(key).map(Arc::new);
        let mut held = locked(&self.held);
        if held.is_none() {
            if let Ok(pixels) = &decoded {
                self.counts.held.fetch_add(pixels.len(), Ordering::Relaxed);
            }
            *held = Some(decoded.clone());
        }
        held.clone().unwrap_or(decoded)
    }

    fn read(&self, key: &PictureKey) -> Result<Vec<u8>, &'static str> {
        let bytes = std::fs::read(&key.path).map_err(|_error| "image file could not be read")?;
        self.counts.decodes.fetch_add(1, Ordering::Relaxed);
        let mut image = decode(&bytes)?;
        if (image.width, image.height) != (self.width, self.height) {
            return Err("image size differs from its header");
        }
        adjust(&mut image, key.brightness, key.contrast, key.as_bricscad, 0);
        if !key.transparency {
            for pixel in image.pixels.as_chunks_mut::<4>().0 {
                pixel[3] = 255;
            }
        }
        Ok(image.pixels)
    }

    /// Lets go of a file's pixels. A failure stays known.
    pub fn release(&self) {
        if self.key.is_none() {
            return;
        }
        let mut held = locked(&self.held);
        if let Some(Ok(pixels)) = held.as_ref() {
            self.counts.held.fetch_sub(pixels.len(), Ordering::Relaxed);
            *held = None;
        }
    }
}

impl Drop for PictureImage {
    fn drop(&mut self) {
        self.release();
    }
}

impl std::fmt::Debug for PictureImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PictureImage")
            .field("key", &self.key)
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

impl PartialEq for PictureImage {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
            || (&self.key, self.width, self.height) == (&other.key, other.width, other.height)
                && (self.key.is_some() || self.pixels() == other.pixels())
    }
}

/// The size a picture file's header gives, without decoding it.
fn header_size(path: &Path) -> Result<(u32, u32), Option<&'static str>> {
    let mut start = Vec::with_capacity(12);
    std::fs::File::open(path)
        .and_then(|file| file.take(12).read_to_end(&mut start))
        .map_err(|_error| None)?;
    if is_container(&start) {
        let reason = Some(undecoded(&start));
        #[cfg(not(feature = "render"))]
        return Err(reason);
        #[cfg(feature = "render")]
        return image::ImageReader::open(path)
            .map_err(|_error| None)?
            .with_guessed_format()
            .map_err(|_error| reason)?
            .into_dimensions()
            .map_err(|_error| reason);
    }
    // A headerless DIB: width at byte 4, height at byte 8.
    let field = |at: usize| -> Option<i32> {
        Some(i32::from_le_bytes(start.get(at..at + 4)?.try_into().ok()?))
    };
    match (field(4), field(8)) {
        (Some(width), Some(height)) if width > 0 && height != 0 => {
            Ok((width.unsigned_abs(), height.unsigned_abs()))
        }
        _ => Err(Some(undecoded(&start))),
    }
}

/// What is said of a picture that will not decode.
fn undecoded(bytes: &[u8]) -> &'static str {
    match bytes {
        value if value.starts_with(&[0xFF, 0xD8, 0xFF]) => "jpeg pixels were not decoded",
        value if value.starts_with(b"GIF8") => "gif pixels were not decoded",
        value if value.starts_with(&[0x89, b'P', b'N', b'G']) => "png pixels were not decoded",
        value if value.starts_with(b"II*\0") || value.starts_with(b"MM\0*") => {
            "tiff pixels were not decoded"
        }
        _ => "bitmap pixels were not decoded",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub(crate) fn decode(bytes: &[u8]) -> Result<RgbaImage, &'static str> {
    if is_container(bytes) {
        return decode_container(bytes);
    }
    decode_dib(bytes, None).ok_or("bitmap pixels were not decoded")
}

fn is_container(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8, 0xFF])
        || bytes.starts_with(b"GIF8")
        || bytes.starts_with(&[0x89, b'P', b'N', b'G'])
        || bytes.starts_with(b"BM")
        || bytes.starts_with(b"II*\0")
        || bytes.starts_with(b"MM\0*")
}

/// The picture formats are read by the `image` crate, which `render` brings.
#[cfg(not(feature = "render"))]
fn decode_container(_bytes: &[u8]) -> Result<RgbaImage, &'static str> {
    Err("raster image decoding requires the render feature")
}

#[cfg(feature = "render")]
fn decode_container(bytes: &[u8]) -> Result<RgbaImage, &'static str> {
    let reason = undecoded(bytes);
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_image_error| reason)?;
    let image = reader.decode().map_err(|_image_error| reason)?;
    let rgba = image.into_rgba8();
    Ok(RgbaImage {
        width: rgba.width(),
        height: rgba.height(),
        pixels: rgba.into_raw(),
    })
}

fn decode_dib(dib: &[u8], pixel_at: Option<usize>) -> Option<RgbaImage> {
    if dib.len() < 40 {
        return None;
    }
    let header = u32::from_le_bytes(dib[0..4].try_into().ok()?) as usize;
    if header < 40 || header > dib.len() {
        return None;
    }
    let width = i32::from_le_bytes(dib[4..8].try_into().ok()?);
    let height_raw = i32::from_le_bytes(dib[8..12].try_into().ok()?);
    let planes = u16::from_le_bytes(dib[12..14].try_into().ok()?);
    let bits = u16::from_le_bytes(dib[14..16].try_into().ok()?);
    let compression = u32::from_le_bytes(dib[16..20].try_into().ok()?);
    if planes != 1 || width <= 0 || height_raw == 0 {
        return None;
    }
    let top_down = height_raw < 0;
    let height = height_raw.unsigned_abs();
    let width = width as u32;
    if width as u64 * height as u64 > 8_000_000 {
        return None;
    }
    if compression != 0 && !(compression == 3 && matches!(bits, 16 | 32)) {
        return None;
    }
    let colors = if bits <= 8 {
        let specified = u32::from_le_bytes(dib.get(32..36)?.try_into().ok()?);
        if specified == 0 {
            1usize << bits
        } else {
            specified as usize
        }
    } else {
        0
    };
    let palette_at = header;
    let palette_bytes = colors.checked_mul(4)?;
    let palette_end = palette_at.checked_add(palette_bytes)?;
    if palette_end > dib.len() {
        return None;
    }
    let pixels_at = pixel_at.unwrap_or(palette_end);
    if pixels_at > dib.len() {
        return None;
    }
    let mut palette = Vec::with_capacity(colors);
    for index in 0..colors {
        let offset = palette_at + index * 4;
        let entry = dib.get(offset..offset + 4)?;
        palette.push([entry[2], entry[1], entry[0], 255]);
    }
    let stride = (width as usize * bits as usize).div_ceil(32) * 4;
    let mut pixels = vec![0u8; width as usize * height as usize * 4];
    for row in 0..height as usize {
        let source_row = if top_down {
            row
        } else {
            height as usize - 1 - row
        };
        let row_bytes = dib.get(pixels_at + source_row * stride..)?.get(..stride)?;
        for column in 0..width as usize {
            let rgba = match bits {
                24 => {
                    let offset = column * 3;
                    let bgr = row_bytes.get(offset..offset + 3)?;
                    [bgr[2], bgr[1], bgr[0], 255]
                }
                32 => {
                    let offset = column * 4;
                    let bgr = row_bytes.get(offset..offset + 4)?;
                    let alpha = if compression == 0
                        && row_bytes.iter().skip(3).step_by(4).all(|byte| *byte == 0)
                    {
                        255
                    } else {
                        bgr[3]
                    };
                    [bgr[2], bgr[1], bgr[0], alpha]
                }
                8 => *palette.get(*row_bytes.get(column)? as usize)?,
                _ => return None,
            };
            let dest = (row * width as usize + column) * 4;
            pixels[dest..dest + 4].copy_from_slice(&rgba);
        }
    }
    Some(RgbaImage {
        width,
        height,
        pixels,
    })
}

/// Applies an image entity's brightness and contrast to the pixels, and
/// returns the opacity its fade leaves.
pub(crate) fn adjust(
    image: &mut RgbaImage,
    brightness: u8,
    contrast: u8,
    as_bricscad: bool,
    fade: u8,
) -> f32 {
    // At 50 and 50 every value maps to itself.
    if brightness != 50 || contrast != 50 {
        let table = if as_bricscad {
            bricscad_values(brightness, contrast)
        } else {
            adjusted_values(brightness, contrast)
        };
        for pixel in image.pixels.as_chunks_mut::<4>().0 {
            for channel in &mut pixel[..3] {
                *channel = table[usize::from(*channel)];
            }
        }
    }
    opacity_of(fade)
}

/// The opacity an image entity's fade leaves.
pub(crate) fn opacity_of(fade: u8) -> f32 {
    (1.0 - (fade as f32 / 100.0).clamp(0.0, 1.0)).clamp(0.0, 1.0)
}

/// What each channel value becomes at a brightness and contrast.
fn adjusted_values(brightness: u8, contrast: u8) -> [u8; 256] {
    let shift = (brightness as f32 - 50.0) / 50.0;
    let gain = contrast as f32 / 50.0;
    std::array::from_fn(|value| {
        let value = value as f32 / 255.0;
        let adjusted = ((value - 0.5) * gain + 0.5 + shift * 0.5).clamp(0.0, 1.0);
        (adjusted * 255.0).round() as u8
    })
}

/// [`adjusted_values`] as BricsCAD plots them. Brightness comes first: 2.55 a
/// point up, 4 a point down, black at 0 and white at 100. Contrast then moves
/// each side of mid grey by 127 x ((contrast - 50) / 50)^2, away from the
/// middle above 50, towards it and not past it below 50, all grey at 0.
fn bricscad_values(brightness: u8, contrast: u8) -> [u8; 256] {
    let points = f32::from(brightness) - 50.0;
    let step = 127.0 * ((f32::from(contrast) - 50.0) / 50.0).powi(2);
    std::array::from_fn(|value| {
        let value = value as f32;
        let lit = match brightness {
            0 => 0.0,
            100.. => 255.0,
            50.. => value + points * 2.55,
            _ => value + points * 4.0,
        }
        .clamp(0.0, 255.0)
        .floor();
        let low = lit <= 127.0;
        let adjusted = match contrast {
            0 => 127.0,
            50.. if low => lit - step,
            50.. => lit + step,
            _ if low => (lit + step).min(127.0),
            _ => (lit - step).max(127.0),
        };
        // Cut off, not rounded, as the plotted greys are.
        adjusted.clamp(0.0, 255.0) as u8
    })
}

#[cfg(all(test, feature = "render"))]
mod tests {
    use super::*;

    fn bmp_24(width: u32, height: u32, bgr_rows_bottom_first: &[[u8; 3]]) -> Vec<u8> {
        let stride = (width as usize * 3).div_ceil(4) * 4;
        let pixels = stride * height as usize;
        let file_size = 54 + pixels;
        let mut bytes = vec![0u8; file_size];
        bytes[0..2].copy_from_slice(b"BM");
        bytes[2..6].copy_from_slice(&(file_size as u32).to_le_bytes());
        bytes[10..14].copy_from_slice(&54u32.to_le_bytes());
        bytes[14..18].copy_from_slice(&40u32.to_le_bytes());
        bytes[18..22].copy_from_slice(&width.to_le_bytes());
        bytes[22..26].copy_from_slice(&height.to_le_bytes());
        bytes[26..28].copy_from_slice(&1u16.to_le_bytes());
        bytes[28..30].copy_from_slice(&24u16.to_le_bytes());
        for (index, pixel) in bgr_rows_bottom_first.iter().enumerate() {
            let row = index / width as usize;
            let column = index % width as usize;
            let offset = 54 + row * stride + column * 3;
            bytes[offset..offset + 3].copy_from_slice(pixel);
        }
        bytes
    }

    fn encode_rgb(format: image::ImageFormat, rgb: [u8; 3]) -> Vec<u8> {
        let image = image::RgbImage::from_raw(1, 1, rgb.to_vec()).unwrap();
        let mut cursor = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image)
            .write_to(&mut cursor, format)
            .unwrap();
        cursor.into_inner()
    }

    #[test]
    fn bmp_bottom_up_red_pixel_lands_at_the_top_left() {
        let bytes = bmp_24(1, 2, &[[0, 0, 255], [0, 255, 0]]);
        let image = decode(&bytes).unwrap();
        assert_eq!(image.width, 1);
        assert_eq!(image.height, 2);
        assert_eq!(&image.pixels[0..4], &[0, 255, 0, 255]);
        assert_eq!(&image.pixels[4..8], &[255, 0, 0, 255]);
    }

    #[test]
    fn neutral_brightness_and_contrast_keep_the_color() {
        let mut image = decode(&bmp_24(1, 1, &[[0, 0, 128]])).unwrap();
        let opacity = adjust(&mut image, 50, 50, false, 0);
        assert_eq!(opacity, 1.0);
        assert_eq!(&image.pixels[0..3], &[128, 0, 0]);
    }

    #[test]
    fn every_value_at_every_setting_is_what_the_formula_gives() {
        for brightness in [0, 1, 33, 49, 50, 51, 90, 100] {
            for contrast in [0, 1, 49, 50, 51, 75, 100] {
                let mut image = RgbaImage {
                    width: 256,
                    height: 1,
                    pixels: (0..=255u8).flat_map(|v| [v, v, v, v]).collect(),
                };
                adjust(&mut image, brightness, contrast, false, 0);
                let shift = (brightness as f32 - 50.0) / 50.0;
                let gain = contrast as f32 / 50.0;
                for (value, pixel) in (0..=255u8).zip(image.pixels.chunks_exact(4)) {
                    let was = value as f32 / 255.0;
                    let now = ((was - 0.5) * gain + 0.5 + shift * 0.5).clamp(0.0, 1.0);
                    let expected = (now * 255.0).round() as u8;
                    assert_eq!(
                        pixel,
                        [expected, expected, expected, value],
                        "{value} at {brightness}/{contrast}"
                    );
                }
            }
        }
    }

    #[test]
    fn jpeg_gif_and_tiff_round_trip_a_red_pixel() {
        for format in [
            image::ImageFormat::Jpeg,
            image::ImageFormat::Gif,
            image::ImageFormat::Tiff,
        ] {
            let image = decode(&encode_rgb(format, [255, 0, 0])).unwrap();
            assert_eq!(image.width, 1);
            assert_eq!(image.height, 1);
            assert!(
                image.pixels[0] > 240 && image.pixels[1] < 20 && image.pixels[2] < 20,
                "{format:?} produced {:?}",
                &image.pixels[..4]
            );
        }
    }

    #[test]
    fn a_broken_jpeg_is_reported() {
        let error = decode(&[0xFF, 0xD8, 0xFF, 0xD9]).unwrap_err();
        assert_eq!(error, "jpeg pixels were not decoded");
    }

    #[test]
    fn png_rgb_round_trips_through_zlib() {
        let raw = [0u8, 255, 0, 0, 0u8, 0, 0, 255];
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut encoder, &raw).unwrap();
        let idat = encoder.finish().unwrap();
        let mut png = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n'];
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&1u32.to_be_bytes());
        ihdr.extend_from_slice(&2u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
        push_chunk(&mut png, b"IHDR", &ihdr);
        push_chunk(&mut png, b"IDAT", &idat);
        push_chunk(&mut png, b"IEND", &[]);
        let image = decode(&png).unwrap();
        assert_eq!(&image.pixels[0..4], &[255, 0, 0, 255]);
        assert_eq!(&image.pixels[4..8], &[0, 0, 255, 255]);
    }

    fn push_chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        png.extend_from_slice(&(data.len() as u32).to_be_bytes());
        png.extend_from_slice(kind);
        png.extend_from_slice(data);
        let mut crc_bytes = kind.to_vec();
        crc_bytes.extend_from_slice(data);
        png.extend_from_slice(&crc32(&crc_bytes).to_be_bytes());
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for byte in data {
            crc ^= *byte as u32;
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        !crc
    }
}
