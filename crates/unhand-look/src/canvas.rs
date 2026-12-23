//! A surface to draw on, measured in units of 1/96 inch like Windows itself.

use tiny_skia::{
    FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder,
    Pixmap, Point, PremultipliedColorU8, Shader, SpreadMode, Stroke, StrokeDash, Transform,
};

use crate::color::{Color, GOLD, PINK};

/// Where something is, in units of 1/96 inch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    /// Distance from the left edge.
    pub x: f32,
    /// Distance from the top edge.
    pub y: f32,
    /// How wide it is.
    pub width: f32,
    /// How tall it is.
    pub height: f32,
}

impl Area {
    /// An area with its top left corner at `x`, `y`.
    #[must_use]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Whether a point lies inside.
    #[must_use]
    pub fn contains(self, x: f32, y: f32) -> bool {
        (self.x..self.right()).contains(&x) && (self.y..self.bottom()).contains(&y)
    }

    pub(crate) fn right(self) -> f32 {
        self.x + self.width
    }

    pub(crate) fn bottom(self) -> f32 {
        self.y + self.height
    }

    pub(crate) fn middle(self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// The same area with `by` more room on every side.
    pub(crate) fn grown(self, by: f32) -> Self {
        Self {
            x: self.x - by,
            y: self.y - by,
            width: self.width + 2.0 * by,
            height: self.height + 2.0 * by,
        }
    }
}

/// What to paint with.
#[derive(Clone, Copy, Debug)]
pub enum Ink {
    /// One color.
    Flat(Color),
    /// Gold in the top left corner of an area, turning pink towards the other end.
    Dawn(Area),
}

impl From<Color> for Ink {
    fn from(color: Color) -> Self {
        Self::Flat(color)
    }
}

impl Ink {
    fn paint(self) -> Paint<'static> {
        let shader = match self {
            Self::Flat(color) => Shader::SolidColor(color.solid()),
            Self::Dawn(area) => {
                let stops = vec![
                    GradientStop::new(0.0, GOLD.solid()),
                    GradientStop::new(1.0, PINK.solid()),
                ];
                LinearGradient::new(
                    Point::from_xy(area.x, area.y),
                    Point::from_xy(area.right(), area.bottom()),
                    stops,
                    SpreadMode::Pad,
                    Transform::identity(),
                )
                .unwrap_or(Shader::SolidColor(PINK.solid()))
            }
        };
        Paint {
            shader,
            anti_alias: true,
            ..Paint::default()
        }
    }
}

/// A picture in the making.
pub struct Canvas {
    pixels: Pixmap,
    scale: f32,
    window: Option<Mask>,
}

impl Canvas {
    /// An empty canvas on which one unit takes `scale` pixels.
    pub fn new(width: f32, height: f32, scale: f32) -> Self {
        let pixels = Pixmap::new(whole(width * scale), whole(height * scale));
        Self {
            pixels: pixels.expect("a picture is at least one pixel and fits in memory"),
            scale,
            window: None,
        }
    }

    pub fn finish(self) -> Pixmap {
        self.pixels
    }

    pub const fn scale(&self) -> f32 {
        self.scale
    }

    /// Draws shapes that only show inside another shape.
    pub fn within(&mut self, shape: &Path, draw: impl FnOnce(&mut Self)) {
        let mut window = Mask::new(self.pixels.width(), self.pixels.height());
        if let Some(window) = &mut window {
            let how = Transform::from_scale(self.scale, self.scale);
            window.fill_path(shape, FillRule::Winding, true, how);
        }
        self.window = window;
        draw(self);
        self.window = None;
    }

    pub fn fill(&mut self, shape: &Path, ink: impl Into<Ink>) {
        self.fill_moved(shape, ink, Transform::identity());
    }

    /// Fills a shape after moving, turning or resizing it.
    pub fn fill_moved(&mut self, shape: &Path, ink: impl Into<Ink>, how: Transform) {
        let how = how.post_scale(self.scale, self.scale);
        let paint = ink.into().paint();
        self.pixels
            .fill_path(shape, &paint, FillRule::Winding, how, self.window.as_ref());
    }

    pub fn line(&mut self, shape: &Path, width: f32, ink: impl Into<Ink>) {
        self.line_moved(shape, width, None, ink, Transform::identity());
    }

