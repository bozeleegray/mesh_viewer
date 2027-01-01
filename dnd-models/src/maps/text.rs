//! Labels with a white halo, and word wrapping, as in `dnd-maps/src/maplib/text.py`.
use super::palette::{Color, HALO, INK};
use super::pdf::{Canvas, Font, Paint};

/// Which part of the line lies at the given point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// How a label looks. `Label::new` gives the usual one.
#[derive(Clone, Copy)]
pub struct Label<'a> {
    pub font: &'a Font,
    pub size: f64,
    pub color: Color,
    pub align: Align,
    /// How far the halo reaches beyond the letters, in points; 0 for none.
    pub halo: f64,
    /// Turned counterclockwise about the given point, in degrees.
    pub angle: f64,
}

impl<'a> Label<'a> {
    pub fn new(font: &'a Font, size: f64) -> Self {
        Label { font, size, color: INK, align: Align::Left, halo: 1.5, angle: 0.0 }
    }

    /// One line of text at a point of the page. Returns its width.
    pub fn draw(&self, cv: &mut Canvas<'a>, [x, y]: [f64; 2], text: &str) -> f64 {
        let w = self.font.width(text, self.size);
        let dx = match self.align {
            Align::Left => 0.0,
            Align::Center => -0.5 * w,
            Align::Right => -w,
        };
        cv.scope(|cv| {
            cv.translate(x, y);
            if self.angle != 0.0 {
                cv.rotate(self.angle);
            }
            if self.halo > 0.0 {
                cv.stroke_color(HALO);
                cv.line_width(2.0 * self.halo);
                cv.round_joins(true);
                cv.text(self.font, self.size, dx, 0.0, text, Paint::Stroke);
            }
            cv.fill_color(self.color);
            cv.text(self.font, self.size, dx, 0.0, text, Paint::Fill);
        });
        w
    }
}

/// Lines of at most `width` points, each as full as it can be; a longer word has a line of its own. Line breaks in the text stay.
pub fn wrap(text: &str, width: f64, font: &Font, size: f64) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if line.is_empty() {
                line = word.to_string();
                continue;
            }
            let longer = format!("{line} {word}");
            if font.width(&longer, size) <= width {
                line = longer;
            } else {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            }
        }
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> Font {
        Font::new("DejaVuSans", include_bytes!("../../../dnd-minis/stl-export/fonts/DejaVuSans.ttf")).unwrap()
    }

    #[test]
    fn wrapped_lines() {
        let f = font();
        let w = f.width("mill and", 10.0);
        assert_eq!(wrap("The mill  and the well\n\nextraordinarily wet", w, &f, 10.0), ["The mill", "and the", "well", "", "extraordinarily", "wet"]);
        assert_eq!(wrap("", w, &f, 10.0), [""]);
    }

    /// The halo lies under the letters, and both start half the width before the point.
    #[test]
    fn centered_label() {
        let f = font();
        let mut cv = Canvas::new();
        let w = Label { align: Align::Center, angle: 90.0, ..Label::new(&f, 12.0) }.draw(&mut cv, [100.0, 50.0], "20 ft");
        assert_eq!(w, f.width("20 ft", 12.0));
        let s = cv.commands();
        let text: Vec<_> = s.iter().filter(|c| ["Tr", "Td", "rg", "RG"].contains(&c.0.as_str())).collect();
        assert_eq!(text.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["RG", "Tr", "Td", "rg", "Tr", "Td"]);
        assert_eq!((text[1].1[0], text[4].1[0]), (1.0, 0.0));
        assert!((text[2].1[0] + 0.5 * w).abs() < 1e-3 && text[2].1 == text[5].1);
    }
}
