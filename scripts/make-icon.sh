#!/bin/sh
# Renders packaging/macos/icon.svg into packaging/macos/Vitrine.icns.
# Uses WebKit (WKWebView) so SVG filters such as feGaussianBlur are preserved (CoreSVG/NSImage skips them).
set -eu
cd "$(dirname "$0")/.."
SET=$(mktemp -d)/Vitrine.iconset
mkdir -p "$SET"
swift - packaging/macos/icon.svg "$SET" <<'SWIFT'
import AppKit
import WebKit

let args = CommandLine.arguments
let svgPath = args[1]
let outDir = URL(fileURLWithPath: args[2])
let svg = try! String(contentsOfFile: svgPath, encoding: .utf8)
let html = """
<!doctype html><html><head><style>
html,body{margin:0;padding:0;background:transparent;width:1024px;height:1024px;overflow:hidden}
svg{display:block;width:1024px;height:1024px}
</style></head><body>\(svg)</body></html>
"""

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)

final class Renderer: NSObject, WKNavigationDelegate {
    let outDir: URL
    init(outDir: URL) { self.outDir = outDir }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        let cfg = WKSnapshotConfiguration()
        cfg.rect = CGRect(x: 0, y: 0, width: 1024, height: 1024)
        cfg.snapshotWidth = 1024
        webView.takeSnapshot(with: cfg) { image, err in
            guard let image = image else {
                fputs("snapshot failed: \(String(describing: err))\n", stderr)
                exit(1)
            }
            for size in [16, 32, 128, 256, 512] {
                for scale in [1, 2] {
                    let px = size * scale
                    let rep = NSBitmapImageRep(
                        bitmapDataPlanes: nil,
                        pixelsWide: px,
                        pixelsHigh: px,
                        bitsPerSample: 8,
                        samplesPerPixel: 4,
                        hasAlpha: true,
                        isPlanar: false,
                        colorSpaceName: .deviceRGB,
                        bytesPerRow: 0,
                        bitsPerPixel: 0
                    )!
                    NSGraphicsContext.saveGraphicsState()
                    let ctx = NSGraphicsContext(bitmapImageRep: rep)!
                    ctx.imageInterpolation = .high
                    NSGraphicsContext.current = ctx
                    image.draw(
                        in: NSRect(x: 0, y: 0, width: px, height: px),
                        from: .zero,
                        operation: .copy,
                        fraction: 1.0
                    )
                    NSGraphicsContext.restoreGraphicsState()
                    let name = scale == 1 ? "icon_\(size)x\(size).png" : "icon_\(size)x\(size)@2x.png"
                    try! rep.representation(using: .png, properties: [:])!
                        .write(to: self.outDir.appendingPathComponent(name))
                }
            }
            exit(0)
        }
    }
}

let webView = WKWebView(frame: CGRect(x: 0, y: 0, width: 1024, height: 1024))
webView.setValue(false, forKey: "drawsBackground")
let renderer = Renderer(outDir: outDir)
webView.navigationDelegate = renderer
webView.loadHTMLString(html, baseURL: nil)
RunLoop.main.run(until: Date(timeIntervalSinceNow: 15))
fputs("timed out rendering icon.svg\n", stderr)
exit(1)
SWIFT
iconutil -c icns "$SET" -o packaging/macos/Vitrine.icns
cp "$SET/icon_512x512@2x.png" packaging/macos/icon-1024.png
echo "Wrote packaging/macos/Vitrine.icns"
