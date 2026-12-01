import type { ReactNode } from 'react';
import { toast } from 'sonner';
import { cn } from '@/lib/utils';
import { ExternalLink, isWebUrl, openExternal } from './ExternalLink';
import { openSearchWindowOnUrl } from '@/services/search';

/** A source opens beside the item's photos, with ⌘-click retaining browser access. */
export function ResearchLink({ sessionId, href, className, children }: { sessionId?: number; href: string; className?: string; children?: ReactNode }) {
  if (sessionId === undefined) return <ExternalLink href={href} className={className}>{children}</ExternalLink>;
  if (!isWebUrl(href)) return <span className={className}>{children ?? href}</span>;
  return <a href={href} rel="noreferrer" title={href} className={cn('cursor-pointer underline underline-offset-2', className)}
    onClick={event => {
      event.preventDefault();
      if (event.metaKey) { void openExternal(href); return; }
      void openSearchWindowOnUrl(sessionId, href).catch(error => {
        if (error?.code === 'no_photo') { void openExternal(href); return; }
        toast.error(`Could not open the link: ${error?.message ?? String(error)}`);
      });
    }}>{children ?? href}</a>;
}
