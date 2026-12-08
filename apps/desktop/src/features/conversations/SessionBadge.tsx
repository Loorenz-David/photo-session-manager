import { useMemo } from 'react';
import { conversationsSessionBadges, type ConversationSessionBadge } from '@/services/conversations';
import { useWindowQuery } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';

/** C2 (09B §6): a session's conversations badge: "N open", or amber "Pricing is waiting" when one is blocking. */
export function SessionBadge({ badge }: { badge?: ConversationSessionBadge }) {
  if (!badge) return null;
  return badge.waiting ? (
    <span className="pill conversation-waiting">Pricing is waiting</span>
  ) : (
    <span className="pill conversation-badge">{badge.open} open</span>
  );
}

/**
 * The badges of every session, by session id. CR29 (KS4, QC3): kept in the window's client (`qk.conversationBadges`) and
 * read again by the window's bridge on `conversations_changed`, mounted or not.
 */
export function useSessionBadges(): Map<number, ConversationSessionBadge> {
  const { data } = useWindowQuery({ queryKey: qk.conversationBadges(), queryFn: async () => conversationsSessionBadges() });
  return useMemo(() => new Map((data ?? []).map(badge => [badge.session_id, badge])), [data]);
}
