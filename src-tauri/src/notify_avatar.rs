//! Avatar für Desktop-Benachrichtigungen: Bei genau einer neuen Mail zeigt die Meldung das
//! Logo der Absender-Domain (Favicon) oder die Initialen, je nach Einstellung „Avatare“.
//! Das Bild wird als kleines PNG gezeichnet und im Cache-Ordner der App abgelegt, weil die
//! Benachrichtigungsdienste (Linux: freedesktop, Windows: Toasts) eine Bilddatei erwarten.
//! Dieselbe Zeichenroutine liefert den Zähler auf dem Taskleistensymbol unter Windows.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use image::{imageops, Rgba, RgbaImage};
use std::sync::OnceLock;

/// Kantenlänge des Bildes in Pixeln.
pub const SIZE: u32 = 96;

/// Fette Systemschrift für die Initialen (einmal pro Start gesucht).
fn font() -> Option<&'static FontVec> {
    static FONT: OnceLock<Option<FontVec>> = OnceLock::new();
    FONT.get_or_init(|| {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        let families = [
            fontdb::Family::Name("Segoe UI"),
            fontdb::Family::Name("Inter"),
            fontdb::Family::Name("Noto Sans"),
            fontdb::Family::Name("DejaVu Sans"),
            fontdb::Family::Name("Liberation Sans"),
            fontdb::Family::Name("Cantarell"),
            fontdb::Family::Name("Arial"),
            fontdb::Family::SansSerif,
        ];
        let query = fontdb::Query { families: &families, weight: fontdb::Weight::BOLD, ..Default::default() };
        let id = db.query(&query)?;
        db.with_face_data(id, |data, index| FontVec::try_from_vec_and_index(data.to_vec(), index).ok()).flatten()
    })
    .as_ref()
}

/// Farbe „#rrggbb“ als Pixel.
fn hex(color: &str) -> Rgba<u8> {
    let c = color.trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(c.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(0x80);
    Rgba([p(0), p(2), p(4), 255])
}

/// Kreis mit weicher Kante in der Farbe `fill`.
fn circle(fill: Rgba<u8>) -> RgbaImage {
    let r = SIZE as f32 / 2.0;
    RgbaImage::from_fn(SIZE, SIZE, |x, y| {
        let d = ((x as f32 + 0.5 - r).powi(2) + (y as f32 + 0.5 - r).powi(2)).sqrt();
        let a = (r - d + 0.5).clamp(0.0, 1.0);
        Rgba([fill[0], fill[1], fill[2], (a * 255.0) as u8])
    })
}

/// Initialen weiß auf farbigem Kreis, wie in der Mailliste.
pub fn initials(text: &str, color: &str) -> RgbaImage {
    text_on_circle(text, 0.4, hex("#ffffff"), hex(color))
}

/// Zähler für das Taskleistensymbol: dunkle Zahl auf hellem Kreis, ab 100 „99+“.
/// `None` ohne passende Schrift; ein leerer Kreis wäre als Zähler irreführend.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn counter(n: u32, size: u32) -> Option<RgbaImage> {
    font()?;
    let text = counter_text(n);
    let height = match text.len() { 1 => 0.92, 2 => 0.78, _ => 0.56 };
    let img = text_on_circle(&text, height, hex("#2a1f7a"), hex("#ded9ff"));
    Some(imageops::resize(&img, size, size, imageops::FilterType::Lanczos3))
}

fn counter_text(n: u32) -> String {
    if n > 99 { "99+".into() } else { n.to_string() }
}

