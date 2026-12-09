import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { SkeletonFields } from '@/components/pending/SkeletonFields';
import { SettingsNav, SettingsShell } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import { PageHeader as AppHeader } from '@/features/shell/PageHeader';
import { ConversationsButton } from '@/features/conversations/ConversationsButton';
import { goTo } from '@/lib/routes';
import { levelOne, levelTwo } from './categories';
import { LegacyPages } from './LegacyPages';
import { SETTINGS_SECTION_EVENT, takeRequestedSection, type SettingsSection } from './SettingsNav';

export { DRAWINGS_KEY_REFUSED, STYLES_UNREADABLE } from './LegacyPages';

/** Settings (ch12; book 08E VA-D2, SH): the app's header, then the Settings shell: the drawer of categories and the
 *  page slot. A category with a Level 2 (`levelTwo`) drills down in the drawer; the others show their old page
 *  (`LegacyPages`), unchanged. The theme stays on the header toggle. */
export function SettingsPage() {
  const [section, setSection] = useState<SettingsSection>(() => takeRequestedSection() ?? 'capture-one');
  useEffect(() => {
    const follow = (event: Event) => setSection((event as CustomEvent<SettingsSection>).detail);
    window.addEventListener(SETTINGS_SECTION_EVENT, follow);
    return () => window.removeEventListener(SETTINGS_SECTION_EVENT, follow);
  }, []);
  // CR30 (QC2, rule 7 "settings"): the settings are the window's kept answer; Settings opened again shows them at the
  // first render and reads nothing. `LegacyPages` reads the same kept answer for its form.
  const page = useWindowQuery(reads.settings());

  const header = <AppHeader title={<h1 className="health-title">Settings</h1>} escapeGoesBack>
    <ConversationsButton />
    <Button variant="outline" onClick={() => goTo('#/health')}>Health</Button>
  </AppHeader>;
  if (!page.data) return <>{header}<main className="health-shell">{page.error ? <p role="alert">{String(page.error)}</p> : <SkeletonFields n={6} />}</main></>;

  const nav = <SettingsNav items={levelOne(Boolean(page.data.research))} active={section} onSelect={id => setSection(id as SettingsSection)}
    detail={levelTwo(section, { onBack: () => undefined })} />;
  return <SettingsShell header={header} nav={nav}>
    <LegacyPages section={section} onSection={setSection} />
  </SettingsShell>;
}
