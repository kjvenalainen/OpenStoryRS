use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.png");
    if env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("windows") {
        return;
    }

    if let Err(error) = embed_windows_icon() {
        panic!("could not embed Windows executable icon: {error}");
    }
}

fn embed_windows_icon() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let source = File::open(manifest_dir.join("../../assets/icon.png"))?;
    let decoder = png::Decoder::new(source);
    let mut reader = decoder.read_info()?;
    let mut decoded = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut decoded)?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err("assets/icon.png must be an 8-bit RGBA PNG".into());
    }

    let width = info.width as usize;
    let height = info.height as usize;
    let side = width.max(height);
    let offset_x = (side - width) / 2;
    let offset_y = (side - height) / 2;
    let pixels = &decoded[..info.buffer_size()];
    let mut icon = Vec::new();
    let sizes = [16_u32, 24, 32, 48, 64, 128, 256];
    icon.write_all(&0_u16.to_le_bytes())?;
    icon.write_all(&1_u16.to_le_bytes())?;
    icon.write_all(&(sizes.len() as u16).to_le_bytes())?;

    let first_image_offset = 6 + sizes.len() * 16;
    let mut images = Vec::with_capacity(sizes.len());
    let mut next_offset = first_image_offset;
    for size in sizes {
        let image = resized_png(pixels, width, height, side, offset_x, offset_y, size)?;
        icon.push(if size == 256 { 0 } else { size as u8 });
        icon.push(if size == 256 { 0 } else { size as u8 });
        icon.extend_from_slice(&[0, 0]);
        icon.extend_from_slice(&1_u16.to_le_bytes());
        icon.extend_from_slice(&32_u16.to_le_bytes());
        icon.extend_from_slice(&(image.len() as u32).to_le_bytes());
        icon.extend_from_slice(&(next_offset as u32).to_le_bytes());
        next_offset += image.len();
        images.push(image);
    }
    for image in images {
        icon.extend_from_slice(&image);
    }

    let icon_path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("OpenStoryRS.ico");
    fs::write(&icon_path, icon)?;
    let mut resource = winres::WindowsResource::new();
    resource.set("ProductName", "OpenStoryRS");
    resource.set("FileDescription", "OpenStoryRS");
    resource.set("OriginalFilename", "OpenStoryRS.exe");
    resource.set_icon(icon_path.to_str().ok_or("invalid icon output path")?);
    resource.compile()?;
    Ok(())
}

fn resized_png(
    source: &[u8],
    width: usize,
    height: usize,
    side: usize,
    offset_x: usize,
    offset_y: usize,
    size: u32,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let size = size as usize;
    let mut rgba = vec![0; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let source_x = x * side / size;
            let source_y = y * side / size;
            if source_x < offset_x || source_x - offset_x >= width {
                continue;
            }
            if source_y < offset_y || source_y - offset_y >= height {
                continue;
            }
            let source_index = ((source_y - offset_y) * width + source_x - offset_x) * 4;
            let target_index = (y * size + x) * 4;
            rgba[target_index..target_index + 4]
                .copy_from_slice(&source[source_index..source_index + 4]);
        }
    }

    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, size as u32, size as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&rgba)?;
    }
    Ok(png)
}
