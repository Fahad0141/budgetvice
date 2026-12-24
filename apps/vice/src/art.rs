//! The window's two pictures, a sunset and the Play button, worked out for the
//! size they have on the screen. A pixel is `0xRRGGBB`, the top row comes first.

type Colour = [f32; 3];

const fn rgb(hex: u32) -> Colour {
    [
        ((hex >> 16) & 255) as f32,
        ((hex >> 8) & 255) as f32,
        (hex & 255) as f32,
    ]
}

fn mix(a: Colour, b: Colour, share: f32) -> Colour {
    let share = share.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
}

fn pixel(c: Colour) -> u32 {
    c.iter()
        .fold(0, |all, &v| (all << 8) | v.round().clamp(0.0, 255.0) as u32)
}

/// A colour between stops, each the share of the way at which it is reached.
fn between(stops: &[(f32, u32)], at: f32) -> Colour {
    let next = stops
        .iter()
        .position(|s| s.0 >= at)
        .unwrap_or(stops.len() - 1)
        .max(1);
    let (a, b) = (stops[next - 1], stops[next]);
    mix(rgb(a.1), rgb(b.1), (at - a.0) / (b.0 - a.0))
}

const SKY: [(f32, u32); 4] = [
    (0.0, 0x2a1250),
    (0.45, 0x84307f),
    (0.8, 0xf26a6d),
    (1.0, 0xffb765),
];
const SUN: [(f32, u32); 3] = [(0.0, 0xfff3b0), (0.5, 0xffc56b), (1.0, 0xff7aa8)];

/// A sky at dusk with a low sun at the right, dark enough at the left for
/// white letters.
pub fn sunset(w: i32, h: i32) -> Vec<u32> {
    let (width, height) = (w as f32, h as f32);
    let radius = height * 0.40;
    let (cx, cy) = (width - height * 0.85, height * 0.60);
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let (y, fy) = (y as f32 + 0.5, (y as f32 + 0.5) / height);
        let sky = between(&SKY, fy);
        let down = (y - (cy - radius)) / (2.0 * radius);
        let sun = between(&SUN, down);
        // Gaps across the lower half, wider further down.
        let row = (down - 0.45) * 7.0;
        let half = 0.10 + 0.06 * row.max(0.0);
        let gap = if row < 0.0 {
            1.0
        } else {
            (((row.fract() - 0.5).abs() - half) * radius * 2.0 / 7.0 + 0.5).clamp(0.0, 1.0)
        };
        for x in 0..w {
            let x = x as f32 + 0.5;
            let shade = 0.62 + 0.38 * (x / width);
            let back = sky.map(|v| v * shade);
            let far = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            let glow = (1.0 - (far - radius) / (radius * 1.6))
                .clamp(0.0, 1.0)
                .powi(2)
                * 0.35;
            let lit = mix(back, rgb(0xffb070), glow);
            let edge = (radius - far + 0.5).clamp(0.0, 1.0);
            out.push(pixel(mix(lit, sun, edge * gap)));
        }
    }
    out
}

/// A rounded button on `back`.
pub fn button(w: i32, h: i32, back: u32, pressed: bool, enabled: bool) -> Vec<u32> {
    let (width, height) = (w as f32, h as f32);
    let corner = height * 0.18;
    let (left, right) = if enabled {
        (rgb(0xa61e4d), rgb(0xd9480f))
    } else {
        (rgb(0x8a8a8a), rgb(0x8a8a8a))
    };
    let shade = if pressed { 0.82 } else { 1.0 };
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let dx = (corner - x).max(x - (width - corner)).max(0.0);
            let dy = (corner - y).max(y - (height - corner)).max(0.0);
            let inside = (corner - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
            let face = mix(left, right, x / width).map(|v| v * shade);
            out.push(pixel(mix(rgb(back), face, inside)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_have_the_size_asked_for() {
        for (w, h) in [(1, 1), (468, 96), (936, 192)] {
            assert_eq!(sunset(w, h).len(), (w * h) as usize);
            assert_eq!(button(w, h, 0xffffff, false, true).len(), (w * h) as usize);
        }
    }

    #[test]
    fn a_button_has_round_corners_and_white_letters_show_on_it() {
        let (w, h) = (420, 44);
        let b = button(w, h, 0xffffff, false, true);
        assert_eq!(b[0], 0xffffff);
        let light = |p: u32| {
            rgb(p)
                .map(|v| v / 255.0)
                .map(|v| ((v + 0.055) / 1.055).powf(2.4))
        };
        for x in [2, w / 2, w - 3] {
            let [r, g, b] = light(b[(h / 2 * w + x) as usize]);
            let contrast = 1.05 / (0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05);
            assert!(contrast > 4.0, "{contrast} at {x}");
        }
    }
}
