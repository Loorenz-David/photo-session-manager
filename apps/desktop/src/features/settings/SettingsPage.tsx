import { useEffect, useRef, useState } from 'react';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { SkeletonFields } from '@/components/pending/SkeletonFields';
import { Input } from '@/components/ui/input';
import { ChoiceSelect, SELECT_NONE, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useAction } from '@/lib/pending';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { pickFolder, pickSessionFile, saveSettings, type IntegrationSettings, type Settings } from '@/services/settings';
import { PageHeader } from '@/features/shell/PageHeader';
import { ConversationsButton } from '@/features/conversations/ConversationsButton';
import { goTo, setLeaveGuard } from '@/lib/routes';
import type { EditorStyles } from '@/services/styles';
import { CameraSection, type CameraLogin } from './CameraSection';
import { cameraSecretsSet } from '@/services/camera';
import { StorageSection } from './StorageSection';
import { StockSection } from './StockSection';
import { PhoneSection } from './PhoneSection';
import { PricingSection } from './PricingSection';
import { ResearchSection } from './ResearchSection';
import { WriterSection } from './WriterSection';
import { SpendingSection } from './SpendingSection';
import { SETTINGS_SECTION_EVENT, SettingsNav, takeRequestedSection, type SettingsSection } from './SettingsNav';
import { TemplatesSection } from './TemplatesSection';
import { DimensionsSection } from './DimensionsSection';
import { IllustratorSection } from './IllustratorSection';
import { DrawingsFieldPill } from './DrawingsFieldPill';

const emptyIntegration: IntegrationSettings = {
  kind: 'shopify', shop_domain: '', api_version: '2026-10', client_id: '', client_secret: '', condition_photos_key: 'custom.damage_report', dimension_illustrations_key: '',
};

const EMPTY_LOGIN: CameraLogin = { user: '', password: '' };

type TextKey = 'preview_recipe' | 'master_recipe' | 'style_name' | 'export_folder';

/** Shown under the style field when Capture One's style list cannot be read (P63). */
export const STYLES_UNREADABLE = "Couldn't read Capture One's styles";

/** Settings → Style (P63, owner 2026-11-10): Capture One's styles in a drop-down (the photographer's own first, then built-in) plus
 *  "No style"; the stored value is the style's exact name. Without the list (Capture One not running, unreadable): the text field. */
function StyleField({ value, styles, onChange }: { value: string; styles: EditorStyles | null | undefined; onChange: (value: string) => void }) {
  if (styles === undefined) return <div className="flex flex-col gap-1"><label htmlFor="settings-style_name">Style</label><Input id="settings-style_name" value={value} onChange={e => onChange(e.target.value)} /></div>;
  if (styles === null) return <div className="flex flex-col gap-1">
    <label htmlFor="settings-style_name">Style</label>
    <Input id="settings-style_name" value={value} onChange={e => onChange(e.target.value)} />
    <p className="health-detail">{STYLES_UNREADABLE}</p>
  </div>;
  const listed = [...styles.user, ...styles.built_in];
  return <div className="flex flex-col gap-1">
    <label htmlFor="settings-style_name">Style</label>
    <Select value={value || SELECT_NONE} onValueChange={next => onChange(next === SELECT_NONE ? '' : next)}>
      <SelectTrigger id="settings-style_name" className="w-full"><SelectValue /></SelectTrigger>
      <SelectContent>
        <SelectItem value={SELECT_NONE}>No style</SelectItem>
        {value !== '' && !listed.includes(value) && <SelectItem value={value}>{value} (not in Capture One)</SelectItem>}
        {styles.user.length > 0 && <SelectGroup><SelectLabel>Your styles</SelectLabel>{styles.user.map(name => <SelectItem key={`u-${name}`} value={name}>{name}</SelectItem>)}</SelectGroup>}
        {styles.built_in.length > 0 && <SelectGroup><SelectLabel>Built-in styles</SelectLabel>{styles.built_in.filter(name => !styles.user.includes(name)).map(name => <SelectItem key={`b-${name}`} value={name}>{name}</SelectItem>)}</SelectGroup>}
      </SelectContent>
    </Select>
  </div>;
}
type IntegrationKey = 'shop_domain' | 'client_id' | 'client_secret' | 'condition_photos_key' | 'dimension_illustrations_key';