    /// Draws the outline of a shape, dashed if `dash` gives a stroke and a gap.
    pub fn line_moved(
        &mut self,
        shape: &Path,
        width: f32,
        dash: Option<[f32; 2]>,
        ink: impl Into<Ink>,
        how: Transform,
    ) {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            dash: dash.and_then(|dash| StrokeDash::new(dash.to_vec(), 0.0)),
            ..Stroke::default()
        };
        let how = how.post_scale(self.scale, self.scale);
        self.pixels.stroke_path(
            shape,
            &ink.into().paint(),
            &stroke,
            how,
            self.window.as_ref(),
        );
    }

    pub fn round(&mut self, area: Area, radius: f32, ink: impl Into<Ink>) {
        self.fill(&rounded(area, [radius; 4]), ink);
    }

    pub fn circle(&mut self, x: f32, y: f32, radius: f32, ink: impl Into<Ink>) {
        if let Some(circle) = PathBuilder::from_circle(x, y, radius) {
            self.fill(&circle, ink);
        }
    }

    /// A line around an area, just inside its edge.
    pub fn outline(&mut self, area: Area, radius: f32, width: f32, ink: impl Into<Ink>) {
        let inside = area.grown(-width / 2.0);
        self.line(&rounded(inside, [radius - width / 2.0; 4]), width, ink);
    }

    /// A soft shadow under a rounded area.
    #[expect(clippy::cast_precision_loss, reason = "pictures are far smaller")]
    pub fn shadow(&mut self, area: Area, radius: f32, soft: f32, color: Color) {
        let scale = self.scale;
        let (middle_x, middle_y) = area.middle();
        let width = self.pixels.width() as usize;
        for (index, pixel) in self.pixels.pixels_mut().iter_mut().enumerate() {
            let x = ((index % width) as f32 + 0.5) / scale - middle_x;
            let y = ((index / width) as f32 + 0.5) / scale - middle_y;
            // How far this pixel is from the edge of the area.
            let across = x.abs() - area.width / 2.0 + radius;
            let down = y.abs() - area.height / 2.0 + radius;
            let outside = across.max(0.0).hypot(down.max(0.0)) - radius;
            let far = ((outside + soft) / (2.0 * soft)).clamp(0.0, 1.0);
            let share = 1.0 - far * far * (3.0 - 2.0 * far);
            blend(pixel, color, share);
        }
    }

    /// Lays `share` of a color over one pixel, if the pixel exists.
    pub fn dot(&mut self, x: i32, y: i32, color: Color, share: f32) {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return;
        };
        let width = self.pixels.width() as usize;
        if x < width
            && let Some(pixel) = self.pixels.pixels_mut().get_mut(y * width + x)
        {
            blend(pixel, color, share);
        }
    }
}

/// A rectangle whose corners have these radii, clockwise from the top left.
pub fn rounded(area: Area, radii: [f32; 4]) -> Path {
    /// How far a curve's handles reach to look like a quarter of a circle.
    const HANDLE: f32 = 1.0 - 0.552_284_8;
    let (left, top, right, bottom) = (area.x, area.y, area.right(), area.bottom());
    let [a, b, c, d] = radii.map(|radius| radius.max(0.0));
    let mut path = PathBuilder::new();
    path.move_to(left + a, top);
    path.line_to(right - b, top);
    path.cubic_to(
        right - b * HANDLE,
        top,
        right,
        top + b * HANDLE,
        right,
        top + b,
    );
    path.line_to(right, bottom - c);
    path.cubic_to(
        right,
        bottom - c * HANDLE,
        right - c * HANDLE,
        bottom,
        right - c,
        bottom,
    );
    path.line_to(left + d, bottom);
    path.cubic_to(
        left + d * HANDLE,
        bottom,
        left,
        bottom - d * HANDLE,
        left,
        bottom - d,
    );
    path.line_to(left, top + a);
    path.cubic_to(
        left,
        top + a * HANDLE,
        left + a * HANDLE,
        top,
        left + a,
        top,
    );
    path.close();
    path.finish().expect("a rectangle is always a valid shape")
}

/// Puts `share` of a color on top of what is already there.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "every value stays between 0 and 255"
)]
fn blend(under: &mut PremultipliedColorU8, color: Color, share: f32) {
    let over = color.alpha * share.clamp(0.0, 1.0);
    if over <= 0.0 {
        return;
    }
    let mix = |new: f32, old: u8| (new * over + f32::from(old) * (1.0 - over)).round() as u8;
    let alpha = mix(255.0, under.alpha());
    let [red, green, blue] = [
        (color.red, under.red()),
        (color.green, under.green()),
        (color.blue, under.blue()),
    ]
    .map(|(new, old)| mix(f32::from(new), old).min(alpha));
    if let Some(mixed) = PremultipliedColorU8::from_rgba(red, green, blue, alpha) {
        *under = mixed;
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "sizes are small and positive"
)]
fn whole(size: f32) -> u32 {
    size.ceil() as u32
}
