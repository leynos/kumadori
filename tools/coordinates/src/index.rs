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

    fn ascii(&mut self, count: usize) {
        self.byte += count;
        self.scalar += count;
        self.units += count;
    }
}

pub(super) struct Index<'a> {
    text: &'a str,
    points: Vec<Point>,
    layout: Layout,
}

/// Count ASCII bytes up to the first high bit, leaving short tails for scalar decoding.
fn ascii_prefix(bytes: &[u8], layout: Layout) -> usize {
    let Some(block) = bytes.first_chunk::<16>() else {
        return 0;
    };
    match layout {
        Layout::Ascii if block.is_ascii() => 16,
        Layout::Vector => u8x16::from(*block).move_mask().trailing_zeros().min(16) as usize,
        _ => 0,
    }
}

impl<'a> Index<'a> {
    /// Dense records every boundary. Sparse variants skip up to 63 scalars.
    pub(super) fn build(text: &'a str, layout: Layout) -> Self {
        let mut points = vec![Point::default()];
        let mut cursor = Point::default();
        while cursor.byte < text.len() {
            let rest = &text[cursor.byte..];
            let skip = ascii_prefix(rest.as_bytes(), layout).min(64 - cursor.scalar % 64);
            if skip > 0 {
                cursor.ascii(skip);
            } else if let Some(ch) = rest.chars().next() {
                cursor.advance(ch);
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

    /// Only the provenance tests need access to the underlying text.
    #[cfg(test)]
    pub(super) fn slice(&self, range: std::ops::Range<usize>) -> Option<&str> {
        self.text.get(range)
    }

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
            let skip = ascii_prefix(rest.as_bytes(), self.layout).min(remaining);
            if skip > 0 {
                p.ascii(skip);
            } else {
                p.advance(rest.chars().next()?);
            }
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
