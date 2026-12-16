import { useEffect, useState } from 'react';
import { Plus, X } from 'lucide-react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ChoiceSelect } from '@/components/ui/select';
import { Textarea } from '@/components/ui/textarea';
import {
  illustrationUrl, illustratorExampleAdd, illustratorSettingsSave, pickStyleExample,
  type StyleExample,
} from '@/services/illustrations';
import { freshRead, keptOrRead, qk, reads, writeAnswer } from '@/lib/query';

type PriceRow = { provider: string; model: string; unit: string | null; usd_per_million: string | null; fallback_call_usd: string | null };
type Models = { style: { model: string; quality: string }; check: { model: string; effort: string }; spots: { model: string; effort: string } };
/** The `illustrator` slot as the engine reads it (master plan illustrator §4.5), every field filled. */
export type IllustratorSettings = {
  auto: boolean;
  needs_approval: boolean;
  style: { instruction: string; examples: string[] };
  models: Models;
  prices: PriceRow[];
  max_corrections: number;
  export: { shape: string };
  /** UCb (08D §27.1, master plan uc illustrator §4.1): missing reads as off. */
  local_fallback?: boolean;
};
type ErrorAt = 'auto' | 'needs_approval' | 'local_fallback' | 'style' | 'examples' | 'max_corrections' | 'models' | 'export';

const MAX_EXAMPLES = 3;
const QUALITIES = ['low', 'medium', 'high'];

function message(error: unknown): string {
  return error instanceof Error ? error.message : (error as { message?: string }).message ?? String(error);
}
const optional = (value: string) => (value.trim() === '' ? null : value);

function Switch({ label, checked, onChange }: { label: string; checked: boolean; onChange: (next: boolean) => void }) {
  return <button type="button" role="switch" className="illustrator-toggle" aria-label={label} aria-checked={checked} onClick={() => onChange(!checked)} />;
}

/**
 * Settings → Illustrator (08D §5.2, design page §6): draw automatically, approve before publishing, the house style
 * (instruction and up to three example drawings), the number format (fixed: centimetres), the corrections limit, and
 * the models with their prices. Every field saves by itself; a refused save puts the field back and says so.
 */
