use eframe::egui::{
    self, Align2, Color32 as Color, CornerRadius, FontId, Painter, Pos2, Rect, Response, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};

pub const BG: Color = Color::from_rgb(248, 248, 253);
pub const WHITE: Color = Color::WHITE;
pub const INK: Color = Color::from_rgb(29, 24, 49);
pub const MUTED: Color = Color::from_rgb(101, 96, 123);
pub const BORDER: Color = Color::from_rgb(229, 226, 241);
pub const ACCENT: Color = Color::from_rgb(94, 58, 210);
pub const ACCENT_DARK: Color = Color::from_rgb(76, 43, 183);
pub const TINT: Color = Color::from_rgb(240, 235, 254);
pub const RAIL: Color = Color::from_rgb(28, 23, 50);
pub const RAIL_MUTED: Color = Color::from_rgb(182, 172, 210);
pub const GREEN: Color = Color::from_rgb(16, 110, 82);

#[derive(Clone, Copy)]
pub enum Icon {
    Archive,
    Home,
    Folder,
    Plus,
    Shield,
    Clock,
    File,
    Check,
    Extract,
    Search,
    Arrow,
    Back,
    Trash,
    Lock,
}

#[derive(Clone, Copy)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Navigation { selected: bool },
}

pub fn install(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BG;
    visuals.window_fill = WHITE;
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = TINT;
    visuals.selection.stroke.color = ACCENT;
    visuals.extreme_bg_color = WHITE;
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = vec2(9.0, 9.0);
        style.spacing.interact_size.y = 31.0;
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(15.0));
    });
}

pub fn text(
    painter: &Painter,
    position: Pos2,
    align: Align2,
    value: &str,
    size: f32,
    color: Color,
) {
    painter.text(position, align, value, FontId::proportional(size), color);
}

fn stroke_line(painter: &Painter, points: &[Pos2], stroke: Stroke) {
    painter.add(Shape::line(points.to_vec(), stroke));
}

pub fn icon(painter: &Painter, bounds: Rect, kind: Icon, color: Color) {
    let side = bounds.width().min(bounds.height());
    let origin = bounds.center() - Vec2::splat(side / 2.0);
    let point = |x, y| origin + vec2(x, y) * (side / 24.0);
    let box_at = |x1, y1, x2, y2| Rect::from_min_max(point(x1, y1), point(x2, y2));
    let stroke = Stroke::new((side * 0.077).max(1.0), color);
    let line = |points: &[(f32, f32)]| {
        stroke_line(
            painter,
            &points.iter().map(|&(x, y)| point(x, y)).collect::<Vec<_>>(),
            stroke,
        )
    };
    let rounded = |x1, y1, x2, y2, radius| {
        painter.rect_stroke(box_at(x1, y1, x2, y2), radius, stroke, StrokeKind::Inside);
    };
    match kind {
        Icon::Archive => {
            rounded(4.0, 7.0, 20.0, 20.0, 2.0);
            rounded(3.0, 4.0, 21.0, 8.5, 1.0);
            line(&[
                (12.0, 9.0),
                (12.0, 11.0),
                (13.7, 11.0),
                (13.7, 13.0),
                (11.7, 13.0),
                (11.7, 15.0),
            ]);
            rounded(10.0, 15.0, 14.0, 18.0, 1.0);
        }
        Icon::Home => {
            line(&[(3.0, 11.0), (12.0, 4.0), (21.0, 11.0)]);
            line(&[
                (5.0, 10.0),
                (5.0, 20.0),
                (10.0, 20.0),
                (10.0, 14.0),
                (14.0, 14.0),
                (14.0, 20.0),
                (19.0, 20.0),
                (19.0, 10.0),
            ]);
        }
        Icon::Folder => {
            line(&[
                (3.0, 18.0),
                (3.0, 6.0),
                (9.0, 6.0),
                (11.0, 8.0),
                (20.0, 8.0),
                (20.0, 10.0),
            ]);
            line(&[
                (3.0, 18.0),
                (6.0, 11.0),
                (22.0, 11.0),
                (19.0, 19.0),
                (4.0, 19.0),
                (3.0, 18.0),
            ]);
        }
        Icon::Plus => {
            line(&[(12.0, 5.0), (12.0, 19.0)]);
            line(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Shield => {
            line(&[
                (12.0, 3.0),
                (20.0, 6.5),
                (20.0, 12.0),
                (18.7, 16.3),
                (16.0, 19.0),
                (12.0, 21.0),
                (8.0, 19.0),
                (5.3, 16.3),
                (4.0, 12.0),
                (4.0, 6.5),
                (12.0, 3.0),
            ]);
            line(&[(8.5, 12.0), (11.0, 14.4), (15.8, 9.3)]);
        }
        Icon::Clock => {
            painter.circle_stroke(point(12.0, 12.0), side * 0.36, stroke);
            line(&[(12.0, 7.0), (12.0, 12.0), (15.5, 14.0)]);
        }
        Icon::File => {
            line(&[
                (6.0, 3.0),
                (14.8, 3.0),
                (19.0, 7.0),
                (19.0, 21.0),
                (6.0, 21.0),
                (6.0, 3.0),
            ]);
            line(&[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
            line(&[(9.0, 12.0), (16.0, 12.0)]);
            line(&[(9.0, 16.0), (15.0, 16.0)]);
        }
        Icon::Check => line(&[(4.0, 12.0), (9.0, 17.0), (20.0, 6.0)]),
        Icon::Extract => {
            line(&[(12.0, 3.0), (12.0, 15.0)]);
            line(&[(7.5, 11.0), (12.0, 15.5), (16.5, 11.0)]);
            line(&[(4.0, 16.0), (4.0, 21.0), (20.0, 21.0), (20.0, 16.0)]);
        }
        Icon::Search => {
            painter.circle_stroke(point(10.3, 10.4), side * 0.24, stroke);
            line(&[(14.5, 14.5), (19.7, 19.7)]);
        }
        Icon::Arrow => line(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)]),
        Icon::Back => line(&[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)]),
        Icon::Trash => {
            line(&[(4.0, 7.0), (20.0, 7.0)]);
            line(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]);
            line(&[(6.0, 7.0), (7.5, 20.0), (16.5, 20.0), (18.0, 7.0)]);
        }
        Icon::Lock => {
            rounded(5.5, 10.0, 18.5, 20.5, 2.0);
            line(&[
                (8.5, 10.0),
                (8.5, 6.0),
                (10.2, 4.0),
                (13.8, 4.0),
                (15.5, 6.0),
                (15.5, 10.0),
            ]);
            line(&[(12.0, 14.0), (12.0, 17.0)]);
        }
    }
}

