#!/bin/sh
# Renders packaging/macos/icon.svg into packaging/macos/Vitrine.icns (NSImage reads SVG on macOS).
set -eu
cd "$(dirname "$0")/.."
SET=$(mktemp -d)/Vitrine.iconset
mkdir -p "$SET"
swift - packaging/macos/icon.svg "$SET" <<'SWIFT'
import AppKit
let args = CommandLine.arguments
guard let image = NSImage(contentsOfFile: args[1]) else { fatalError("cannot read \(args[1])") }
for size in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let px = size * scale
        let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
        image.draw(in: NSRect(x: 0, y: 0, width: px, height: px))
        NSGraphicsContext.restoreGraphicsState()
        let name = scale == 1 ? "icon_\(size)x\(size).png" : "icon_\(size)x\(size)@2x.png"
        try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[2]).appendingPathComponent(name))
    }
}
SWIFT
iconutil -c icns "$SET" -o packaging/macos/Vitrine.icns
cp "$SET/icon_512x512@2x.png" packaging/macos/icon-1024.png
echo "Wrote packaging/macos/Vitrine.icns"
