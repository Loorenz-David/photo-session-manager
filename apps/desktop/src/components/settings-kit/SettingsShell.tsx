import type { ReactNode } from 'react';

/** The Settings frame (SH.1, LY): the app's header row, then the nav column and the page slot side by side. The page
 *  slot takes the rest of the width and scrolls down, never sideways. */
export function SettingsShell({ header, nav, children }: { header: ReactNode; nav: ReactNode; children: ReactNode }) {
  return <div className="sk-shell">
    {header}
    <div className="sk-shell-body">
      <div className="sk-shell-nav">{nav}</div>
      <main className="sk-shell-page">{children}</main>
    </div>
  </div>;
}
