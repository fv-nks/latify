//! Generate the new desktop mark. Run from the repository root.
use std::fs::write;
#[path = "../../src/surco_icon.rs"]
mod surco_icon;
use surco_icon::icon;

fn main() {
    let sizes = [16usize, 24, 32, 48, 64, 128, 256];
    let mut ico = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let mut images = Vec::new();
    for n in sizes {
        let pixels = icon(n);
        if n == 128 {
            write("packaging/windows/surco.rgba", &pixels).unwrap();
        }
        let mask_size = n * n.div_ceil(32) * 4;
        let bytes = n * n * 4;
        let length = 40 + bytes + mask_size;
        let offset = 6 + sizes.len() * 16 + images.len();
        ico.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((length as u32).to_le_bytes());
        ico.extend((offset as u32).to_le_bytes());
        for word in [
            40,
            n as u32,
            n as u32 * 2,
            0x00200001,
            0,
            bytes as u32,
            0,
            0,
            0,
            0,
        ] {
            images.extend(word.to_le_bytes());
        }
        for row in pixels.chunks(n * 4).rev() {
            for c in row.chunks(4) {
                images.extend([c[2], c[1], c[0], c[3]])
            }
        }
        images.resize(images.len() + mask_size, 0);
    }
    ico.extend(images);
    write("packaging/windows/surco.ico", ico).unwrap();
}
