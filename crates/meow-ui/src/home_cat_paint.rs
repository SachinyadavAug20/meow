use gpui::{Background, Bounds, Corners, Edges, Hsla, Pixels, Window, point, px, size};

/// Tokyo Night palette used by the animated cat emblem.
const CAT_BODY: u32 = 0x161824;
const CAT_EYE: u32 = 0x7aa2f7;
const CAT_EYE_GLOW: u32 = 0x7dcfff;
const CAT_NOSE: u32 = 0xf7768e;

/// Soft glow tint applied behind the cat head (10% alpha).
const CAT_GLOW_SOFT: u32 = 0x7aa2f7;

/// Paint a filled quad.
pub fn paint_quad(window: &mut Window, bounds: Bounds<Pixels>, color: u32) {
    let quad = gpui::PaintQuad {
        bounds,
        corner_radii: Corners::default(),
        background: Background::from(gpui::rgb(color)),
        border_widths: Edges::default(),
        border_color: Hsla::default(),
        border_style: gpui::BorderStyle::default(),
    };
    window.paint_quad(quad);
}

/// Paint a geometric cat emblem anchored strictly to `bounds.origin`.
///
/// All coordinates are relative to `bounds.origin`, so the emblem renders
/// wherever its canvas is placed instead of hard-coded at `(0, 0)`. The
/// canvas is sized 88×72 and the emblem sits centered inside it.
pub fn paint_cat(
    window: &mut Window,
    bounds: &Bounds<Pixels>,
    blink: f32,
    _tail: f32,
    _breath: f32,
) {
    let ox = bounds.origin.x.to_f64() as f32;
    let oy = bounds.origin.y.to_f64() as f32;

    // Emblem canvas is 88×72; center the cat roughly in its middle.
    // Cat occupies ~56 wide × 44 tall, centered at (44, 36).
    let cx0 = ox + 44.0;
    let cy0 = oy + 36.0;

    // ---- Soft radial glow pill behind the head (transparent canvas blend) ----
    let glow_w = 70.0;
    let glow_h = 42.0;
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - glow_w / 2.0), px(cy0 - 16.0 - glow_h / 2.0)),
            size(px(glow_w), px(glow_h)),
        ),
        CAT_GLOW_SOFT,
    );

    // ---- Head ----
    let head_w = 30.0;
    let head_h = 26.0;
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - head_w / 2.0), px(cy0 - 8.0 - head_h / 2.0)),
            size(px(head_w), px(head_h)),
        ),
        CAT_BODY,
    );

    // ---- Ears (pointed, approximated by two side quads) ----
    let ear_w = 10.0;
    let ear_h = 14.0;
    paint_quad(
        window,
        Bounds::new(
            point(
                px(cx0 - head_w / 2.0 - 4.0),
                px(cy0 - 8.0 - head_h / 2.0 - 6.0),
            ),
            size(px(ear_w), px(ear_h)),
        ),
        CAT_BODY,
    );
    paint_quad(
        window,
        Bounds::new(
            point(
                px(cx0 + head_w / 2.0 - 6.0),
                px(cy0 - 8.0 - head_h / 2.0 - 6.0),
            ),
            size(px(ear_w), px(ear_h)),
        ),
        CAT_BODY,
    );

    // ---- Eyes (blinking) ----
    let eye_open = (1.0 - blink).clamp(0.0, 1.0);
    let eye_h = (4.0 * eye_open).max(0.5);
    let eye_w = 6.0;
    // Glow behind each eye.
    for ex in [-10.0, 10.0] {
        paint_quad(
            window,
            Bounds::new(
                point(px(cx0 + ex - 3.0), px(cy0 - 4.0 - 2.0)),
                size(px(eye_w + 2.0), px(eye_h + 2.0)),
            ),
            CAT_EYE_GLOW,
        );
    }
    // Pupils.
    if eye_open > 0.1 {
        for ex in [-9.0, 9.0] {
            paint_quad(
                window,
                Bounds::new(
                    point(px(cx0 + ex - 2.0), px(cy0 - 3.0)),
                    size(px(eye_w), px(eye_h)),
                ),
                CAT_EYE,
            );
        }
    }

    // ---- Nose ----
    paint_quad(
        window,
        Bounds::new(point(px(cx0 - 2.0), px(cy0 + 1.0)), size(px(4.0), px(4.0))),
        CAT_NOSE,
    );

    // ---- Whiskers ----
    for dx in [-12.0, 12.0] {
        for dy in [-3.0, 0.0, 3.0] {
            paint_quad(
                window,
                Bounds::new(
                    point(px(cx0 + dx), px(cy0 + 3.0 + dy)),
                    size(px(10.0), px(1.0)),
                ),
                CAT_BODY,
            );
        }
    }

    // ---- Body (soft pill below head) ----
    let body_w = 36.0;
    let body_h = 14.0;
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - body_w / 2.0), px(cy0 + 10.0 - body_h / 2.0)),
            size(px(body_w), px(body_h)),
        ),
        CAT_BODY,
    );
}
