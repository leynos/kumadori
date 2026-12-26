//! Convert offsets within one immutable source, independently of provenance.
use wide::u8x16;

#[derive(Clone, Copy, Debug)]
pub(super) enum Layout {
    Dense,
    Sparse,
    Ascii,
    Vector,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Point {
    pub byte: usize,
    pub scalar: usize,
    pub units: usize,
}

impl Point {
    fn advance(&mut self, ch: char) {
        self.byte += ch.len_utf8();
        self.scalar += 1;
        self.units += ch.len_utf16();
    }

    /// Advance only complete blocks within the remaining offset budget.
    fn step(&mut self, rest: &str, layout: Layout, budget: Offset) -> Option<()> {
        if let Some(delta) =
            classify(rest, layout).filter(|d| budget.position(*d) <= budget.value())
        {
            self.byte += delta.byte;
            self.scalar += delta.scalar;
            self.units += delta.units;
        } else {
            self.advance(rest.chars().next()?);
        }
        Some(())
    }
}

pub(super) struct Index<'a> {
    text: &'a str,
    points: Vec<Point>,
    layout: Layout,
}

/// Count starts and supplementary scalars in a validated, boundary-aligned prefix.
fn classify(text: &str, layout: Layout) -> Option<Point> {
    let bytes = text.as_bytes().first_chunk::<16>()?;
    match layout {
        Layout::Ascii if bytes.is_ascii() => Some(Point {
            byte: 16,
            scalar: 16,
            units: 16,
        }),
        Layout::Vector => Some(vector_counts(text, u8x16::from(*bytes))),
        _ => None,
    }
}

/// Mask off an incomplete final scalar so the next block starts at its lead.
fn vector_counts(text: &str, lanes: u8x16) -> Point {
    let byte = text.floor_char_boundary(16);
    let active = (1_i32 << byte) - 1;
    let continuation = (lanes & u8x16::splat(0xc0))
        .cmp_eq(u8x16::splat(0x80))
        .move_mask();
    let supplementary = (lanes & u8x16::splat(0xf8))
        .cmp_eq(u8x16::splat(0xf0))
        .move_mask();
    let scalar = byte - (continuation & active).count_ones() as usize;
    let units = scalar + (supplementary & active).count_ones() as usize;
    Point {
        byte,
        scalar,
        units,
    }
}

impl<'a> Index<'a> {
    /// Dense records every boundary. Sparse variants skip up to 63 scalars.
    pub(super) fn build(text: &'a str, layout: Layout) -> Self {
        let mut points = vec![Point::default()];
        let mut cursor = Point::default();
        while cursor.byte < text.len() {
            let rest = &text[cursor.byte..];
            let budget = Offset::Scalar(64 - cursor.scalar % 64);
            if cursor.step(rest, layout, budget).is_none() {
                break;
            }
            if matches!(layout, Layout::Dense) || cursor.scalar.is_multiple_of(64) {
                points.push(cursor);
            }
        }
        Self {
            text,
            points,
            layout,
        }
    }

    /// Check copied regions against the original text.
    pub(super) fn text(&self) -> &str { self.text }

    /// For example, an empty source has length zero.
    pub(super) fn len(&self) -> usize { self.text.len() }

    /// Retained checkpoint storage, excluding the borrowed source.
    pub(super) fn storage(&self) -> usize { self.points.capacity() * size_of::<Point>() }

    /// A continuation byte has no scalar coordinate.
    pub(super) fn at_byte(&self, byte: usize) -> Option<Point> {
        if !self.text.is_char_boundary(byte) {
            return None;
        }
        self.at_offset(Offset::Byte(byte))
    }

    /// Return the last checkpoint at or before a non-negative offset.
    fn previous(&self, before: impl Fn(&Point) -> bool) -> Point {
        self.points[self.points.partition_point(before) - 1]
    }

    /// A scalar or UTF-16 offset between surrogates must never be rounded.
    pub(super) fn at_offset(&self, offset: Offset) -> Option<Point> {
        let target = offset.value();
        let mut p = self.previous(|p| offset.position(*p) <= target);
        while let Some(remaining) = target.checked_sub(offset.position(p)) {
            if remaining == 0 {
                return Some(p);
            }
            let rest = &self.text[p.byte..];
            p.step(rest, self.layout, offset.with_value(remaining))?;
        }
        None
    }
}

#[derive(Clone, Copy)]
pub(super) enum Offset {
    Byte(usize),
    Scalar(usize),
    Units(usize),
}

impl Offset {
    fn with_value(self, n: usize) -> Self {
        match self {
            Self::Byte(_) => Self::Byte(n),
            Self::Scalar(_) => Self::Scalar(n),
            Self::Units(_) => Self::Units(n),
        }
    }

    fn value(self) -> usize {
        match self {
            Self::Byte(n) | Self::Scalar(n) | Self::Units(n) => n,
        }
    }

    fn position(self, p: Point) -> usize {
        match self {
            Self::Byte(_) => p.byte,
            Self::Scalar(_) => p.scalar,
            Self::Units(_) => p.units,
        }
    }
}

#[cfg(test)]
mod tests {
    //! Check the mask directly so falling back for every mixed block fails.
    use super::*;
    #[test]
    fn mixed_vector_excludes_split_scalar() {
        let text = "😀界é😀a😀";
        assert_eq!(
            classify(text, Layout::Vector),
            Some(Point {
                byte: 14,
                scalar: 5,
                units: 7
            }),
            "count complete leads and supplementary scalars"
        );
    }
}
