//! Valve Texture Format: decodes the largest image of a texture.

use crate::bytes::Reader;

/// Largest accepted width or height. The engine itself stops at 4096.
const MAX_SIZE: usize = 8192;

/// Texture flag of cube maps, which hold several images.
const FLAG_ENVMAP: u32 = 0x4000;

/// An uncompressed picture in the sRGB color space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Red, green, blue and alpha of each pixel, row by row from the top.
    pub rgba: Vec<u8>,
}

/// How the pixels are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    /// Blocks of 4 x 4 pixels in 8 bytes, without gradual transparency.
    Dxt1,
    /// Blocks of 4 x 4 pixels in 16 bytes, with 4 bits of alpha per pixel.
    Dxt3,
    /// Blocks of 4 x 4 pixels in 16 bytes, with interpolated alpha.
    Dxt5,
    /// Plain pixels. Holds the size of one and the position of each channel.
    Plain { size: usize, channels: [usize; 4] },
}

/// Position that stands for a channel that is not stored.
const OPAQUE: usize = usize::MAX;

impl Format {
    /// Identifies the numbers used in the file header.
    const fn from_id(id: u32) -> Option<Self> {
        let (size, channels) = match id {
            13 | 20 => return Some(Self::Dxt1),
            14 => return Some(Self::Dxt3),
            15 => return Some(Self::Dxt5),
            0 => (4, [0, 1, 2, 3]),
            1 => (4, [3, 2, 1, 0]),
            2 => (3, [0, 1, 2, OPAQUE]),
            3 => (3, [2, 1, 0, OPAQUE]),
            11 => (4, [1, 2, 3, 0]),
            12 => (4, [2, 1, 0, 3]),
            16 => (4, [2, 1, 0, OPAQUE]),
            _ => return None,
        };
        Some(Self::Plain { size, channels })
    }

    /// Bytes taken by an image. `None` for impossible sizes.
    fn bytes(self, width: usize, height: usize) -> Option<usize> {
        let blocks = width.div_ceil(4).checked_mul(height.div_ceil(4))?;
        match self {
            Self::Dxt1 => blocks.checked_mul(8),
            Self::Dxt3 | Self::Dxt5 => blocks.checked_mul(16),
            Self::Plain { size, .. } => width.checked_mul(height)?.checked_mul(size),
        }
    }
}

/// Decodes one frame at its full size. The first one is 0.
///
/// Returns `None` for damaged files, for formats we do not know and for frames the
/// file does not have.
pub fn decode(file: &[u8], frame: usize) -> Option<Image> {
    let mut reader = Reader::at(file, 0);
    if reader.take(4)? != b"VTF\0" || reader.u32()? != 7 {
        return None;
    }
    let minor = reader.u32()?;
    let header_size = reader.size()?;
    let width = usize::from(reader.u16()?);
    let height = usize::from(reader.u16()?);
    let flags = reader.u32()?;
    let frames = usize::from(reader.u16()?).max(1);
    let format = Format::from_id(Reader::at(file, 52).u32()?)?;
    reader = Reader::at(file, 56);
    let mips = u32::from(reader.u8()?);
    let small_format = reader.u32()?;
    let small_width = usize::from(reader.u8()?);
    let small_height = usize::from(reader.u8()?);
    let sizes = 1..=MAX_SIZE;
    if !sizes.contains(&width)
        || !sizes.contains(&height)
        || flags & FLAG_ENVMAP != 0
        || frame >= frames
    {
        return None;
    }

    let images = if minor >= 3 {
        // Newer files have a list of resources. 0x30 is the main image.
        let count = Reader::at(file, 68).size()?;
        let mut list = Reader::at(file, 80);
        (0..count.min(32)).find_map(|_| {
            let tag = list.take(4)?;
            let offset = list.size()?;
            (tag.first() == Some(&0x30)).then_some(offset)
        })?
    } else {
        // Older ones have the main image after a small preview.
        let preview = match Format::from_id(small_format) {
            Some(format) if small_width > 0 && small_height > 0 => {
                format.bytes(small_width, small_height)?
            }
            _ => 0,
        };
        header_size.checked_add(preview)?
    };

    // The reduced versions come first, from the smallest to the largest.
    let mut offset = images;
    for level in 1..mips.min(16) {
        let bytes = format.bytes((width >> level).max(1), (height >> level).max(1))?;
        offset = offset.checked_add(bytes.checked_mul(frames)?)?;
    }
    let bytes = format.bytes(width, height)?;
    let offset = offset.checked_add(bytes.checked_mul(frame)?)?;
    let data = Reader::at(file, offset).take(bytes)?;
    let rgba = match format {
        Format::Plain { size, channels } => data
            .chunks_exact(size)
            .flat_map(|pixel| channels.map(|at| pixel.get(at).copied().unwrap_or(255)))
            .collect(),
        _ => decode_blocks(data, width, height, format),
    };
    Some(Image {
        width,
        height,
        rgba,
    })
}

