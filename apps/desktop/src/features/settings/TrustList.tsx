import { Switch } from '@/components/settings-kit/Switch';
import { reads, useWindowQuery } from '@/lib/query';
import { NO_RECORD, TRUST_HELP, TRUST_SWITCH, trustRecord } from './trustWords';

/**
 * UCj (book 08A §7B.1–7B.2, 08C §7A.5): one row per field or text, its name, the switch "Doesn't need my approval" and
 * its record ("a of n approved unchanged", or "Not checked yet"). The records come from one read for the whole list
 * (`reads.trustRecords`, kept per list of keys); `onChange` gets the new list of trusted keys.
 */
export function TrustList({ name, keys, labels, trusted, onChange, disabled }: {
  /** The list's accessible name. */
  name: string;
  keys: readonly string[];
  /** The shown name of each key (the key itself when absent). */
  labels: Readonly<Record<string, string>>;
  /** The keys switched on (may hold keys not listed here: they are kept, D-R13). */
  trusted: readonly string[];
  onChange: (trusted: string[]) => void;
  disabled?: boolean;
}) {
  const records = useWindowQuery({ ...reads.trustRecords(keys), enabled: keys.length > 0 }).data;
  if (keys.length === 0) return null;
  const recordOf = (key: string) => {
    const record = records?.find(entry => entry.key === key);
    if (!record) return '';
    return record.checked === 0 ? NO_RECORD : trustRecord(record.accepted_unchanged, record.checked);
  };
  const toggle = (key: string, on: boolean) =>
    onChange(on ? [...trusted.filter(entry => entry !== key), key] : trusted.filter(entry => entry !== key));
  return (
    <div className="flex flex-col gap-1">
      <p className="health-detail">{TRUST_HELP}</p>
      <ul aria-label={name} className="flex flex-col gap-2">
        {keys.map(key => (
          <li key={key} data-trust={key} className="flex items-center gap-2">
            <span className="min-w-36">{labels[key] ?? key}</span>
            <Switch label={TRUST_SWITCH} checked={trusted.includes(key)} disabled={disabled} onChange={on => toggle(key, on)} />
            <span className="health-detail" data-record>{recordOf(key)}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
