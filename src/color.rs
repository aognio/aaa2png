#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const TRANSPARENT: Color = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    pub fn css(s: &str) -> Option<Color> {
        let c = csscolorparser::parse(s).ok()?;
        let [r, g, b, a] = c.to_rgba8();
        Some(Color { r, g, b, a })
    }

    pub fn to_css(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!(
                "rgba({},{},{},{})",
                self.r,
                self.g,
                self.b,
                self.a as f32 / 255.0
            )
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    pub position: f32,
    pub color: Color,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinearGradient {
    pub angle_degrees: f32,
    pub stops: Vec<GradientStop>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadialGradient {
    pub stops: Vec<GradientStop>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Paint {
    Solid(Color),
    LinearGradient(LinearGradient),
    RadialGradient(RadialGradient),
}

impl Paint {
    /// A CSS color usable where gradients cannot apply (e.g. text fill).
    pub fn solid_css(&self) -> String {
        match self {
            Paint::Solid(c) => c.to_css(),
            Paint::LinearGradient(g) => g
                .stops
                .first()
                .map(|s| s.color.to_css())
                .unwrap_or_else(|| Color::TRANSPARENT.to_css()),
            Paint::RadialGradient(g) => g
                .stops
                .first()
                .map(|s| s.color.to_css())
                .unwrap_or_else(|| Color::TRANSPARENT.to_css()),
        }
    }

    pub fn is_solid(&self) -> bool {
        matches!(self, Paint::Solid(_))
    }
}