pub fn panel(painter: &Painter, bounds: Rect, radius: u8, fill: Color, outline: Color) {
    painter.rect(
        bounds,
        radius,
        fill,
        Stroke::new(1.0_f32, outline),
        StrokeKind::Inside,
    );
}

pub fn button(ui: &mut Ui, bounds: Rect, name: &str, glyph: Icon, style: ButtonStyle) -> Response {
    let mut response = ui.interact(bounds, ui.id().with(name), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    if response.hovered() {
        response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let interactive = response.hovered() || response.has_focus();
    let (fill, edge, fg, icon_color) = match style {
        ButtonStyle::Primary => (
            if interactive { ACCENT_DARK } else { ACCENT },
            Color::TRANSPARENT,
            WHITE,
            WHITE,
        ),
        ButtonStyle::Secondary => (if interactive { TINT } else { WHITE }, BORDER, INK, ACCENT),
        ButtonStyle::Navigation { selected } => (
            if selected {
                Color::from_rgb(62, 46, 105)
            } else if interactive {
                Color::from_rgb(49, 39, 78)
            } else {
                Color::TRANSPARENT
            },
            Color::TRANSPARENT,
            if selected { WHITE } else { RAIL_MUTED },
            if selected {
                Color::from_rgb(198, 180, 255)
            } else {
                RAIL_MUTED
            },
        ),
    };
    panel(ui.painter(), bounds, 10, fill, edge);
    if response.has_focus() {
        ui.painter().rect_stroke(
            bounds.shrink(2.0),
            8,
            Stroke::new(1.2_f32, icon_color),
            StrokeKind::Inside,
        );
    }
    let mark = Rect::from_center_size(
        pos2(bounds.left() + 21.0, bounds.center().y),
        Vec2::splat(18.0),
    );
    icon(ui.painter(), mark, glyph, icon_color);
    text(
        ui.painter(),
        pos2(bounds.left() + 38.0, bounds.center().y),
        Align2::LEFT_CENTER,
        name,
        15.0,
        fg,
    );
    response
}

pub fn brand(painter: &Painter, origin: Pos2) {
    let bounds = Rect::from_min_size(origin, Vec2::splat(43.0));
    painter.rect_filled(bounds, 12, Color::from_rgb(108, 72, 231));
    icon(painter, bounds.shrink(8.5), Icon::Archive, WHITE);
    text(
        painter,
        origin + vec2(54.0, 11.0),
        Align2::LEFT_CENTER,
        "ProZipHL",
        24.0,
        WHITE,
    );
    text(
        painter,
        origin + vec2(55.0, 33.0),
        Align2::LEFT_CENTER,
        "Gestore archivi",
        13.0,
        RAIL_MUTED,
    );
}

pub fn hero_art(painter: &Painter, bounds: Rect) {
    let painter = painter.with_clip_rect(bounds);
    let scale = (bounds.width() / 284.0).min(bounds.height() / 248.0);
    let origin = bounds.center() - vec2(142.0, 124.0) * scale;
    let p = |x, y| origin + vec2(x, y) * scale;
    let color = Color::from_rgb;
    let polygon = |points: &[(f32, f32)], fill| {
        painter.add(Shape::convex_polygon(
            points.iter().map(|&(x, y)| p(x, y)).collect(),
            fill,
            Stroke::NONE,
        ));
    };

    for radius in [83.0, 99.0, 116.0] {
        painter.circle_stroke(
            p(151.0, 118.0),
            radius * scale,
            Stroke::new(1.0_f32, color(222, 209, 250)),
        );
    }
    for (x, y, radius) in [
        (25.0, 93.0, 2.5),
        (233.0, 33.0, 3.0),
        (250.0, 162.0, 3.0),
        (79.0, 202.0, 2.0),
        (70.0, 38.0, 2.5),
    ] {
        painter.circle_filled(p(x, y), radius * scale, color(174, 145, 247));
    }
    let shadow_color = Color::from_rgba_unmultiplied(104, 75, 186, 27);
    painter.add(Shape::ellipse_filled(
        p(151.0, 188.0),
        vec2(88.0, 17.0) * scale,
        shadow_color,
    ));

    // The light sheet sits behind the archive, with a folded corner.
    polygon(
        &[
            (129.0, 57.0),
            (191.0, 38.0),
            (214.0, 55.0),
            (235.0, 115.0),
            (151.0, 137.0),
        ],
        color(214, 194, 252),
    );
    polygon(
        &[
            (125.0, 51.0),
            (188.0, 32.0),
            (210.0, 49.0),
            (231.0, 110.0),
            (149.0, 136.0),
        ],
        color(255, 253, 255),
    );
    polygon(
        &[(188.0, 32.0), (194.0, 54.0), (210.0, 49.0)],
        color(219, 201, 252),
    );
    for (x, y, length) in [
        (145.0, 65.0, 34.0),
        (150.0, 77.0, 49.0),
        (154.0, 89.0, 37.0),
    ] {
        painter.line_segment(
            [p(x, y), p(x + length, y - length * 0.30)],
            Stroke::new(2.6 * scale, color(197, 174, 246)),
        );
    }

    // Same silhouette as the toolbar icon, rendered with three faces.
    polygon(
        &[(54.0, 111.0), (123.0, 89.0), (220.0, 118.0), (151.0, 142.0)],
        color(173, 139, 255),
    );
    polygon(
        &[(54.0, 111.0), (151.0, 142.0), (151.0, 193.0), (54.0, 163.0)],
        color(122, 79, 237),
    );
    polygon(
        &[
            (151.0, 142.0),
            (220.0, 118.0),
            (220.0, 169.0),
            (151.0, 193.0),
        ],
        color(88, 52, 198),
    );
    polygon(
        &[(48.0, 105.0), (122.0, 81.0), (226.0, 111.0), (151.0, 136.0)],
        color(198, 171, 255),
    );
    polygon(
        &[(48.0, 105.0), (151.0, 136.0), (151.0, 148.0), (48.0, 117.0)],
        color(148, 105, 250),
    );
    polygon(
        &[
            (151.0, 136.0),
            (226.0, 111.0),
            (226.0, 122.0),
            (151.0, 149.0),
        ],
        color(114, 72, 229),
    );
    for step in 0..6 {
        let x = 119.0 + step as f32 * 4.2;
        let y = 93.0 + step as f32 * 1.2;
        painter.line_segment(
            [p(x - 1.0, y + 3.0), p(x + 2.0, y - 2.5)],
            Stroke::new(1.8 * scale, color(251, 247, 255)),
        );
    }
    polygon(
        &[
            (150.0, 105.0),
            (163.0, 109.0),
            (157.0, 115.0),
            (144.0, 111.0),
        ],
        WHITE,
    );
    painter.line_segment(
        [p(75.0, 144.0), p(111.0, 155.0)],
        Stroke::new(2.0 * scale, color(216, 199, 255)),
    );

    let mark = Rect::from_center_size(p(228.0, 181.0), vec2(44.0, 44.0) * scale);
    panel(&painter, mark, 12, WHITE, color(219, 207, 246));
    icon(&painter, mark.shrink(10.0 * scale), Icon::Extract, ACCENT);
}

pub fn status_pill(painter: &Painter, bounds: Rect) {
    let tint = Color::from_rgb(230, 246, 239);
    panel(painter, bounds, 14, tint, tint);
    painter.circle_filled(pos2(bounds.left() + 14.0, bounds.center().y), 3.6, GREEN);
    text(
        painter,
        pos2(bounds.left() + 25.0, bounds.center().y),
        Align2::LEFT_CENTER,
        "Solo in locale",
        13.0,
        GREEN,
    );
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(WHITE)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(20))
}
