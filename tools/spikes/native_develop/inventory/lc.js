ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics');
function run(argv) {
  const out = argv[0], p = argv[1], tag = argv[2];
  const ctx = $.CIContext.contextWithOptions($()); const cs = $.CGColorSpaceCreateWithName($.kCGColorSpaceSRGB);
  [true, false].forEach(lc => { const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p)); f.setDecoderVersion('8'); f.setLensCorrectionEnabled(lc); f.setScaleFactor(0.5);
    ctx.writePNGRepresentationOfImageToURLFormatColorSpaceOptionsError(f.outputImage, $.NSURL.fileURLWithPath(out + '/' + tag + (lc ? '-lc' : '-nolc') + '.png'), $.kCIFormatRGBA8, cs, $(), $()); });
  return 'ok';
}