/// Decodes the formats made of 4 x 4 blocks.
fn decode_blocks(data: &[u8], width: usize, height: usize, format: Format) -> Vec<u8> {
    let mut rgba = vec![255; width * height * 4];
    let block_size = if format == Format::Dxt1 { 8 } else { 16 };
    let per_row = width.div_ceil(4);
    for (index, block) in data.chunks_exact(block_size).enumerate() {
        let (alpha, color) = block.split_at(block_size - 8);
        let mut pixels = decode_color(color, format == Format::Dxt1);
        match format {
            Format::Dxt3 => {
                for (i, pixel) in pixels.iter_mut().enumerate() {
                    // Four bits repeated to fill eight.
                    pixel[3] = ((alpha[i / 2] >> (i % 2 * 4)) & 0xF) * 17;
                }
            }
            Format::Dxt5 => decode_alpha(alpha, &mut pixels),
            Format::Dxt1 | Format::Plain { .. } => {}
        }
        for (i, pixel) in pixels.iter().enumerate() {
            let x = index % per_row * 4 + i % 4;
            let y = index / per_row * 4 + i / 4;
            // Blocks at the border may cover pixels that do not exist.
            if x < width && y < height {
                let at = (y * width + x) * 4;
                rgba[at..at + 4].copy_from_slice(pixel);
            }
        }
    }
    rgba
}

/// Decodes the 8 bytes with the colors of a block.
fn decode_color(block: &[u8], allow_transparent: bool) -> [[u8; 4]; 16] {
    let ends = [0, 2].map(|at| u16::from_le_bytes([block[at], block[at + 1]]));
    // Expands 5 or 6 bits to 8, repeating the highest ones.
    let expand = |value: u16, shift: u32, bits: u32| {
        let channel = (value >> shift) & ((1 << bits) - 1);
        (channel << (8 - bits)) | (channel >> (2 * bits - 8))
    };
    let colors = ends.map(|end| [expand(end, 11, 5), expand(end, 5, 6), expand(end, 0, 5)]);
    let mix = |a: u16, b: u16| [0, 1, 2].map(|i| (colors[0][i] * a + colors[1][i] * b) / (a + b));
    let palette = if ends[0] > ends[1] || !allow_transparent {
        [mix(1, 0), mix(0, 1), mix(2, 1), mix(1, 2)].map(|c| (c, 255))
    } else {
        [
            (mix(1, 0), 255),
            (mix(0, 1), 255),
            (mix(1, 1), 255),
            ([0; 3], 0),
        ]
    }
    .map(|([r, g, b], a)| [low_byte(r), low_byte(g), low_byte(b), a]);
    let indices = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    std::array::from_fn(|i| palette[(indices >> (2 * i) & 3) as usize])
}