/// Text mittig auf einem farbigen Kreis; `height` ist die Schrifthöhe als Anteil der Kantenlänge.
fn text_on_circle(text: &str, height: f32, ink: Rgba<u8>, fill: Rgba<u8>) -> RgbaImage {
    let mut img = circle(fill);
    let Some(font) = font() else { return img };
    let scaled = font.as_scaled(PxScale::from(SIZE as f32 * height));
    // Breite und Höhe der Zeichenkette bestimmen, dann mittig setzen.
    let mut glyphs = Vec::new();
    let mut x = 0.0;
    let mut prev = None;
    for ch in text.chars() {
        let id = scaled.glyph_id(ch);
        if let Some(p) = prev { x += scaled.kern(p, id); }
        glyphs.push(id.with_scale_and_position(scaled.scale(), ab_glyph::point(x, 0.0)));
        x += scaled.h_advance(id);
        prev = Some(id);
    }
    let outlined: Vec<_> = glyphs.into_iter().filter_map(|g| font.outline_glyph(g)).collect();
    let Some(bounds) = outlined.iter().map(|g| g.px_bounds()).reduce(|a, b| ab_glyph::Rect {
        min: ab_glyph::point(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
        max: ab_glyph::point(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
    }) else { return img };
    let dx = (SIZE as f32 - (bounds.max.x - bounds.min.x)) / 2.0 - bounds.min.x;
    let dy = (SIZE as f32 - (bounds.max.y - bounds.min.y)) / 2.0 - bounds.min.y;
    for g in outlined {
        let b = g.px_bounds();
        g.draw(|gx, gy, cov| {
            let px = (b.min.x + dx) as i32 + gx as i32;
            let py = (b.min.y + dy) as i32 + gy as i32;
            if px < 0 || py < 0 || px >= SIZE as i32 || py >= SIZE as i32 { return; }
            let p = img.get_pixel_mut(px as u32, py as u32);
            let c = cov.clamp(0.0, 1.0);
            for i in 0..3 { p[i] = (p[i] as f32 * (1.0 - c) + ink[i] as f32 * c) as u8; }
        });
    }
    img
}

/// Logo mittig auf weißem Kreis. `None`, wenn sich das Bild nicht lesen lässt (etwa SVG).
pub fn logo(bytes: &[u8]) -> Option<RgbaImage> {
    let icon = image::load_from_memory(bytes).ok()?.to_rgba8();
    let inner = (SIZE as f32 * 0.6) as u32;
    let icon = imageops::resize(&icon, inner, inner, imageops::FilterType::Lanczos3);
    let mut img = circle(Rgba([255, 255, 255, 255]));
    let off = ((SIZE - inner) / 2) as i64;
    imageops::overlay(&mut img, &icon, off, off);
    Some(img)
}

/// Als PNG kodieren.
pub fn png(img: &RgbaImage) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialen_auf_farbigem_kreis() {
        let img = initials("AM", "#0f6cbd");
        assert_eq!(img.dimensions(), (SIZE, SIZE));
        // Ecken durchsichtig, Rand des Kreises in der Farbe.
        assert_eq!(img.get_pixel(0, 0)[3], 0);
        assert_eq!(*img.get_pixel(SIZE / 2, 4), Rgba([0x0f, 0x6c, 0xbd, 255]));
        if font().is_some() {
            // Irgendwo in der Mitte ist Schrift (heller als der Hintergrund).
            let bright = (30..66).flat_map(|y| (20..76).map(move |x| (x, y))).any(|(x, y)| img.get_pixel(x, y)[0] > 200);
            assert!(bright);
        }
        assert!(png(&img).is_some_and(|b| b.starts_with(b"\x89PNG")));
    }

    #[test]
    fn zaehler_bis_99_dann_plus() {
        assert_eq!((counter_text(1), counter_text(99), counter_text(100)), ("1".into(), "99".into(), "99+".into()));
        if let Some(img) = counter(12, 32) {
            assert_eq!(img.dimensions(), (32, 32));
            assert_eq!(img.get_pixel(0, 0)[3], 0);
            assert!(img.pixels().any(|p| p[3] == 255 && p[0] < 90), "Zahl ist zu sehen");
        }
    }

    #[test]
    fn logo_auf_weissem_kreis() {
        let red = RgbaImage::from_pixel(16, 16, Rgba([220, 0, 0, 255]));
        let bytes = png(&red).unwrap();
        let img = logo(&bytes).unwrap();
        assert_eq!(*img.get_pixel(SIZE / 2, SIZE / 2), Rgba([220, 0, 0, 255]));
        assert_eq!(*img.get_pixel(SIZE / 2, 6), Rgba([255, 255, 255, 255]));
        assert!(logo(b"<svg xmlns='x'/>").is_none());
    }
}
