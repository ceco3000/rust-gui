use std::error::Error;
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;

use rgui_graphics_core::Frame;

pub fn write_png(path: &Path, frame: &Frame) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let file = File::create(path)?;
    let mut encoder = png::Encoder::new(
        BufWriter::new(file),
        frame.target.size.width,
        frame.target.size.height,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    let straight_alpha = unpremultiply(&frame.rgba8);
    writer.write_image_data(&straight_alpha)?;
    writer.finish()?;
    Ok(())
}

fn unpremultiply(premultiplied: &[u8]) -> Vec<u8> {
    let mut straight = vec![0_u8; premultiplied.len()];
    for (source, target) in premultiplied
        .chunks_exact(4)
        .zip(straight.chunks_exact_mut(4))
    {
        let alpha = source[3];
        target[3] = alpha;
        if alpha == 0 {
            continue;
        }
        target[0] = unpremultiply_channel(source[0], alpha);
        target[1] = unpremultiply_channel(source[1], alpha);
        target[2] = unpremultiply_channel(source[2], alpha);
    }
    straight
}

fn unpremultiply_channel(channel: u8, alpha: u8) -> u8 {
    let value = (f64::from(channel) * 255.0 / f64::from(alpha)).round() as i32;
    value.clamp(0, 255) as u8
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io::BufReader;

    use rgui_graphics_core::{Frame, RenderTarget};

    use super::write_png;

    #[test]
    fn writes_rgba_png_with_straight_alpha() {
        let frame = Frame::from_pixels(RenderTarget::new(2, 1), vec![128, 64, 32, 128, 9, 8, 7, 0])
            .unwrap();
        let root =
            std::env::temp_dir().join(format!("rgui-vertical-slice-png-{}", std::process::id()));
        let path = root.join("nested").join("frame.png");

        write_png(&path, &frame).unwrap();

        let decoder = png::Decoder::new(BufReader::new(File::open(&path).unwrap()));
        let mut reader = decoder.read_info().unwrap();
        let mut buffer = vec![0_u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).unwrap();
        assert_eq!(info.width, 2);
        assert_eq!(info.height, 1);
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        assert_eq!(
            &buffer[..info.buffer_size()],
            &[255, 128, 64, 128, 0, 0, 0, 0]
        );

        fs::remove_dir_all(root).unwrap();
    }
}
