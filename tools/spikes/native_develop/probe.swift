import CoreImage
import Foundation
import ImageIO
import UniformTypeIdentifiers
let args = CommandLine.arguments
let outDir = URL(fileURLWithPath: args[1])
let ctx = CIContext(options: [.workingColorSpace: CGColorSpace(name: CGColorSpace.extendedLinearSRGB)!, .cacheIntermediates: false])
for path in args.dropFirst(2) {
  let url = URL(fileURLWithPath: path)
  let t0 = Date()
  guard let f = CIRAWFilter(imageURL: url) else { print("\(url.lastPathComponent): CIRAWFilter refused"); continue }
  print("\(url.lastPathComponent): native \(Int(f.nativeSize.width))x\(Int(f.nativeSize.height)) lensSupported=\(f.isLensCorrectionSupported) lensOn=\(f.isLensCorrectionEnabled) decoder=\(f.decoderVersion.rawValue) neutralT=\(Int(f.neutralTemperature)) tint=\(String(format:"%.1f", f.neutralTint)) baselineEV=\(String(format:"%.2f", f.baselineExposure))")
  // full-resolution render (timed)
  guard let full = f.outputImage else { print("  no output"); continue }
  let t1 = Date()
  let w = Int(full.extent.width), h = Int(full.extent.height)
  let buf = UnsafeMutableRawPointer.allocate(byteCount: w*h*8, alignment: 64)
  ctx.render(full, toBitmap: buf, rowBytes: w*8, bounds: full.extent, format: .RGBA16, colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!)
  let t2 = Date()
  buf.deallocate()
  print(String(format: "  full %dx%d render %.2fs (open %.2fs)", w, h, t2.timeIntervalSince(t1), t1.timeIntervalSince(t0)))
  // 2560 preview via scaleFactor (draft path)
  f.scaleFactor = Float(2560.0 / max(f.nativeSize.width, f.nativeSize.height))
  let t3 = Date()
  if let p = f.outputImage, let pc = ctx.createCGImage(p, from: p.extent, format: .RGBA8, colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!) {
    let t4 = Date()
    let dest = outDir.appendingPathComponent(url.deletingPathExtension().lastPathComponent + "-native.jpg")
    let d = CGImageDestinationCreateWithURL(dest as CFURL, UTType.jpeg.identifier as CFString, 1, nil)!
    CGImageDestinationAddImage(d, pc, [kCGImageDestinationLossyCompressionQuality: 0.9] as CFDictionary)
    CGImageDestinationFinalize(d)
    print(String(format: "  preview %dx%d render %.3fs", pc.width, pc.height, t4.timeIntervalSince(t3)))
  }
}
