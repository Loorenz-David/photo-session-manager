ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics');
function ext(img){ const e = img.extent; return Math.round(e.size.width)+'x'+Math.round(e.size.height)+' @'+e.origin.x+','+e.origin.y; }
function run(argv) {
  const lines = [];
  argv.forEach(p => {
    const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p));
    const name = p.split('/').pop();
    const ns = f.nativeSize;
    const sup = f.supportedDecoderVersions; const sv = [];
    for (let i = 0; i < sup.count; i++) sv.push(ObjC.unwrap(sup.objectAtIndex(i)));
    const r = [name, 'native ' + ns.width + 'x' + ns.height, 'decoder ' + ObjC.unwrap(f.decoderVersion), 'supported [' + sv.join(',') + ']',
      'lensSupported ' + f.lensCorrectionSupported, 'lensEnabled ' + f.lensCorrectionEnabled, 'orientation ' + f.orientation,
      'extentLC ' + ext(f.outputImage)];
    f.setLensCorrectionEnabled(false);
    r.push('extentNoLC ' + ext(f.outputImage));
    f.setLensCorrectionEnabled(true);
    f.setScaleFactor(2560 / 9504);
    r.push('extentPreview ' + ext(f.outputImage));
    r.push('neutralTemp ' + f.neutralTemperature + ' tint ' + f.neutralTint);
    lines.push(r.join(' | '));
  });
  return lines.join('\n');
}
