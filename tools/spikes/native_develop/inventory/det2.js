ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics');
function run(argv) {
  const out = argv[0], p = argv[1], tag = argv[2], mode = argv[3], dec = argv[4];
  const opts = mode === 'cpu' ? $.NSDictionary.dictionaryWithObjectForKey($.NSNumber.numberWithBool(true), $.kCIContextUseSoftwareRenderer) : $();
  const ctx = $.CIContext.contextWithOptions(opts);
  const cs = $.CGColorSpaceCreateWithName($.kCGColorSpaceSRGB);
  const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p));
  f.setDecoderVersion(dec); f.setExposure(0.31); f.setNeutralTemperature(4500); f.setNeutralTint(-2);
  f.setSharpnessAmount(0.6); f.setLuminanceNoiseReductionAmount(0.3); f.setColorNoiseReductionAmount(0.5);
  f.setScaleFactor(2560 / 9504);
  let img = f.outputImage;
  // a small tonal chain after the RAW stage, like the look's stack
  const cc = $.CIFilter.filterWithName('CIColorControls'); cc.setValueForKey(img, 'inputImage'); cc.setValueForKey($.NSNumber.numberWithDouble(1.22), 'inputSaturation'); cc.setValueForKey($.NSNumber.numberWithDouble(1.07), 'inputContrast'); img = cc.outputImage;
  const us = $.CIFilter.filterWithName('CIUnsharpMask'); us.setValueForKey(img, 'inputImage'); us.setValueForKey($.NSNumber.numberWithDouble(1.97), 'inputRadius'); us.setValueForKey($.NSNumber.numberWithDouble(0.8), 'inputIntensity'); img = us.outputImage;
  const ok = ctx.writePNGRepresentationOfImageToURLFormatColorSpaceOptionsError(img, $.NSURL.fileURLWithPath(out + '/' + tag + '.png'), $.kCIFormatRGBA8, cs, $(), $());
  return tag + ' ' + ok;
}
