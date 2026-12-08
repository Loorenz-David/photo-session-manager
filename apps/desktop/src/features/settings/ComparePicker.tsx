import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog';
import { keptOrRead, reads } from '@/lib/query';
import type { Template, TemplateSummary } from '@/services/templates';
import type { Rule } from '@/services/templateRules';
import { TemplateExample } from './TemplateExample';

// CR26 CP v15: pick another shot of this or another item type to show beside a card. Item type →
// set (the Original first) → shot (thumbnails); "Back" between steps; choosing a shot hands it to `onChoose`.

type Container = Template['containers'][number];
type Shot = { container: Container; number: number };
type Chosen = { template: Template; sets: Rule[] };

const shotTitle = (c: Container, number: number) => c.name ?? `Container ${number}`;

export function ComparePicker({ open, itemType, ruleId, containerId, onOpenChange, onChoose }:
  { open: boolean; itemType: string; ruleId: number | null; containerId: number; onOpenChange: (open: boolean) => void;
    onChoose: (otherTemplateId: number, otherRuleId: number | null, otherContainerId: number) => void }) {
  const [types, setTypes] = useState<TemplateSummary[] | null>(null);
  const [chosen, setChosen] = useState<Chosen | null>(null);
  const [set, setSet] = useState<number | null | undefined>(undefined);

  useEffect(() => {
    if (!open) return;
    let live = true;
    setTypes(null); setChosen(null); setSet(undefined);
    // CR30 (QC2): the window's kept template list, types and sets (the editor's writes keep them current).
    void keptOrRead(reads.templates()).then(found => { if (live) setTypes([...found.filter(t => t.item_type === itemType), ...found.filter(t => t.item_type !== itemType)]); })
      .catch(() => { if (live) setTypes([]); });
    return () => { live = false; };
  }, [open, itemType]);

  const chooseType = async (type: string) => {
    const template = await keptOrRead(reads.template(type)).catch(() => null);
    if (!template) return;
    const sets = await keptOrRead(reads.rules(template.id)).catch(() => [] as Rule[]);
    setChosen({ template, sets });
    setSet(undefined);
  };

  let step: 'Item type' | 'Set' | 'Shot' = 'Item type';
  if (chosen) step = set === undefined ? 'Set' : 'Shot';
  const shots: Shot[] = !chosen || set === undefined ? []
    : set === null
      ? chosen.template.containers.slice().sort((a, b) => a.final_no - b.final_no).map(c => ({ container: c, number: c.final_no }))
      : (chosen.sets.find(s => s.id === set)?.shots ?? []).filter(s => s.mark !== 'left_out')
        .sort((a, b) => a.final_index - b.final_index).map(s => ({ container: s.container, number: s.container.final_no }));
  const choices = shots.filter(shot => !(chosen?.template.item_type === itemType && set === ruleId && shot.container.id === containerId));
  const back = () => { if (set !== undefined) setSet(undefined); else setChosen(null); };

  return <Dialog open={open} onOpenChange={onOpenChange}>
    <DialogContent className="compare-picker">
      <DialogTitle>Compare with another shot</DialogTitle>
      <DialogDescription>Show another shot beside this one, of this item type or another. It changes neither template.</DialogDescription>
      <h3 className="compare-step">{step}</h3>
      {step === 'Item type' && (types === null ? null : types.length === 0
        ? <p className="health-detail">No item type has a template yet.</p>
        : <div className="compare-choices flex flex-wrap gap-2">
          {types.map(t => <Button key={t.id} type="button" variant="outline" onClick={() => void chooseType(t.item_type)}>{t.item_type}</Button>)}
        </div>)}
      {step === 'Set' && chosen && <div className="compare-choices flex flex-wrap gap-2">
        <Button type="button" variant="outline" onClick={() => setSet(null)}>Original</Button>
        {chosen.sets.map(s => <Button key={s.id} type="button" variant="outline" onClick={() => setSet(s.id)}>{s.display_name}</Button>)}
      </div>}
      {step === 'Shot' && chosen && <div className="compare-shots">
        {choices.map(({ container, number }) => {
          const label = `${number} · ${shotTitle(container, number)}`;
          return <button key={container.id} type="button" className="compare-shot" aria-label={label}
            onClick={() => onChoose(chosen.template.id, set ?? null, container.id)}>
            <TemplateExample path={container.example_path} />
            <span>{label}</span>
          </button>;
        })}
      </div>}
      {step !== 'Item type' && <div className="flex justify-start"><Button type="button" variant="outline" size="sm" onClick={back}>Back</Button></div>}
    </DialogContent>
  </Dialog>;
}