/// Fills the alpha of a block from its 8 bytes of interpolated alpha.
fn decode_alpha(block: &[u8], pixels: &mut [[u8; 4]; 16]) {
    let [a, b] = [block[0], block[1]].map(u16::from);
    let palette: [u16; 8] = std::array::from_fn(|i| {
        let step = i as u16;
        match (i, a > b) {
            (0, _) => a,
            (1, _) => b,
            (_, true) => ((8 - step) * a + (step - 1) * b) / 7,
            (6, false) => 0,
            (7, false) => 255,
            (_, false) => ((6 - step) * a + (step - 1) * b) / 5,
        }
    });
    // Sixteen indices of three bits each.
    let indices = block[2..8]
        .iter()
        .rev()
        .fold(0u64, |bits, byte| (bits << 8) | u64::from(*byte));
    for (i, pixel) in pixels.iter_mut().enumerate() {
        pixel[3] = low_byte(palette[(indices >> (3 * i) & 7) as usize]);
    }
}

/// Converts a value already known to fit in a byte.
fn low_byte(value: u16) -> u8 {
    u8::try_from(value).unwrap_or(255)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decodes the first frame.
    fn decode(file: &[u8]) -> Option<Image> {
        super::decode(file, 0)
    }

    /// Builds a texture of version 7.2 with the given main image and no
    /// reduced versions.
    fn texture(format: u32, width: u16, height: u16, data: &[u8]) -> Vec<u8> {
        let mut file = vec![0; 80];
        file[..4].copy_from_slice(b"VTF\0");
        file[4] = 7;
        file[8] = 2;
        file[12] = 80;
        file[16..18].copy_from_slice(&width.to_le_bytes());
        file[18..20].copy_from_slice(&height.to_le_bytes());
        file[24] = 1;
        file[52..56].copy_from_slice(&format.to_le_bytes());
        file[56] = 1;
        file[57..61].copy_from_slice(&u32::MAX.to_le_bytes());
        file.extend(data);
        file
    }

    #[test]
    fn plain_formats_are_reordered() {
        let bgra = decode(&texture(12, 1, 1, &[1, 2, 3, 4])).unwrap();
        assert_eq!(bgra.rgba, [3, 2, 1, 4]);
        let bgr = decode(&texture(3, 1, 1, &[1, 2, 3])).unwrap();
        assert_eq!(bgr.rgba, [3, 2, 1, 255]);
    }

    #[test]
    fn dxt1_uses_its_four_colors() {
        // Red and blue ends; the first four pixels use colors 0, 1, 2 and 3.
        let block = [0x00, 0xF8, 0x1F, 0x00, 0b1110_0100, 0, 0, 0];
        let image = decode(&texture(13, 4, 4, &block)).unwrap();
        assert_eq!(image.rgba[..4], [255, 0, 0, 255]);
        assert_eq!(image.rgba[4..8], [0, 0, 255, 255]);
        assert_eq!(image.rgba[8..12], [170, 0, 85, 255]);
        assert_eq!(image.rgba[12..16], [85, 0, 170, 255]);
    }

    #[test]
    fn dxt5_interpolates_alpha() {
        // Alpha from 255 to 0; pixels use indices 0, 1, 2 and then 0.
        let block = [
            255,
            0,
            0b1000_1000,
            0,
            0,
            0,
            0,
            0,
            0xFF,
            0xFF,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        let image = decode(&texture(15, 4, 4, &block)).unwrap();
        let alpha: Vec<u8> = image.rgba.chunks(4).take(4).map(|p| p[3]).collect();
        assert_eq!(alpha, [255, 0, 218, 255]);
        assert_eq!(image.rgba[..3], [255; 3]);
    }

    #[test]
    fn images_smaller_than_a_block_are_cropped() {
        let image = decode(&texture(13, 2, 1, &[0xFF; 8])).unwrap();
        assert_eq!(image.rgba.len(), 2 * 4);
    }

    #[test]
    fn damaged_files_are_refused() {
        let good = texture(13, 4, 4, &[0; 8]);
        assert!(decode(&good).is_some());
        for length in 0..good.len() {
            assert!(decode(&good[..length]).is_none(), "{length}");
        }
        assert!(decode(&texture(99, 4, 4, &[0; 64])).is_none());
        assert!(decode(&texture(13, u16::MAX, 4, &[0; 64])).is_none());
    }
}
