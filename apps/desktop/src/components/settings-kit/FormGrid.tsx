import { Fragment, type ReactNode } from 'react';

/** A label / value form: two columns (84 px labels). Each label names its control, which carries the row's `id`. */
export function FormGrid({ rows }: { rows: { label: string; id: string; control: ReactNode }[] }) {
  return <div className="sk-form-grid">
    {rows.map(row => <Fragment key={row.id}>
      <label htmlFor={row.id}>{row.label}</label>
      <div className="sk-form-control">{row.control}</div>
    </Fragment>)}
  </div>;
}
