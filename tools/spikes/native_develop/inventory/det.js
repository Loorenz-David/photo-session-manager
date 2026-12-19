ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics');
function run(argv) {
  const out = argv[0], p = argv[1], tag = argv[2], mode = argv[3] || 'gpu';
  const opts = mode === 'cpu' ? $.NSDictionary.dictionaryWithObjectForKey($.NSNumber.numberWithBool(true), $.kCIContextUseSoftwareRenderer) : $();
  const ctx = $.CIContext.contextWithOptions(opts);
  const cs = $.CGColorSpaceCreateWithName($.kCGColorSpaceSRGB);
  const lin = $.CGColorSpaceCreateWithName($.kCGColorSpaceExtendedLinearSRGB);
  const make = (scale) => { const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p));
    f.setDecoderVersion('8'); f.setExposure(0.31); f.setNeutralTemperature(4500); f.setNeutralTint(-2);
    f.setSharpnessAmount(0.6); f.setLuminanceNoiseReductionAmount(0.3); f.setColorNoiseReductionAmount(0.5);
    if (scale) f.setScaleFactor(scale); return f.outputImage; };
  const res = [];
  for (let i = 0; i < 2; i++) {
    const full = make(0);
    res.push('full' + i + ' ' + ctx.writeTIFFRepresentationOfImageToURLFormatColorSpaceOptionsError(full, $.NSURL.fileURLWithPath(out + '/' + tag + '-full' + i + '.tif'), $.kCIFormatRGBA16, cs, $(), $()));
    const prev = make(2560 / 9504);
    res.push('prev' + i + ' ' + ctx.writePNGRepresentationOfImageToURLFormatColorSpaceOptionsError(prev, $.NSURL.fileURLWithPath(out + '/' + tag + '-prev' + i + '.png'), $.kCIFormatRGBA8, cs, $(), $()));
    res.push('jpg' + i + ' ' + ctx.writeJPEGRepresentationOfImageToURLColorSpaceOptionsError(prev, $.NSURL.fileURLWithPath(out + '/' + tag + '-prev' + i + '.jpg'), cs, $(), $()));
  }
  return res.join(' ');
}
