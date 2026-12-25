use crate::{Error, Frame, PixelFormat, Rect, Result};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Layout {
    pub(crate) id: u32,
    pub(crate) bounds: Rect,
    pub(crate) format: PixelFormat,
    pub(crate) pad: usize,
}

impl Layout {
    fn stride(self, width: u32) -> usize {
        (width as usize * self.format.bytes_per_pixel()).div_ceil(self.pad) * self.pad
    }
}

// A new token for each backing pixmap or framebuffer. Allocate lazily so
// immediate presenters never allocate a token. A staged update keeps it
// alive across connection teardown, recycled XIDs and window resizes.
pub(crate) type Target = std::sync::OnceLock<std::sync::Arc<()>>;

/// Private pixel updates for one window or framebuffer. Drop to cancel,
/// or pass to the presenter's `publish` method. An update owns the converted
/// pixels, so callers can change the source between calls. Fragmented damage
/// may require a full surface of private storage plus rectangle metadata.
#[derive(Default)]
pub struct Pending {
    target: Option<std::sync::Arc<()>>,
    layout: Option<Layout>,
    blocks: Vec<(Rect, Vec<u8>)>,
    pixels: Vec<u8>,
}

impl Pending {
    pub(crate) fn check_target(&self, target: &Target) -> Result<()> {
        if let Some(old) = &self.target {
            if !target.get().is_some_and(|id| std::sync::Arc::ptr_eq(old, id)) {
                return Err(Error::InvalidArgument("staging target changed".into()));
            }
        }
        Ok(())
    }

    pub(crate) fn bind(&mut self, target: &Target) -> Result<()> {
        if self.target.is_none() {
            self.target = Some(target.get_or_init(Default::default).clone());
        }
        self.check_target(target)
    }

    pub(crate) fn validate(&self, layout: Layout) -> Result<()> {
        if self.layout.is_some_and(|old| old != layout) {
            return Err(Error::InvalidArgument("staging target changed".into()));
        }
        Ok(())
    }

    pub(crate) fn stage(&mut self, layout: Layout, frame: &Frame<'_>, rect: Rect) -> Result<()> {
        self.stage_bands(layout, frame, rect, u32::MAX, || Ok(()))
    }

    pub(crate) fn stage_bands(&mut self, layout: Layout, frame: &Frame<'_>, rect: Rect, rows: u32, mut poll: impl FnMut() -> Result<()>) -> Result<()> {
        if rows == 0 {
            return Err(Error::InvalidArgument("zero row budget".into()));
        }
        self.validate(layout)?;
        let area = rect.intersect(&layout.bounds).intersect(&frame.bounds());
        if area.is_empty() {
            return Ok(());
        }
        // A callback may interrupt an in-place conversion. Discard the
        // entire update on error so a later publish cannot leak a prefix.
        let result = self.insert(layout, frame, area, rows, &mut poll);
        if result.is_err() {
            *self = Self::default();
        }
        result
    }

