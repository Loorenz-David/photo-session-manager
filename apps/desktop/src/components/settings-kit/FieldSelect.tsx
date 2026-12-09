import { KitSelect, type KitSelectProps } from './QuietSelect';

/** The bordered select of forms and the Assistant card. */
export function FieldSelect(props: KitSelectProps) {
  return <KitSelect kind="field" {...props} />;
}
