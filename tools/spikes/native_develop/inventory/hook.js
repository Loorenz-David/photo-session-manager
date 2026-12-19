ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics');
function run(argv) {
  const out = argv[0], p = argv[1];
  const ctx = $.CIContext.contextWithOptions($()); const cs = $.CGColorSpaceCreateWithName($.kCGColorSpaceSRGB);
  const res = [];
  [true, false].forEach(lc => {
    const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p)); f.setDecoderVersion('8'); f.setLensCorrectionEnabled(lc);
    const white = $.CIImage.imageWithColor($.CIColor.colorWithRedGreenBlue(1, 1, 1));
    const black = $.CIImage.imageWithColor($.CIColor.colorWithRedGreenBlue(0, 0, 0)).imageByCroppingToRect($.CGRectMake(200, 3100, 80, 80));
    const mask = black.imageByCompositingOverImage(white);
    const mul = $.CIFilter.filterWithName('CIMultiplyCompositing'); mul.setValueForKey(mask, 'inputBackgroundImage');
    f.setLinearSpaceFilter(mul);
    const img = f.outputImage; const e = img.extent;
    res.push((lc ? 'lc ' : 'nolc ') + Math.round(e.size.width) + 'x' + Math.round(e.size.height));
    ctx.writePNGRepresentationOfImageToURLFormatColorSpaceOptionsError(img.imageByCroppingToRect($.CGRectMake(0, 2900, 600, 500)), $.NSURL.fileURLWithPath(out + '/hook-' + (lc ? 'lc' : 'nolc') + '.png'), $.kCIFormatRGBA8, cs, $(), $());
  });
  return res.join(' ');
}