export function IllustratorSection({ active }: { active: boolean }) {
  const [opened, setOpened] = useState(active);
  const [settings, setSettings] = useState<IllustratorSettings | null>(null);
  const [examples, setExamples] = useState<StyleExample[]>([]);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [error, setError] = useState<{ at: ErrorAt; text: string } | null>(null);
  // Bumped after a refused save so an uncontrolled field shows the saved value again.
  const [revision, setRevision] = useState(0);
  const [editing, setEditing] = useState<{ models: Models; prices: PriceRow[] } | null>(null);

  useEffect(() => { if (active) setOpened(true); }, [active]);
  useEffect(() => {
    if (!opened) return;
    let alive = true;
    // CR30 (QC2): the window's kept illustrator settings and examples; a save's answer becomes the kept settings (QC7).
    keptOrRead(reads.illustratorSettings()).then(loaded => { if (alive) setSettings(loaded as IllustratorSettings); }).catch(cause => { if (alive) setLoadError(message(cause)); });
    keptOrRead(reads.illustratorExamples()).then(list => { if (alive) setExamples(list); }).catch(() => undefined);
    return () => { alive = false; };
  }, [opened]);

  if (!opened) return null;
  if (!settings) {
    return <section className="health-section illustrator-settings" aria-label="Illustrator">
      <h2>Illustrator</h2>
      {loadError ? <p role="alert">{loadError}</p> : <p role="status">Loading…</p>}
    </section>;
  }

  /** One field's save: the slot the engine answers is what is shown; a refusal leaves the saved value. */
  const save = async (patch: Partial<IllustratorSettings>, at: ErrorAt): Promise<IllustratorSettings | null> => {
    try {
      const saved = writeAnswer(qk.illustratorSettings(), await illustratorSettingsSave(patch)) as IllustratorSettings;
      setSettings(saved);
      setError(null);
      return saved;
    } catch (cause) {
      const text = message(cause);
      setError({ at, text });
      setRevision(n => n + 1);
      toast.error(`Not saved: ${text}`);
      return null;
    }
  };
  const errorAt = (at: ErrorAt) => error?.at === at && <p role="alert" className="guide-field-error">{error.text}</p>;
  const reloadExamples = () => { void freshRead(reads.illustratorExamples()).then(setExamples).catch(() => undefined); };
  const addExample = async () => {
    try {
      const path = await pickStyleExample();
      if (!path) return;
      const sha = await illustratorExampleAdd(path);
      if (settings.style.examples.includes(sha)) return;
      if (await save({ style: { ...settings.style, examples: [...settings.style.examples, sha] } }, 'examples')) reloadExamples();
    } catch (cause) {
      const text = message(cause);
      setError({ at: 'examples', text });
      toast.error(`Not saved: ${text}`);
    }
  };
  const removeExample = async (sha: string) => {
    if (await save({ style: { ...settings.style, examples: settings.style.examples.filter(name => name !== sha) } }, 'examples')) reloadExamples();
  };
  const editPrice = (index: number, patch: Partial<PriceRow>) =>
    setEditing(current => current && { ...current, prices: current.prices.map((row, i) => (i === index ? { ...row, ...patch } : row)) });
  const editModel = <K extends keyof Models>(name: K, patch: Partial<Models[K]>) =>
    setEditing(current => current && { ...current, models: { ...current.models, [name]: { ...current.models[name], ...patch } } });

  return <section className="health-section illustrator-settings" aria-label="Illustrator">
    <h2>Illustrator</h2>

    <div className="illustrator-row">
      <div className="illustrator-row-text"><b>Draw automatically</b><span>When the shot of a view arrives and its preview is ready.</span>{errorAt('auto')}</div>
      <Switch label="Draw automatically" checked={settings.auto} onChange={auto => void save({ auto }, 'auto')} />
    </div>
    <div className="illustrator-row">
      <div className="illustrator-row-text"><b>Approve before publishing</b><span>Drawings you have not approved are not sent to the shop.</span>{errorAt('needs_approval')}</div>
      <Switch label="Approve before publishing" checked={settings.needs_approval} onChange={needs_approval => void save({ needs_approval }, 'needs_approval')} />
    </div>
    <div className="illustrator-row">
      <div className="illustrator-row-text"><b>Use the local drawing when the AI drawing cannot be made</b><span>Off: the drawing waits for Redraw. The local drawing is a rough outline.</span>{errorAt('local_fallback')}</div>
      <Switch label="Use the local drawing when the AI drawing cannot be made" checked={settings.local_fallback === true} onChange={local_fallback => void save({ local_fallback }, 'local_fallback')} />
    </div>

    <div className="illustrator-row illustrator-row-top">
      <div className="illustrator-row-text">
        <b>House style</b><span>How every drawing should look. Changing it does not redraw existing drawings.</span>
        <Textarea key={`instruction-${revision}-${settings.style.instruction}`} aria-label="House style instruction" className="illustrator-instruction" defaultValue={settings.style.instruction}
          onBlur={event => { const instruction = event.target.value; if (instruction !== settings.style.instruction) void save({ style: { ...settings.style, instruction } }, 'style'); }} />
        <div className="illustrator-inline">
          {/* Without an instruction the engine reads the shipped text. */}
          <Button type="button" variant="outline" size="sm" onClick={() => void save({ style: { examples: settings.style.examples } as IllustratorSettings['style'] }, 'style')}>Reset</Button>
          <span className="health-detail">Reset puts the shipped text back.</span>
        </div>
        {errorAt('style')}
        <div className="illustrator-examples" role="group" aria-label="Example drawings">
          {settings.style.examples.map((sha, index) => {
            const file = examples.find(example => example.sha === sha);
            return <div key={sha} className="illustrator-example">
              <div className="illustrator-example-art checker">{file && <img src={illustrationUrl(file.path)} alt={`Example ${index + 1}`} />}</div>
              <button type="button" className="template-icon-button" aria-label={`Remove example ${index + 1}`} onClick={() => void removeExample(sha)}><X aria-hidden /></button>
            </div>;
          })}
          <button type="button" className="illustrator-example illustrator-example-add" disabled={settings.style.examples.length >= MAX_EXAMPLES} onClick={() => void addExample()}>
            <Plus aria-hidden />＋ Example
          </button>
        </div>
        <span className="health-detail">Up to {MAX_EXAMPLES} drawings (PNG or JPEG) that show the look.</span>
        {errorAt('examples')}
      </div>
    </div>

    <div className="illustrator-row">
      <div className="illustrator-row-text"><b>Numbers</b><span>Centimetres, plain number — &quot;120 cm&quot;.</span></div>
      <span className="health-detail">cm</span>
    </div>

    <div className="illustrator-row">
      <div className="illustrator-row-text"><b>Exported shape</b><span>The drawing&apos;s frame in the shop. The whole drawing fits inside it; the space is transparent.</span>{errorAt('export')}</div>
      <ChoiceSelect aria-label="Exported shape" value={settings.export?.shape ?? '1:1'} choices={[
        { value: '1:1', label: 'Square (1:1)' }, { value: '4:5', label: 'Portrait (4:5)' },
        { value: '3:4', label: 'Portrait (3:4)' }, { value: '2:3', label: 'Portrait (2:3)' },
        { value: '4:3', label: 'Landscape (4:3)' }, { value: '3:2', label: 'Landscape (3:2)' },
        { value: 'as_drawn', label: 'As drawn' },
      ]} onValueChange={shape => void save({ export: { shape } }, 'export')} />
    </div>

    <div className="illustrator-row">
      <div className="illustrator-row-text"><b id="illustrator-corrections">Corrections per drawing per day</b><span>Send back limit.</span>{errorAt('max_corrections')}</div>
      <Input key={`corrections-${revision}-${settings.max_corrections}`} aria-labelledby="illustrator-corrections" type="number" min={0} max={20} className="guide-number" defaultValue={settings.max_corrections}
        onBlur={event => { const max_corrections = Math.round(Number(event.target.value)); if (max_corrections !== settings.max_corrections) void save({ max_corrections }, 'max_corrections'); }}
        onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />
    </div>

    <div className="illustrator-row illustrator-row-top">
      <div className="illustrator-row-text">
        <b>Models</b><span>Style · Check · Spots — model, effort and price, like Research.</span>
        {editing && (
          <div className="illustrator-models" role="group" aria-label="Models">
            <table className="text-sm" aria-label="Illustrator models">
              <thead><tr><th>Call</th><th>Model</th><th>Quality / effort</th></tr></thead>
              <tbody>
                <tr><td>Style</td>
                  <td><Input aria-label="Style model" value={editing.models.style.model} onChange={event => editModel('style', { model: event.target.value })} /></td>
                  <td><ChoiceSelect aria-label="Style quality" value={editing.models.style.quality} choices={QUALITIES.map(quality => ({ value: quality, label: quality }))}
                    onValueChange={quality => editModel('style', { quality })} /></td></tr>
                {(['check', 'spots'] as const).map(name => <tr key={name}><td>{name === 'check' ? 'Check' : 'Spots'}</td>
                  <td><Input aria-label={`${name === 'check' ? 'Check' : 'Spots'} model`} value={editing.models[name].model} onChange={event => editModel(name, { model: event.target.value })} /></td>
                  <td><Input aria-label={`${name === 'check' ? 'Check' : 'Spots'} effort`} value={editing.models[name].effort} onChange={event => editModel(name, { effort: event.target.value })} /></td></tr>)}
              </tbody>
            </table>
            <h3>Prices</h3>
            <table className="text-sm" aria-label="Illustrator prices">
              <thead><tr><th>Provider</th><th>Model</th><th>Unit</th><th>USD per million</th><th>USD per call</th><th /></tr></thead>
              <tbody>
                {editing.prices.map((row, index) => (
                  <tr key={index}>
                    <td><Input aria-label={`Price ${index + 1} provider`} value={row.provider} onChange={event => editPrice(index, { provider: event.target.value })} /></td>
                    <td><Input aria-label={`Price ${index + 1} model`} value={row.model} onChange={event => editPrice(index, { model: event.target.value })} /></td>
                    <td><Input aria-label={`Price ${index + 1} unit`} value={row.unit ?? ''} onChange={event => editPrice(index, { unit: optional(event.target.value) })} /></td>
                    <td><Input aria-label={`Price ${index + 1} USD per million`} inputMode="decimal" value={row.usd_per_million ?? ''} onChange={event => editPrice(index, { usd_per_million: optional(event.target.value) })} /></td>
                    <td><Input aria-label={`Price ${index + 1} USD per call`} inputMode="decimal" value={row.fallback_call_usd ?? ''} onChange={event => editPrice(index, { fallback_call_usd: optional(event.target.value) })} /></td>
                    <td><Button type="button" variant="ghost" size="icon-sm" aria-label={`Remove price ${index + 1}`} onClick={() => setEditing({ ...editing, prices: editing.prices.filter((_, i) => i !== index) })}><X /></Button></td>
                  </tr>
                ))}
              </tbody>
            </table>
            <p className="health-detail">The check and spots models are priced in Settings → Research.</p>
            {errorAt('models')}
            <div className="illustrator-inline">
              <Button type="button" variant="outline" size="sm" onClick={() => setEditing({ ...editing, prices: [...editing.prices, { provider: '', model: '', unit: null, usd_per_million: null, fallback_call_usd: null }] })}>Add price row</Button>
              <Button type="button" size="sm" onClick={() => void save({ models: editing.models, prices: editing.prices }, 'models').then(saved => { if (saved) setEditing(null); })}>Save models</Button>
              <Button type="button" variant="outline" size="sm" onClick={() => { setEditing(null); setError(null); }}>Cancel</Button>
            </div>
          </div>
        )}
      </div>
      {!editing && <Button type="button" variant="outline" size="sm" onClick={() => setEditing({ models: settings.models, prices: settings.prices })}>Edit</Button>}
    </div>
  </section>;
}
