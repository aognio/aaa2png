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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_css_opaque_is_normalized_hex() {
        let c = Color {
            r: 0x66,
            g: 0x33,
            b: 0x99,
            a: 0xff,
        };
        assert_eq!(c.to_css(), "#663399");
    }

    #[test]
    fn to_css_with_alpha_is_rgba() {
        let c = Color {
            r: 0xff,
            g: 0,
            b: 0,
            a: 0,
        };
        assert_eq!(c.to_css(), "rgba(255,0,0,0)");
    }

    #[test]
    fn transparent_const_is_all_zero() {
        assert_eq!(
            Color::TRANSPARENT,
            Color {
                r: 0,
                g: 0,
                b: 0,
                a: 0
            }
        );
        assert_eq!(Color::TRANSPARENT.to_css(), "rgba(0,0,0,0)");
    }

    #[test]
    fn short_hex_and_named_parse() {
        assert_eq!(
            Color::css("#f00"),
            Some(Color {
                r: 0xff,
                g: 0,
                b: 0,
                a: 0xff
            })
        );
        assert_eq!(
            Color::css("white"),
            Some(Color {
                r: 0xff,
                g: 0xff,
                b: 0xff,
                a: 0xff
            })
        );
    }

    #[test]
    fn invalid_css_returns_none() {
        assert_eq!(Color::css("notacolor"), None);
        assert_eq!(Color::css(""), None);
        assert_eq!(Color::css("#ggg"), None);
    }

    #[test]
    fn solid_css_round_trips() {
        let c = Color {
            r: 10,
            g: 20,
            b: 30,
            a: 40,
        };
        assert_eq!(Paint::Solid(c).solid_css(), c.to_css());
        assert!(Paint::Solid(c).is_solid());
        assert!(
            !Paint::LinearGradient(LinearGradient {
                angle_degrees: 0.0,
                stops: vec![GradientStop {
                    position: 0.0,
                    color: c,
                }],
            })
            .is_solid()
        );
    }
}
