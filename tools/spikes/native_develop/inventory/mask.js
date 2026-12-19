ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics'); ObjC.import('Vision'); ObjC.import('CoreVideo');
function run(argv) {
  const out = argv[0], p = argv[1], tag = argv[2], n = parseInt(argv[3] || '2');
  const ctx = $.CIContext.contextWithOptions($());
  const cs = $.CGColorSpaceCreateWithName($.kCGColorSpaceSRGB);
  const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p));
  f.setDecoderVersion('8'); f.setScaleFactor(2560 / 9504);
  const img = f.outputImage;
  const cg = ctx.createCGImageFromRect(img, img.extent);
  const res = [];
  for (let i = 0; i < n; i++) {
    const t0 = $.NSDate.date.timeIntervalSince1970;
    const req = $.VNGenerateForegroundInstanceMaskRequest.alloc.init;
    const h = $.VNImageRequestHandler.alloc.initWithCGImageOptions(cg, $());
    const err = $();
    const ok = h.performRequestsError($.NSArray.arrayWithObject(req), err);
    const obs = req.results.firstObject;
    if (!obs || obs.isNil()) { res.push('no observation ok=' + ok); continue; }
    const inst = obs.allInstances;
    const buf = obs.generateScaledMaskForImageForInstancesFromRequestHandlerError(inst, h, $());
    const mimg = $.CIImage.imageWithCVPixelBuffer(buf);
    const e = mimg.extent;
    const wrote = ctx.writePNGRepresentationOfImageToURLFormatColorSpaceOptionsError(mimg, $.NSURL.fileURLWithPath(out + '/' + tag + '-mask' + i + '.png'), $.kCIFormatL8, $.CGColorSpaceCreateWithName($.kCGColorSpaceLinearGray), $(), $());
    res.push('mask' + i + ' ' + Math.round(e.size.width) + 'x' + Math.round(e.size.height) + ' instances ' + inst.count + ' wrote ' + wrote + ' ' + Math.round(($.NSDate.date.timeIntervalSince1970 - t0) * 1000) + 'ms rev ' + req.revision);
  }
  return res.join('\n');
}
