use gpui::{Background, Bounds, Corners, Edges, Hsla, Pixels, Window, point, px, size};

/// Tokyo Night palette used by the animated cat.
const CAT_BODY: u32 = 0x1f2335;
const CAT_INNER_EAR: u32 = 0xbb9af7;
const CAT_EYE: u32 = 0x7aa2f7;
const CAT_EYE_GLOW: u32 = 0x7dcfff;
const CAT_NOSE: u32 = 0xf7768e;
const CAT_GLOW: u32 = 0x7aa2f7;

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

/// Paint the geometric cat onto the GPU canvas.
pub fn paint_cat(window: &mut Window, blink: f32, tail: f32, breath: f32) {
    let cx0 = 70.0;
    let cy0 = 70.0;
    let scale = 1.0 + breath * 0.02;

    // ---- Background glow quad (pulses with breath) ----
    let glow_size = 150.0 + breath * 20.0;
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - glow_size / 2.0), px(cy0 - glow_size / 2.0)),
            size(px(glow_size), px(glow_size)),
        ),
        CAT_GLOW,
    );

    // ---- Tail (curved, swaying) ----
    let tail_len = 55.0;
    let tail_w = 7.0;
    let segments = 6;
    for i in 0..segments {
        let t = (i as f32) / (segments as f32);
        let _sway = tail * (1.0 - t) * 0.6;
        let tx = cx0 + 45.0 * t;
        let ty = cy0 + 25.0 - t * tail_len * 0.5;
        let quad_w = tail_w * (1.0 - t * 0.5) * scale;
        let quad_h = 9.0 * scale;
        let q = gpui::PaintQuad {
            bounds: Bounds::new(
                point(px(tx - quad_w / 2.0), px(ty - quad_h / 2.0)),
                size(px(quad_w), px(quad_h)),
            ),
            corner_radii: Corners::all(px(3.0)),
            background: Background::from(gpui::rgb(CAT_BODY)),
            border_widths: Edges::default(),
            border_color: Hsla::default(),
            border_style: gpui::BorderStyle::default(),
        };
        window.paint_quad(q);
        let _ = _sway;
    }

    // ---- Body (sitting oval-ish, two quads) ----
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 30.0 * scale), px(cy0 + 5.0)),
            size(px(60.0 * scale), px(40.0 * scale)),
        ),
        CAT_BODY,
    );
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 26.0 * scale), px(cy0 + 12.0)),
            size(px(52.0 * scale), px(28.0 * scale)),
        ),
        CAT_BODY,
    );

    // ---- Head ----
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 22.0 * scale), px(cy0 - 30.0 * scale)),
            size(px(44.0 * scale), px(34.0 * scale)),
        ),
        CAT_BODY,
    );

    // ---- Ears (pointed, approximated by quads) ----
    let ear_h = 16.0 * scale;
    let ear_w = 12.0 * scale;
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 18.0 * scale), px(cy0 - 34.0 * scale)),
            size(px(ear_w), px(ear_h)),
        ),
        CAT_BODY,
    );
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 + 6.0 * scale), px(cy0 - 34.0 * scale)),
            size(px(ear_w), px(ear_h)),
        ),
        CAT_BODY,
    );
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 14.0 * scale), px(cy0 - 31.0 * scale)),
            size(px(ear_w * 0.5), px(ear_h * 0.6)),
        ),
        CAT_INNER_EAR,
    );
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 + 10.0 * scale), px(cy0 - 31.0 * scale)),
            size(px(ear_w * 0.5), px(ear_h * 0.6)),
        ),
        CAT_INNER_EAR,
    );

    // ---- Eyes (glowing, blink closes them) ----
    let eye_open = 1.0 - blink;
    let eye_h = (4.0 * eye_open).max(0.5) * scale;
    let eye_w = 7.0 * scale;
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 13.0 * scale), px(cy0 - 15.0 * scale)),
            size(px(eye_w + 2.0), px(eye_h + 2.0)),
        ),
        CAT_EYE_GLOW,
    );
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 + 6.0 * scale), px(cy0 - 15.0 * scale)),
            size(px(eye_w + 2.0), px(eye_h + 2.0)),
        ),
        CAT_EYE_GLOW,
    );
    if eye_open > 0.1 {
        paint_quad(
            window,
            Bounds::new(
                point(px(cx0 - 12.0 * scale), px(cy0 - 14.0 * scale)),
                size(px(eye_w), px(eye_h)),
            ),
            CAT_EYE,
        );
    }
    if eye_open > 0.1 {
        paint_quad(
            window,
            Bounds::new(
                point(px(cx0 + 7.0 * scale), px(cy0 - 14.0 * scale)),
                size(px(eye_w), px(eye_h)),
            ),
            CAT_EYE,
        );
    }

    // ---- Nose ----
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 2.0 * scale), px(cy0 - 8.0 * scale)),
            size(px(4.0 * scale), px(4.0 * scale)),
        ),
        CAT_NOSE,
    );

    // ---- Whiskers ----
    for (dx, dy) in [(-14.0, -4.0), (-14.0, 0.0), (-14.0, 4.0)] {
        paint_quad(
            window,
            Bounds::new(
                point(px(cx0 + dx * scale), px(cy0 + dy * scale)),
                size(px(10.0 * scale), px(1.0)),
            ),
            CAT_BODY,
        );
    }
    for (dx, dy) in [(10.0, -4.0), (10.0, 0.0), (10.0, 4.0)] {
        paint_quad(
            window,
            Bounds::new(
                point(px(cx0 + dx * scale), px(cy0 + dy * scale)),
                size(px(10.0 * scale), px(1.0)),
            ),
            CAT_BODY,
        );
    }

    // ---- Front paws ----
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 - 16.0 * scale), px(cy0 + 38.0)),
            size(px(14.0 * scale), px(6.0 * scale)),
        ),
        CAT_BODY,
    );
    paint_quad(
        window,
        Bounds::new(
            point(px(cx0 + 2.0 * scale), px(cy0 + 38.0)),
            size(px(14.0 * scale), px(6.0 * scale)),
        ),
        CAT_BODY,
    );
}