    fn insert(&mut self, layout: Layout, frame: &Frame<'_>, area: Rect, rows: u32, mut poll: impl FnMut() -> Result<()>) -> Result<()> {
        self.layout = Some(layout);
        // A whole-surface repaint supersedes every pending pixel.
        // Release the fragmented list before allocating the replacement.
        if area == layout.bounds && self.blocks.len() > 1 {
            self.blocks = Vec::new();
        }
        // After enough splits, switch once per transaction. Keep exact damage
        // so gaps that were never staged still belong to the caller.
        if !self.pixels.is_empty() || self.blocks.len() >= 64 {
            let stride = layout.stride(layout.bounds.width);
            let len = stride
                .checked_mul(layout.bounds.height as usize)
                .filter(|n| *n <= isize::MAX as usize)
                .ok_or_else(|| Error::InvalidArgument("frame too large".into()))?;
            if self.pixels.is_empty() {
                // Preserve staged bytes even if the source frame has changed.
                self.pixels = allocate(len, stride, rows, &mut poll)?;
                for (r, data) in &mut self.blocks {
                    let base = r.y as usize * stride + r.x as usize * layout.format.bytes_per_pixel();
                    let width = r.width as usize * layout.format.bytes_per_pixel();
                    let pairs = data.chunks_exact(layout.stride(r.width)).zip(self.pixels[base..].chunks_mut(stride));
                    for (i, (src, dst)) in pairs.enumerate() {
                        if i > 0 && i % rows as usize == 0 {
                            poll()?;
                        }
                        dst[..width].copy_from_slice(&src[..width]);
                    }
                    *data = Vec::new();
                }
            }
            let offset = area.y as usize * stride + area.x as usize * layout.format.bytes_per_pixel();
            convert(layout, frame, area, stride, &mut self.pixels[offset..], rows, &mut poll)?;
            if !self.blocks.iter().any(|(r, _)| area.intersect(r) == area) {
                self.blocks.retain(|(r, _)| area.intersect(r) != *r);
                self.blocks.push((area, Vec::new()));
            }

            return Ok(());
        }
        // Keep the stored rectangles disjoint. A subsequent write only allocates
        // the parts which have never been touched in this transaction.
        let mut remaining = Vec::new();
        let mut piece = area;
        loop {
            if let Some((owner, data)) = self.blocks.iter_mut().find(|(r, _)| !piece.intersect(r).is_empty()) {
                let hit = piece.intersect(owner);
                let stride = layout.stride(owner.width);
                let offset = (hit.y - owner.y) as usize * stride + (hit.x - owner.x) as usize * layout.format.bytes_per_pixel();
                convert(layout, frame, hit, stride, &mut data[offset..], rows, &mut poll)?;

                // All coordinates have been clipped to the drawable.
                let left = (hit.x - piece.x) as u32;
                let top = (hit.y - piece.y) as u32;
                let right = piece.width - left - hit.width;
                let bottom = piece.height - top - hit.height;
                if top > 0 {
                    remaining.push(Rect::new(piece.x, piece.y, piece.width, top));
                }
                if bottom > 0 {
                    remaining.push(Rect::new(piece.x, hit.y + hit.height as i32, piece.width, bottom));
                }
                if left > 0 {
                    remaining.push(Rect::new(piece.x, hit.y, left, hit.height));
                }
                if right > 0 {
                    remaining.push(Rect::new(hit.x + hit.width as i32, hit.y, right, hit.height));
                }
            } else {
                let stride = layout.stride(piece.width);
                let len = stride
                    .checked_mul(piece.height as usize)
                    .filter(|n| *n <= isize::MAX as usize)
                    .ok_or_else(|| Error::InvalidArgument("update too large".into()))?;
                let mut pixels = allocate(len, stride, rows, &mut poll)?;
                convert(layout, frame, piece, stride, &mut pixels, rows, &mut poll)?;
                self.blocks.push((piece, pixels));
            }
            let Some(next) = remaining.pop() else { break };
            piece = next;
        }

        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn updates(&self, layout: Layout) -> impl Iterator<Item = (Rect, &[u8], usize)> {
        self.groups(layout, 1)
    }

    // Only combine adjacent, equally wide rows in the same allocation.
    // Never manufacture a pixel for a gap.
    pub(crate) fn groups(&self, layout: Layout, batch: usize) -> impl Iterator<Item = (Rect, &[u8], usize)> {
        let mut blocks = self.blocks.iter().peekable();
        std::iter::from_fn(move || {
            let (first, data) = blocks.next()?;
            if self.pixels.is_empty() {
                return Some((*first, data.as_slice(), layout.stride(first.width)));
            }
            let mut rect = *first;
            for _ in 1..batch {
                let Some((r, _)) = blocks.peek() else { break };
                if r.x != rect.x || r.width != rect.width || r.y != rect.y + rect.height as i32 {
                    break;
                }
                rect.height += r.height;
                blocks.next();
            }
            let stride = layout.stride(layout.bounds.width);
            let off = rect.y as usize * stride + rect.x as usize * layout.format.bytes_per_pixel();
            Some((rect, &self.pixels[off..], stride))
        })
    }
}

// Zeroing a large private allocation is itself a poll gap. Reserve once,
// then grow its initialized prefix by a bounded amount without reallocating.
fn allocate(len: usize, stride: usize, rows: u32, poll: &mut impl FnMut() -> Result<()>) -> Result<Vec<u8>> {
    let mut bytes = Vec::with_capacity(len);
    let step = stride.saturating_mul(rows as usize);
    while len - bytes.len() > step {
        bytes.resize(bytes.len() + step, 0);
        poll()?;
    }
    bytes.resize(len, 0);
    if len > step {
        poll()?;
    }
    Ok(bytes)
}

fn convert(layout: Layout, frame: &Frame<'_>, mut area: Rect, stride: usize, bytes: &mut [u8], rows: u32, poll: &mut impl FnMut() -> Result<()>) -> Result<()> {
    let mut offset = 0;
    while area.height > rows {
        let part = Rect { height: rows, ..area };
        layout.format.convert_into(frame, part, stride, &mut bytes[offset..]);
        area.y += rows as i32;
        area.height -= rows;
        offset += rows as usize * stride;
        poll()?;
    }
    layout.format.convert_into(frame, area, stride, &mut bytes[offset..]);
    Ok(())
}

#[cfg(test)]
#[path = "pending/tests/staging.rs"]
mod tests;
