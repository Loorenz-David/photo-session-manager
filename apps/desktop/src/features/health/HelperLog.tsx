import { useState } from 'react';
import { freshRead, reads } from '@/lib/query';

/** The camera helper's log, read fresh each time it is opened (CR30: through the window's client, `qk.helperLog()`). */
export function HelperLog() {
  const [lines, setLines] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);
  return <details onToggle={event => { if (event.currentTarget.open) void freshRead(reads.helperLog()).then(setLines).catch(e => setError(String(e))); }}>
    <summary>Camera helper log</summary>
    {error && <p role="alert">{error}</p>}
    <pre className="whitespace-pre-wrap font-mono text-xs">{lines.join('\n')}</pre>
  </details>;
}
