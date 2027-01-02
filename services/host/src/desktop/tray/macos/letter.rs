//! The letter of the outbound mode on the corner of the fork's icon.

use objc2::rc::Retained;
use objc2::AllocAnyThread;
use objc2_app_kit::{
    NSBezierPath, NSBitmapImageRep, NSColor, NSCompositingOperation, NSDeviceRGBColorSpace, NSFont,
    NSFontWeightMedium, NSGraphicsContext,
};
use objc2_foundation::{NSAffineTransform, NSPoint, NSRect, NSSize, NSString};

const WIDTH: f64 = 25.0;
const BOX: f64 = 8.0;
const RADIUS: f64 = 2.0;
const GAP: f64 = 1.0;
const FONT_SIZE: f64 = 6.2;

/// A wider `icon`. The letter is cut out of its box, as a template has one color.
pub(super) fn add(icon: &NSBitmapImageRep, letter: char) -> Option<Retained<NSBitmapImageRep>> {
    let height = icon.size().height;
    let scale = icon.pixelsHigh() as f64 / height;
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            (WIDTH * scale) as isize,
            icon.pixelsHigh(),
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }?;
    rep.setSize(NSSize::new(WIDTH, height));
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    icon.drawInRect(NSRect::new(NSPoint::ZERO, icon.size()));
    NSColor::blackColor().set();
    context.setCompositingOperation(NSCompositingOperation::DestinationOut);
    square(GAP).fill();
    context.setCompositingOperation(NSCompositingOperation::SourceOver);
    square(0.0).fill();
    context.setCompositingOperation(NSCompositingOperation::DestinationOut);
    outline(letter).fill();
    NSGraphicsContext::restoreGraphicsState_class();
    Some(rep)
}

fn square(margin: f64) -> Retained<NSBezierPath> {
    let side = BOX + 2.0 * margin;
    let area = NSRect::new(
        NSPoint::new(WIDTH - BOX - margin, -margin),
        NSSize::new(side, side),
    );
    let radius = RADIUS + margin;
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, radius, radius)
}

/// By its outline, since a line of text has uneven space around the letter.
fn outline(letter: char) -> Retained<NSBezierPath> {
    let font = NSFont::systemFontOfSize_weight(FONT_SIZE, unsafe { NSFontWeightMedium });
    let glyph = font.glyphWithName(&NSString::from_str(&letter.to_string())) as u16;
    let path = NSBezierPath::bezierPath();
    path.moveToPoint(NSPoint::ZERO);
    path.appendBezierPathWithCGGlyph_inFont(glyph, &font);
    let ink = font.boundingRectForCGGlyph(glyph);
    let middle = BOX / 2.0;
    let to_middle = NSAffineTransform::transform();
    to_middle.translateXBy_yBy(
        WIDTH - middle - ink.origin.x - ink.size.width / 2.0,
        middle - ink.origin.y - ink.size.height / 2.0,
    );
    path.transformUsingAffineTransform(&to_middle);
    path
}
