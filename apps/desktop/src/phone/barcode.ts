/// <reference types="vite/client" />
/**
 * CR24 PS11 (`master_plan_corrections.md` §5 PS11; book 10J LV-D26 (5)): the barcode decoder, `zxing-wasm` 3.1.8 (MIT).
 * Loaded by a dynamic import at the first scan only, never at page load: its script is its own chunk and its
 * WebAssembly file a hashed asset under `/assets/` that the Mac serves as `application/wasm`. The package fetches its
 * wasm from jsDelivr by default; `locateFile` points it at the bundled file instead, so nothing comes from a CDN.
 */

/** A decoder: the first valid text read in the picture `file`, or `null` when none is read. */
export type Decoder = (file: Blob) => Promise<string | null>;

/** PS11: EAN-13, EAN-8, UPC-A, UPC-E and Code 128 (the names the installed `ReaderOptions.formats` takes). */
const FORMATS = ['EAN13', 'EAN8', 'UPCA', 'UPCE', 'Code128'] as const;

let loading: Promise<Decoder> | null = null;

/** PS11: the decoder, loaded once (the first call imports it; later calls share it). */
export function loadDecoder(): Promise<Decoder> {
  loading ??= (async () => {
    const [reader, wasm] = await Promise.all([
      import('zxing-wasm/reader'),
      import('zxing-wasm/reader/zxing_reader.wasm?url'),
    ]);
    const wasmUrl: string = wasm.default;
    reader.prepareZXingModule({
      overrides: {
        locateFile: (path: string, prefix: string) => (path.endsWith('.wasm') ? wasmUrl : prefix + path),
      },
    });
    return async (file: Blob) => {
      const results = await reader.readBarcodes(file, { formats: [...FORMATS], tryHarder: true });
      return results.find(result => result.isValid && result.text !== '')?.text ?? null;
    };
  })();
  loading.catch(() => {
    loading = null;
  });
  return loading;
}
