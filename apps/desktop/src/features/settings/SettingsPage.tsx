import { useCallback, useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { SkeletonFields } from '@/components/pending/SkeletonFields';
import { SettingsNav, SettingsShell } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import { PageHeader as AppHeader } from '@/features/shell/PageHeader';
import { ConversationsButton } from '@/features/conversations/ConversationsButton';
import { goTo } from '@/lib/routes';
import { levelOne, levelTwo } from './categories';
import { MeasurementsPage } from './dimensions/MeasurementsPage';
import { useDimensionsNav, type DimensionsMove, type DimensionsParams } from './dimensions/useDimensionsNav';
import { OldViewsPage } from './DimensionsSection';
import { LegacyPages } from './LegacyPages';
import { SETTINGS_SECTION_EVENT, takeRequestedSection, type SettingsSection } from './SettingsNav';

export { DRAWINGS_KEY_REFUSED, STYLES_UNREADABLE } from './LegacyPages';

/** Settings (ch12; book 08E VA-D2, SH): the app's header, then the Settings shell: the drawer of categories and the
 *  page slot. A category with a Level 2 (`levelTwo`) drills down in the drawer and shows its sub-page in the slot
 *  (Dimensions: Measurements, and the views editor until VA3b); the others show their old page (`LegacyPages`),
 *  unchanged. The category, the sub-page and its params live here (SH.1). The theme stays on the header toggle. */
export function SettingsPage() {
  const [section, setSection] = useState<SettingsSection>(() => takeRequestedSection() ?? 'capture-one');
  // SH.3: "‹ Settings" shows Level 1 again while the category's page stays in the slot; choosing a category drills in.
  const [atLevelOne, setAtLevelOne] = useState(false);
  const open = useCallback((next: SettingsSection) => { setSection(next); setAtLevelOne(false); }, []);
  useEffect(() => {
    const follow = (event: Event) => open((event as CustomEvent<SettingsSection>).detail);
    window.addEventListener(SETTINGS_SECTION_EVENT, follow);
    return () => window.removeEventListener(SETTINGS_SECTION_EVENT, follow);
  }, [open]);
  // CR30 (QC2, rule 7 "settings"): the settings are the window's kept answer; Settings opened again shows them at the
  // first render and reads nothing. `LegacyPages` reads the same kept answer for its form.
  const page = useWindowQuery(reads.settings());
  // Dimensions (SH.1): its item type, sub-page and view; `setId` is the set Measurements shows (`null`: the Original;
  // another item type starts at the Original); `newView` counts the drawer's "+ New view" clicks.
  const [dimensions, setDimensions] = useState<DimensionsParams & { setId: number | null; newView: number }>({ itemType: '', subPage: 'measurements', viewId: null, setId: null, newView: 0 });
  const go = useCallback((move: DimensionsMove) => setDimensions(current => {
    const { newView, ...params } = move;
    const setId = params.itemType !== undefined && params.itemType !== current.itemType ? null : current.setId;
    return { ...current, ...params, setId, newView: current.newView + (newView ? 1 : 0) };
  }), []);
  const openSet = useCallback((setId: number | null) => setDimensions(current => ({ ...current, setId })), []);
  const back = useCallback(() => setAtLevelOne(true), []);
  const onDimensions = section === 'dimensions';
  const dimensionsNav = useDimensionsNav({ itemType: dimensions.itemType, subPage: dimensions.subPage, viewId: dimensions.viewId, go, onBack: back }, onDimensions && Boolean(page.data));

  const header = <AppHeader title={<h1 className="health-title">Settings</h1>} escapeGoesBack>
    <ConversationsButton />
    <Button variant="outline" onClick={() => goTo('#/health')}>Health</Button>
  </AppHeader>;
  if (!page.data) return <>{header}<main className="health-shell">{page.error ? <p role="alert">{String(page.error)}</p> : <SkeletonFields n={6} />}</main></>;

  const nav = <SettingsNav items={levelOne(Boolean(page.data.research))} active={section} onSelect={id => open(id as SettingsSection)}
    detail={atLevelOne ? null : levelTwo(section, { dimensions: dimensionsNav.detail })} />;
  const itemType = dimensionsNav.itemType;
  return <SettingsShell header={header} nav={nav}>
    {/* The old pages stay mounted (their form and its leave guard); hidden while a redesigned page is shown. */}
    <div className="sk-legacy-slot" hidden={onDimensions}><LegacyPages section={section} /></div>
    {onDimensions && dimensionsNav.ready && (dimensions.subPage === 'views' && itemType !== ''
      ? <div className="sk-legacy-page"><OldViewsPage itemType={itemType} viewId={dimensions.viewId} newView={dimensions.newView}
        onView={viewId => go({ viewId })} onOpenTemplates={() => open('shooting-templates')} /></div>
      : <MeasurementsPage itemType={itemType} setId={dimensions.setId} onSet={openSet} onOpenTemplates={() => open('shooting-templates')} />)}
  </SettingsShell>;
}
