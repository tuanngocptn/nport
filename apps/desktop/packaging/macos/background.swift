// Draws the DMG window's background: the app on the left, Applications on the right, an arrow
// between them. Run by scripts/desktop-package.mjs at package time, so no image is committed.
//
//   swift background.swift <out-dir>     writes background.png (640×400) and background@2x.png
//
// **The icon row is a mid-tone on purpose.** With a background picture set, Finder draws each icon's
// label in black, even in dark mode (checked on macOS 27, dark appearance). The band the labels sit on
// is a grey-green near 18% luminance, where black clears 4.5:1; the dark top carries the white title.
//
// Positions must match `icon_locations` in dmg-settings.py: icon centres at x 160 and 480, y 200.

import AppKit

let width: CGFloat = 640
let height: CGFloat = 400

func color(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(
        srgbRed: CGFloat((hex >> 16) & 0xff) / 255,
        green: CGFloat((hex >> 8) & 0xff) / 255,
        blue: CGFloat(hex & 0xff) / 255,
        alpha: alpha)
}

func draw(scale: CGFloat, to path: String) {
    let px = Int(width * scale), py = Int(height * scale)
    let space = CGColorSpace(name: CGColorSpace.sRGB)!
    let ctx = CGContext(
        data: nil, width: px, height: py, bitsPerComponent: 8, bytesPerRow: 0, space: space,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.scaleBy(x: scale, y: scale)
    // CoreGraphics' origin is bottom-left; Finder's is top-left. Flip once so y reads as Finder's.
    ctx.translateBy(x: 0, y: height)
    ctx.scaleBy(x: 1, y: -1)

    // The page: NPort's near-black at the top, easing into the mid-tone band (#6b7a70, L ≈ 0.18).
    let page = CGGradient(
        colorsSpace: space,
        colors: [color(0x14181a), color(0x4a5750), color(0x6b7a70), color(0x6b7a70), color(0x5e6c63)] as CFArray,
        locations: [0, 0.32, 0.5, 0.82, 1])!
    ctx.drawLinearGradient(page, start: .zero, end: CGPoint(x: 0, y: height), options: [])

    // A soft green glow behind the arrow, the brand accent (#30d158) at low strength.
    let glow = CGGradient(
        colorsSpace: space, colors: [color(0x30d158, 0.28), color(0x30d158, 0)] as CFArray,
        locations: [0, 1])!
    ctx.drawRadialGradient(
        glow, startCenter: CGPoint(x: 320, y: 196), startRadius: 0,
        endCenter: CGPoint(x: 320, y: 196), endRadius: 150, options: [])

    // The arrow: a rounded shaft and head, white with a faint shadow so it holds on the mid-tone.
    ctx.setShadow(offset: CGSize(width: 0, height: -1), blur: 4, color: color(0x000000, 0.35))
    ctx.setFillColor(color(0xffffff, 0.92))
    let shaft = CGPath(
        roundedRect: CGRect(x: 250, y: 190, width: 112, height: 12), cornerWidth: 6, cornerHeight: 6,
        transform: nil)
    ctx.addPath(shaft)
    ctx.fillPath()
    ctx.move(to: CGPoint(x: 396, y: 196))
    ctx.addLine(to: CGPoint(x: 354, y: 170))
    ctx.addLine(to: CGPoint(x: 354, y: 222))
    ctx.closePath()
    ctx.fillPath()
    ctx.setShadow(offset: .zero, blur: 0, color: nil)

    // The one instruction, in the dark top area where white text reads.
    let text = NSAttributedString(
        string: "Drag NPort into Applications",
        attributes: [
            .font: NSFont.systemFont(ofSize: 17, weight: .semibold),
            .foregroundColor: NSColor(white: 1, alpha: 0.94),
        ])
    let graphics = NSGraphicsContext(cgContext: ctx, flipped: true)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = graphics
    let size = text.size()
    text.draw(at: CGPoint(x: (width - size.width) / 2, y: 52))
    let small = NSAttributedString(
        string: "nport.link",
        attributes: [
            .font: NSFont.systemFont(ofSize: 11, weight: .medium),
            .foregroundColor: NSColor(white: 1, alpha: 0.55),
        ])
    small.draw(at: CGPoint(x: (width - small.size().width) / 2, y: 80))
    NSGraphicsContext.restoreGraphicsState()

    let image = ctx.makeImage()!
    let rep = NSBitmapImageRep(cgImage: image)
    rep.size = NSSize(width: width, height: height)  // 72 dpi at 1×, 144 at 2×: Finder reads this
    try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "."
draw(scale: 1, to: "\(out)/background.png")
draw(scale: 2, to: "\(out)/background@2x.png")
