ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics');
function run(argv) {
  const out = argv[0], p = argv[1];
  const ctx = $.CIContext.contextWithOptions($()); const cs = $.CGColorSpaceCreateWithName($.kCGColorSpaceSRGB);
  const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p)); f.setDecoderVersion('8'); f.setExposure(0.31); f.setSharpnessAmount(0.6); f.setLuminanceNoiseReductionAmount(0.3);
  let img = f.outputImage;
  const us = $.CIFilter.filterWithName('CIUnsharpMask'); us.setValueForKey(img, 'inputImage'); us.setValueForKey($.NSNumber.numberWithDouble(1.97), 'inputRadius'); us.setValueForKey($.NSNumber.numberWithDouble(0.8), 'inputIntensity'); img = us.outputImage;
  img = img.imageByCroppingToRect($.CGRectMake(0, 0, 9504, 6336));
  ctx.writePNGRepresentationOfImageToURLFormatColorSpaceOptionsError(img, $.NSURL.fileURLWithPath(out + '/band-whole.png'), $.kCIFormatRGBA8, cs, $(), $());
  // CI's y axis is bottom-up: rows 2000..3023 from the top = y 3312..4335 from the bottom
  const band = img.imageByCroppingToRect($.CGRectMake(0, 6336 - 3024, 9504, 1024));
  ctx.writePNGRepresentationOfImageToURLFormatColorSpaceOptionsError(band, $.NSURL.fileURLWithPath(out + '/band-part.png'), $.kCIFormatRGBA8, cs, $(), $());
  return 'ok';
}
