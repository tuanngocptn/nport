//! Gives the Windows exe its icon and its name (ADR-0107). Without them a pinned taskbar button,
//! Explorer and Task Manager show Windows' blank program icon and `nport-desktop.exe`. The window's
//! own icon is set at runtime and covers only the open window.
//!
//! The `.ico` is made here from `icon.png`, one PNG per size, so no derived image is committed.

fn main() {
    println!("cargo:rerun-if-changed=icon.png");
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        windows::embed();
    }
}

#[cfg(windows)]
mod windows {
    use std::fs::File;
    use std::io::{BufWriter, Write};
    use std::path::PathBuf;

    const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

    pub fn embed() {
        let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
        let ico = out.join("nport.ico");
        let (pixels, side) = decode("icon.png");
        let frames: Vec<Vec<u8>> = SIZES
            .iter()
            .map(|&size| encode(&shrink(&pixels, side, size), size))
            .collect();
        write_ico(&ico, &frames);

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico.to_str().expect("OUT_DIR is UTF-8"))
            .set("FileDescription", "NPort")
            .set("ProductName", "NPort")
            .set("CompanyName", "NPort")
            .set("LegalCopyright", "NPort");
        res.compile()
            .expect("embedding the Windows icon and version resource");
    }

    /// RGBA8, square.
    fn decode(path: &str) -> (Vec<u8>, u32) {
        let mut decoder = png::Decoder::new(std::io::BufReader::new(
            File::open(path).expect("apps/desktop/icon.png"),
        ));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().expect("icon.png is a PNG");
        let mut buf = vec![0; reader.output_buffer_size().expect("icon.png has a size")];
        let info = reader.next_frame(&mut buf).expect("icon.png decodes");
        assert_eq!(
            info.color_type,
            png::ColorType::Rgba,
            "icon.png must decode to RGBA"
        );
        assert_eq!(info.width, info.height, "icon.png must be square");
        buf.truncate(info.buffer_size());
        (buf, info.width)
    }

    /// Area-average downscale, in premultiplied alpha so transparent edges do not darken.
    fn shrink(src: &[u8], from: u32, to: u32) -> Vec<u8> {
        let scale = f64::from(from) / f64::from(to);
        let mut out = vec![0u8; (to * to * 4) as usize];
        for y in 0..to {
            for x in 0..to {
                let (x0, x1) = (f64::from(x) * scale, f64::from(x + 1) * scale);
                let (y0, y1) = (f64::from(y) * scale, f64::from(y + 1) * scale);
                let mut acc = [0f64; 4];
                let mut area = 0f64;
                for sy in y0.floor() as u32..(y1.ceil() as u32).min(from) {
                    let wy = (y1.min(f64::from(sy + 1)) - y0.max(f64::from(sy))).max(0.0);
                    for sx in x0.floor() as u32..(x1.ceil() as u32).min(from) {
                        let wx = (x1.min(f64::from(sx + 1)) - x0.max(f64::from(sx))).max(0.0);
                        let w = wx * wy;
                        let i = ((sy * from + sx) * 4) as usize;
                        let a = f64::from(src[i + 3]) / 255.0;
                        for (c, sum) in acc.iter_mut().take(3).enumerate() {
                            *sum += f64::from(src[i + c]) * a * w;
                        }
                        acc[3] += a * w;
                        area += w;
                    }
                }
                let o = ((y * to + x) * 4) as usize;
                let a = acc[3] / area;
                for (slot, sum) in out[o..o + 3].iter_mut().zip(acc) {
                    *slot = if a > 0.0 {
                        (sum / area / a).round().clamp(0.0, 255.0) as u8
                    } else {
                        0
                    };
                }
                out[o + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
        out
    }

    fn encode(rgba: &[u8], size: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, size, size);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        writer.write_image_data(rgba).expect("png data");
        writer.finish().expect("png end");
        bytes
    }

    /// An ICONDIR, one ICONDIRENTRY per frame, then the PNGs, which Windows has read since Vista.
    fn write_ico(path: &std::path::Path, frames: &[Vec<u8>]) {
        let mut f = BufWriter::new(File::create(path).expect("OUT_DIR is writable"));
        let count = u16::try_from(frames.len()).expect("a few frames");
        f.write_all(&[0, 0, 1, 0])
            .and_then(|()| f.write_all(&count.to_le_bytes()))
            .expect("ico");
        let mut offset = 6 + 16 * u32::from(count);
        for (&size, png) in SIZES.iter().zip(frames) {
            let dim = if size >= 256 { 0 } else { size as u8 }; // 0 means 256 in an ICONDIRENTRY
            let len = u32::try_from(png.len()).expect("a small PNG");
            f.write_all(&[dim, dim, 0, 0, 1, 0, 32, 0]).expect("ico");
            f.write_all(&len.to_le_bytes())
                .and_then(|()| f.write_all(&offset.to_le_bytes()))
                .expect("ico");
            offset += len;
        }
        for png in frames {
            f.write_all(png).expect("ico");
        }
        f.flush().expect("ico");
    }
}