/** The server's refusal of a drawings field equal to the condition photos field (master plan illustrator §4.5). */
export const DRAWINGS_KEY_REFUSED = 'Invalid value: the drawings field cannot be the same as the condition photos field.';

/** ch12 §Settings: a plain form over `settings.json` (undesigned in the handoff). The theme stays on the header toggle. */
export function SettingsPage() {
  const [section, setSection] = useState<SettingsSection>(() => takeRequestedSection() ?? 'capture-one');
  useEffect(() => {
    const follow = (event: Event) => setSection((event as CustomEvent<SettingsSection>).detail);
    window.addEventListener(SETTINGS_SECTION_EVENT, follow);
    return () => window.removeEventListener(SETTINGS_SECTION_EVENT, follow);
  }, []);
  // CR30 (QC2, rule 7 "settings"): the settings and Capture One's styles are the window's kept answers; Settings opened
  // again shows them at the first render and reads nothing.
  const page = useWindowQuery(reads.settings());
  const stylesRead = useWindowQuery(reads.styles());
  const [settings, setSettings] = useState<Settings | null>(() => page.data ?? null);
  const [error, setError] = useState<string | null>(null);
  // ID3: the drawings field's own refusal, shown on that field.
  const [drawingsKeyError, setDrawingsKeyError] = useState<string | null>(null);
  // ID4 (PB.2): bumped after each save, so the drawings field's status is read again.
  const [savedVersion, setSavedVersion] = useState(0);
  const loadedSecret = useRef(page.data?.integration?.client_secret ?? '');
  // The settings as last loaded or saved: anything else in the form is an unsaved change (P63).
  const [saved, setSaved] = useState<Settings | null>(() => page.data ?? null);
  const savedRef = useRef(saved);
  savedRef.current = saved;
  // The way out the user asked for while the form had unsaved changes: run by Discard or Save (C4: never a hash write here).
  const [leaving, setLeaving] = useState<{ target: string; proceed: () => void } | null>(null);
  const styles: EditorStyles | null | undefined = stylesRead.isError ? null : stylesRead.data;
  // P68: the camera login typed here is saved by Save settings (to the Keychain, never settings.json).
  const [login, setLogin] = useState<CameraLogin>(EMPTY_LOGIN);
  // A newer kept answer (this form's save, another section's save) becomes the saved settings; the form takes it unless
  // it holds unsaved changes.
  useEffect(() => {
    const data = page.data;
    if (!data) return;
    setSettings(current => current === null || savedRef.current === null || JSON.stringify(current) === JSON.stringify(savedRef.current) ? data : current);
    setSaved(data);
  }, [page.data]);
  const loginTyped = login.user !== '' || login.password !== '';
  const dirty = loginTyped || (settings !== null && saved !== null && JSON.stringify(settings) !== JSON.stringify(saved));
  useEffect(() => {
    setLeaveGuard((target, proceed) => {
      if (!dirty) return true;
      setLeaving({ target, proceed });
      return false;
    });
    return () => setLeaveGuard(null);
  }, [dirty]);
  useEffect(() => { if (page.data) loadedSecret.current = page.data.integration?.client_secret ?? ''; }, [page.data]);

  const edit = (patch: Partial<Settings>) => setSettings(current => current ? { ...current, ...patch } : current);
  const editIntegration = (key: IntegrationKey, value: string) =>
    setSettings(current => current ? { ...current, integration: { ...(current.integration ?? emptyIntegration), [key]: value } } : current);

  const choose = useAction(async (key: 'export_folder', title: string) => {
    const folder = await pickFolder(title);
    if (folder) edit({ [key]: folder });
  }, e => setError(String(e)));
  const chooseSession = useAction(async () => {
    const file = await pickSessionFile('Use another session');
    if (file) edit({ document_id: file.slice(0, file.lastIndexOf('/')) });
  }, e => setError(String(e)));

  const save = useAction(async () => {
    if (!settings) return;
    const shopify = settings.integration;
    // An untouched, empty Shopify block is not saved (no integration stays no integration).
    const integration = shopify && [shopify.shop_domain, shopify.client_id, shopify.client_secret].some(v => v.trim() !== '') ? shopify : undefined;
    if (loginTyped) {
      await cameraSecretsSet({ access_auth_user: login.user, access_auth_password: login.password });
      setLogin(EMPTY_LOGIN);
    }
    const saved = await saveSettings({
      document_id: settings.document_id ?? '',
      preview_recipe: settings.preview_recipe,
      output_format: settings.output_format,
      style_name: settings.style_name,
      default_shape: settings.default_shape,
      master_recipe: settings.master_recipe,
      export_folder: settings.export_folder,
      preview_delay_s: settings.preview_delay_s,
      camera: { ...settings.camera, auto_take_back: settings.camera.auto_take_back ?? true },
      integration,
    });
    // QC7: the save's answer is the kept settings.
    writeAnswer(qk.settings(), saved);
    setSettings(saved);
    setSaved(saved);
    loadedSecret.current = saved.integration?.client_secret ?? '';
    setError(null);
    setDrawingsKeyError(null);
    setSavedVersion(version => version + 1);
    toast.success('Settings saved');
    return true;
  }, e => (e as {code?: string; message?: string}).code === 'invalid_value' && String((e as {message?: string}).message ?? '').includes('dimension_illustrations_key')
    ? (setError(null), setDrawingsKeyError(DRAWINGS_KEY_REFUSED))
    : setError((e as {code?: string}).code === 'invalid_value' ? 'Ports must be 1024–65535, the passive range at least 2 ports and not containing the receiver port' : e instanceof Error ? e.message : (e as {message?: string}).message ?? String(e)));

  const header = <PageHeader title={<h1 className="health-title">Settings</h1>} escapeGoesBack>
    <ConversationsButton />
    <Button variant="outline" onClick={() => goTo('#/health')}>Health</Button>
  </PageHeader>;
  if (!settings) return <>{header}<main className="health-shell">{error || page.error ? <p role="alert">{error ?? String(page.error)}</p> : <SkeletonFields n={6} />}</main></>;

  const text = (label: string, key: TextKey, picker?: string) => <div className="flex flex-col gap-1">
    <label htmlFor={`settings-${key}`}>{label}</label>
    <div className="flex gap-2">
      <Input id={`settings-${key}`} value={settings[key] ?? ''} onChange={e => edit({ [key]: e.target.value })} />
      {picker && <Button type="button" variant="outline" disabled={choose.busy} aria-busy={choose.busy ? 'true' : undefined} onClick={() => void choose.run('export_folder', picker)}>Choose…{choose.busy ? '…' : ''}</Button>}
    </div>
  </div>;
  const shop = (label: string, key: IntegrationKey, type = 'text') => <div className="flex flex-col gap-1">
    <label htmlFor={`settings-${key}`}>{label}</label>
    <Input id={`settings-${key}`} type={type} autoComplete="off" value={settings.integration?.[key] ?? ''} onChange={e => editIntegration(key, e.target.value)}
      onFocus={key === 'client_secret' ? () => {
        const value = settings.integration?.client_secret ?? '';
        if (value.startsWith('••••') && value === loadedSecret.current) editIntegration('client_secret', '');
      } : undefined}
      onBlur={key === 'client_secret' ? () => {
        if (settings.integration?.client_secret === '' && loadedSecret.current.startsWith('••••')) editIntegration('client_secret', loadedSecret.current);
      } : undefined} />
  </div>;

  return <>{header}<main className="health-shell settings-layout">
    <SettingsNav active={section} showResearch={Boolean(saved?.research)} onSelect={setSection} />
    <div className="settings-panes">
    <form onSubmit={event => { event.preventDefault(); void save.run(); }} className="health-section flex max-w-xl flex-col gap-4" aria-label="Settings">
      <section data-section="capture-one" data-active={section === 'capture-one'}>
      <h2>Capture One</h2>
      <div className="flex flex-col gap-1">
        <p>Capture One session</p>
        <p>{settings.document_id || 'Session Manager (created by the app)'}</p>
        <p className="health-detail">Effective path: {settings.document_id || settings.default_document_id}</p>
        <div className="flex gap-2">
          <Button type="button" variant="outline" disabled={chooseSession.busy} onClick={() => void chooseSession.run()}>Use another session…</Button>
          {settings.document_id && <Button type="button" variant="outline" onClick={() => edit({ document_id: null })}>Use the app&apos;s own session</Button>}
        </div>
      </div>
      {text('Preview recipe', 'preview_recipe')}
      {text('Master recipe', 'master_recipe')}
      <StyleField value={settings.style_name} styles={styles} onChange={style_name => edit({ style_name })} />
      <div className="flex flex-col gap-1">
        <label htmlFor="settings-default_shape">Default shape</label>
        <ChoiceSelect id="settings-default_shape" className="w-full" value={settings.default_shape} onValueChange={default_shape => edit({ default_shape })}
          choices={[{ value: 'original', label: 'Original' }, { value: '1:1', label: 'Square (1:1)' }, { value: '4:5', label: '4:5' },
            { value: '3:2', label: '3:2' }, { value: '2:3', label: '2:3' }, { value: '16:9', label: '16:9' }, { value: 'free', label: 'Free' }]} />
      </div>
      </section>
      <section data-section="camera" data-active={section === 'camera'}>
        <CameraSection ports={settings.camera} onPortsChange={camera => edit({camera: {...camera, auto_take_back: camera.auto_take_back ?? true}})} login={login} onLoginChange={setLogin} />
      </section>
      <section data-section="export-and-previews" data-active={section === 'export-and-previews'}>
      <h2>Export and previews</h2>
      {text('Export folder', 'export_folder', 'Export folder')}
      <div className="flex flex-col gap-1">
        <label htmlFor="settings-output_long_edge">Output size (long edge, px)</label>
        <Input id="settings-output_long_edge" type="number" min={512} max={8192} value={settings.output_format.long_edge}
          onChange={e => edit({ output_format: { ...settings.output_format, long_edge: Math.round(Number(e.target.value) || 0) } })} />
      </div>
      <div className="flex flex-col gap-1">
        <label htmlFor="settings-output_quality">Output JPEG quality</label>
        <Input id="settings-output_quality" type="number" min={60} max={100} value={settings.output_format.quality}
          onChange={e => edit({ output_format: { ...settings.output_format, quality: Math.round(Number(e.target.value) || 0) } })} />
      </div>
      <div className="flex flex-col gap-1">
        <label htmlFor="settings-preview_delay_s">Preview refresh delay (seconds)</label>
        <Input id="settings-preview_delay_s" type="number" min={10} max={30} value={settings.preview_delay_s}
          onChange={e => edit({ preview_delay_s: Math.max(0, Math.round(Number(e.target.value) || 0)) })} />
        <p className="health-detail">In effect: {settings.effective_preview_delay_s} s (10–30 s)</p>
      </div>
      </section>
      <section data-section="shopify" data-active={section === 'shopify'}>
      <h2>Shopify</h2>
      {shop('Shop domain', 'shop_domain')}
      {shop('Client ID', 'client_id')}
      {shop('Client secret', 'client_secret', 'password')}
      {shop('Condition photos key', 'condition_photos_key')}
      {/* ID3 (08D §10): the shop field the approved dimension drawings go to; empty = none. ID4: its status pill (the saved key). */}
      <div className="flex flex-col gap-1">
        <div className="flex items-center gap-2">
          <label htmlFor="settings-dimension_illustrations_key">Dimension drawings key</label>
          <DrawingsFieldPill version={savedVersion} shown={(settings.integration?.dimension_illustrations_key ?? '') === (saved?.integration?.dimension_illustrations_key ?? '')} />
        </div>
        <Input id="settings-dimension_illustrations_key" autoComplete="off" placeholder="custom.dimension_drawings" value={settings.integration?.dimension_illustrations_key ?? ''}
          aria-invalid={drawingsKeyError ? true : undefined} aria-describedby="settings-dimension_illustrations_key-help"
          onChange={e => { setDrawingsKeyError(null); editIntegration('dimension_illustrations_key', e.target.value.trim()); }} />
        <p id="settings-dimension_illustrations_key-help" className="health-detail">
          {drawingsKeyError ? <span role="alert">{drawingsKeyError}</span> : 'A product file-list field that accepts images. Leave it empty to send no drawings.'}
        </p>
      </div>
      {saved?.integration && <StockSection />}
      </section>
      {error && <p role="alert">{error}</p>}
      {/* P63: always in view (sticky footer), whatever the scroll position. */}
      <div data-testid="settings-footer" data-active={['capture-one','camera','export-and-previews','shopify'].includes(section) ? 'true' : 'false'} style={{ position: 'sticky', bottom: 0, background: 'var(--color-bg)', padding: '12px 0', borderTop: '1px solid var(--hair)' }}>
        <Button type="submit" disabled={save.busy} aria-busy={save.busy ? 'true' : undefined}>Save settings{save.busy ? '…' : ''}</Button>
      </div>
    </form>
    <Dialog open={leaving !== null} onOpenChange={open => { if (!open) setLeaving(null); }}>
      <DialogContent>
        <DialogTitle>Save your changes?</DialogTitle>
        <DialogDescription>Your changes to Settings are not saved yet.</DialogDescription>
        <DialogFooter>
          <Button variant="outline" onClick={() => setLeaving(null)}>Cancel</Button>
          <Button variant="outline" onClick={() => {
            const way = leaving;
            setLeaving(null);
            setSettings(saved);
            setLogin(EMPTY_LOGIN);
            setLeaveGuard(null);
            way?.proceed();
          }}>Discard</Button>
          <Button disabled={save.busy} onClick={() => {
            const way = leaving;
            void save.run().then(done => {
              setLeaving(null);
              if (done && way) { setLeaveGuard(null); way.proceed(); }
            });
          }}>Save</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
    {/* C1: saves by itself, outside the unsaved-changes guard (like the research keys). */}
    <section data-section="pricing" data-active={section === 'pricing'}><PricingSection /></section>
    <section data-section="storage" data-active={section === 'storage'}><StorageSection /></section>
    <section data-section="phone" data-active={section === 'phone'}><PhoneSection /></section>
    {saved?.research && <section data-section="research" data-active={section === 'research'}><ResearchSection research={saved.research} shopDomain={saved.integration?.shop_domain || null} /></section>}
    {saved?.research && <section data-section="writer" data-active={section === 'writer'}><WriterSection research={saved.research} active={section === 'writer'} /></section>}
    {saved?.research && <section data-section="ai-spending" data-active={section === 'ai-spending'}><SpendingSection active={section === 'ai-spending'} /></section>}
    <section data-section="shooting-templates" data-active={section === 'shooting-templates'}><TemplatesSection active={section === 'shooting-templates'} /></section>
    {saved?.research && <section data-section="illustrator" data-active={section === 'illustrator'}><IllustratorSection active={section === 'illustrator'} /></section>}
    {/* ID3 (08D §5.1): the Dimension guide; like templates, every change saves by itself. */}
    <section data-section="dimensions" data-active={section === 'dimensions'}><DimensionsSection active={section === 'dimensions'} onOpenTemplates={() => setSection('shooting-templates')} /></section>
    </div>
  </main></>;
}
