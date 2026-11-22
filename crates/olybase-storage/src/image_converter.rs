use std::io::Cursor;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits};
use image::imageops::FilterType;
use thiserror::Error;

const MAX_DIMENSION: u32 = 8192;
const MAX_ALLOC: u64 = 512 * 1024 * 1024; // 512MiB

#[derive(Debug, Error)]
pub enum ImageConverterError {
    #[error("image error: {0}")]
    Image(#[from] ImageError),
    #[error("unrecognised image format")]
    UnknownFormat,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Decodes, resizes and re-encodes images. Output defaults to WebP (lossless).
/// Rejects images wider/taller than 8192px or needing more than 512 MiB to decode.
/// Applies EXIF orientation; metadata (incl. GPS) is stripped on encode.
/// Animated formats are reduced to their first frame.
#[derive(Clone)]
pub struct ImageHelper {
    image: DynamicImage,
    source_format: ImageFormat,
    output_format: ImageFormat,
    filter: FilterType,
}

impl ImageHelper {
    /// Decodes `image_bytes`, detecting the format from its contents and applying EXIF orientation.
    /// Fails if the format is unrecognized or the image exceeds the size limits.
    pub fn new(image_bytes: &[u8]) -> Result<Self, ImageConverterError> {
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_DIMENSION);
        limits.max_image_height = Some(MAX_DIMENSION);
        limits.max_alloc = Some(MAX_ALLOC);

        let mut reader = ImageReader::new(Cursor::new(image_bytes)).with_guessed_format()?;
        let source_format = reader.format().ok_or(ImageConverterError::UnknownFormat)?;
        reader.limits(limits);

        let mut decoder = reader.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);

        Ok(Self {
            image,
            filter: FilterType::Lanczos3,
            source_format,
            output_format: ImageFormat::WebP,
        })
    }

    /// Used for getting the source format
    pub fn source_format(&self) -> ImageFormat {
        self.source_format
    }

    /// Used for resizing the images
    pub fn filter(mut self, filter: FilterType) -> Self {
        self.filter = filter;
        self
    }

    /// Used for changing the outputted image format
    pub fn output_format(mut self, format: ImageFormat) -> Self {
        self.output_format = format;
        self
    }

    /// Makes images fit within X pixels
    pub fn fit_within(mut self, max: u32) -> Self {
        if self.image.width() > max || self.image.height() > max {
            self.image = self.image.resize(max, max, self.filter);
        }
        self
    }

    /// Encode the image in the configured output format
    pub fn make_image(&self) -> Result<Vec<u8>, ImageConverterError> {
        encode(&self.image, self.output_format)
    }

    /// Produces square, encoded variants of the image at each requested size.
    ///
    /// Non-square images are center-cropped to a square first. The crop is done
    /// once at the largest needed size, and smaller sizes are derived from it, so
    /// the expensive full-resolution resize only happens once.
    ///
    /// If the source is smaller than a requested size, it is upscaled with
    /// [`FilterType::Nearest`] instead of the configured filter. This keeps pixel
    /// art crisp (e.g. a 64×64 source becomes clean 2× and 4× blocks at 128 and
    /// 256) rather than blurry. Sizes equal to the source's short side reuse the
    /// original pixels unchanged.
    ///
    /// Each variant is encoded with the configured output format.
    pub fn square_variants<L: Copy>(
        &self,
        sizes: &[(L, u32)],
    ) -> Result<Vec<(L, Vec<u8>)>, ImageConverterError> {
        let Some(largest) = sizes.iter().map(|&(_, s)| s).max() else {
            return Ok(Vec::new());
        };

        let (w, h) = (self.image.width(), self.image.height());
        let short_side = w.min(h);

        let (base, base_size) = if short_side <= largest {
            let x = (w - short_side) / 2;
            let y = (h - short_side) / 2;
            (self.image.crop_imm(x, y, short_side, short_side), short_side)
        } else {
            (self.image.resize_to_fill(largest, largest, self.filter), largest)
        };

        sizes
            .iter()
            .map(|&(label, size)| {
                let bytes = if size == base_size {
                    encode(&base, self.output_format)?
                } else {
                    let filter = if size > base_size { FilterType::Nearest } else { self.filter };
                    encode(&base.resize_exact(size, size, filter), self.output_format)?
                };
                Ok((label, bytes))
            })
            .collect()
    }
}

fn encode(image: &DynamicImage, format: ImageFormat) -> Result<Vec<u8>, ImageConverterError> {
    let image = match format {
        ImageFormat::Jpeg => DynamicImage::ImageRgb8(image.to_rgb8()),
        _ if image.color().has_alpha() => DynamicImage::ImageRgba8(image.to_rgba8()),
        _ => DynamicImage::ImageRgb8(image.to_rgb8()),
    };

    let mut buf = Cursor::new(Vec::new());
    image.write_to(&mut buf, format)?;
    Ok(buf.into_inner())
}